#!/usr/bin/env python3
"""The release page's words: python stone/release-notes.py <version> [<the last release's commit>]"""
import re
import subprocess
import sys

version, before = sys.argv[1], (sys.argv[2:] + [""])[0]


def git(*a):
    p = subprocess.run(["git", *a], capture_output=True, text=True, encoding="utf8")
    return p.stdout if p.returncode == 0 else ""


def sections(text):
    return re.findall(r"^## .*?(?=^## |\Z)", text, re.S | re.M)


with open("stone/NOTES.txt", encoding="utf8") as f:
    now = sections(f.read())
had = set(sections(git("show", f"{before}:stone/NOTES.txt"))) if before else set()
new = [s.strip() for s in now if s not in had] if before else [now[0].strip()]
with open("stone/official.txt", encoding="utf8") as f:
    official = f.read().split(maxsplit=2)
was = git("show", f"{before}:stone/official.txt").split() if before else []
with open("target/release-files/SHA256SUMS.txt", encoding="utf8") as f:
    sums = f.read().strip()

print(f"# EQOA Stone UI {version}\n")
print("**Download `EQOA-Stone-UI-Launcher.exe` and run it.** It gets the game, keeps it up to date and starts it. If you have it already, just start it.\n")
print("You need your own *Frontiers* disc image and an account on a server.\n")
print("\n\n".join(new) if new else "Fixes from the official client.")
print(f"\n---\n\nBuilt on the official client of {official[1]} ([{official[0][:8]}](https://github.com/DabDavis/eqoa-rust-client-vanilla/commit/{official[0]})){', which is new in this version' if was and was[0] != official[0] else ''}.\n")
print("A changed version of the [EQOA client](https://github.com/DabDavis/eqoa-rust-client-vanilla) by DabDavis and contributors, under the AGPL 3.0 or later. The complete source is `EQOA-Stone-UI-Source.zip`.\n")
print(f"SHA-256:\n```\n{sums}\n```")
