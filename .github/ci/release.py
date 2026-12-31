"""Reuse individual test jobs from the latest master push at the release SHA."""

import json
import subprocess
import sys
import time


def api(path):
    return json.loads(subprocess.check_output(["gh", "api", "repos/{owner}/{repo}/" + path]))


def master_checks(sha):
    runs = api(f"actions/workflows/mietc.yml/runs?branch=master&event=push&head_sha={sha}&per_page=1")
    if not runs["workflow_runs"]:
        return {}

    run = runs["workflow_runs"][0]
    run_id = run["id"]
    # The tag can arrive before the matrix jobs have been scheduled.
    while True:
        jobs = api(f"actions/runs/{run_id}/jobs?per_page=100")["jobs"]
        checks = {}
        scheduled = False
        for job in jobs:
            name = job["name"].removesuffix(" / test")
            if name.startswith("test (") and name.endswith(")"):
                scheduled = True
                name = name[6:-1]
            elif name != "tcframe":
                continue
            if job["conclusion"] == "success":
                checks[name] = "success"
            elif job["status"] != "completed":
                checks[name] = str(job["id"])
            elif job["conclusion"] != "skipped":
                checks[name] = "failed"

        if scheduled or run["status"] == "completed":
            return checks
        run = api(f"actions/runs/{run_id}")
        time.sleep(10)


if __name__ == "__main__":
    checks = master_checks(sys.argv[1])
    # tcframe is shared by all builds. Platform jobs wait independently.
    common = checks.pop("tcframe", "missing")
    while common.isdigit():
        time.sleep(30)
        common = api(f"actions/jobs/{common}")["conclusion"] or common
    if common not in ("success", "missing"):
        raise SystemExit(f"Master tcframe test ended with {common}")
    print("checks=" + json.dumps(checks))
    print("tcframe=" + ("true" if common == "missing" else "false"))
