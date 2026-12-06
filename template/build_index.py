#!/usr/bin/env python3
"""Rewrite the "files" list of every entry in template/index.json from its folder.

Names, descriptions and min_mietc are kept; add a new template by adding its
folder and an entry with "files": [] and running this script.

    python3 template/build_index.py
"""
import json
import os
import sys

ROOT = os.path.dirname(os.path.abspath(__file__))
SKIP_DIRS = {"tc", ".mietc", "__pycache__"}


def files_of(name):
    base = os.path.join(ROOT, name)
    out = []
    for dirpath, dirnames, filenames in os.walk(base):
        dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS]
        for f in filenames:
            if f.endswith(".pyc"):
                continue
            rel = os.path.relpath(os.path.join(dirpath, f), base)
            out.append(rel.replace(os.sep, "/"))
    return sorted(out)


def main():
    path = os.path.join(ROOT, "index.json")
    with open(path, encoding="utf-8") as fh:
        index = json.load(fh)
    known = {t["name"] for t in index["templates"]}
    for t in index["templates"]:
        if not os.path.isdir(os.path.join(ROOT, t["name"])):
            sys.exit(f"index.json lists '{t['name']}' but template/{t['name']}/ does not exist")
        t["files"] = files_of(t["name"])
    for d in sorted(os.listdir(ROOT)):
        if os.path.isdir(os.path.join(ROOT, d)) and d not in known and d not in SKIP_DIRS:
            sys.exit(f"template/{d}/ has no entry in index.json: add one, then rerun")
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        json.dump(index, fh, indent=2, ensure_ascii=False)
        fh.write("\n")


if __name__ == "__main__":
    main()
