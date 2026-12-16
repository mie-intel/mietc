#!/usr/bin/env python3
"""Pick the CI jobs a change needs.

Reads changed file paths (one per line) on stdin, or tests everything when
--all is given. Prints GitHub Actions outputs:
  oses=<JSON list of runners for the test job>
  tcframe=<true|false>
"""
import json
import sys

UBUNTU, WINDOWS, MACOS = "ubuntu-latest", "windows-latest", "macos-latest"
ALL = [UBUNTU, WINDOWS, MACOS]

# First match wins. A rule maps a path prefix (or suffix for ".md") to runners.
RULES = [
    ("cli/src/platform/linux.rs", {UBUNTU}),
    ("cli/src/platform/macos.rs", {MACOS}),
    ("cli/src/platform/windows.rs", {WINDOWS}),
    ("cli/src/platform/unix.rs", {UBUNTU, MACOS}),
    ("cpp/test/windows/", {WINDOWS}),
    ("web/", set()),
    ("docs/", set()),
    ("ci/", set()),
    (".github/workflows/web.yml", set()),
    (".github/assets/", set()),
]


def runners_for(path):
    if path.endswith(".md"):
        return set()
    for prefix, runners in RULES:
        if path.startswith(prefix):
            return runners
    return set(ALL)


def select(paths):
    oses = set()
    tcframe = False
    for p in paths:
        oses |= runners_for(p)
        if p.startswith("cpp/") or (p.startswith(".github/") and runners_for(p)):
            tcframe = True
    return [o for o in ALL if o in oses], tcframe


def main():
    if "--all" in sys.argv:
        oses, tcframe = ALL, True
    else:
        oses, tcframe = select(l.strip() for l in sys.stdin if l.strip())
    print(f"oses={json.dumps(oses)}")
    print(f"tcframe={'true' if tcframe else 'false'}")


if __name__ == "__main__":
    main()
