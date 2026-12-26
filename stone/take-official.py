#!/usr/bin/env python3
"""Brings a newer official client in under the Stone UI. The Stone UI wins.

    python stone/take-official.py [upstream/master] [--report FILE]

Git merges what it can. For each spot both sides changed:
  1. both only added lines there: both are kept, theirs first;
  2. they changed other words of the same line: both changes are kept;
  3. anything else: the Stone UI's lines stay, and what they had is written in the
     report, so that a fix of theirs is not lost without anyone knowing.
Files only the Stone UI has are never touched, and their GitHub workflows are never
taken. The merge is left uncommitted; the report says what happened. Exit code 0:
merged; 2: nothing new; 1: could not be merged.

Which official commit is under the Stone UI is in stone/official.txt. The commit to be
made has the Stone UI's alone before it, not theirs too: GitHub does not let its robot
push commits of others that change workflows.
"""
import argparse
import os
import re
import subprocess
import sys
import tempfile

# (paths where the Stone UI's file always stays as it is; so do all .md files: the one
# README is its own, and theirs are not taken)
OURS_ALWAYS = (".github/", "stone/", "crates/eqoa/src/stone/")
NOW = "stone/official.txt"
HUNK = re.compile(r"^<{7} [^\n]*\n(.*?)^\|{7} [^\n]*\n(.*?)^={7}\n(.*?)^>{7} [^\n]*\n", re.S | re.M)
TOKEN = re.compile(r"\w+|\s+|[^\w\s]")


def git(*args, ok=(0,)):
    p = subprocess.run(["git", *args], capture_output=True, text=True, encoding="utf8", errors="surrogateescape")
    if p.returncode not in ok:
        sys.exit(f"git {' '.join(args)}: {p.stderr.strip() or p.stdout.strip()}")
    return p.stdout


def by_words(mine, base, theirs):
    """The three merged a word at a time, or None where they changed the same words."""
    with tempfile.TemporaryDirectory() as d:
        names = []
        for name, text in (("mine", mine), ("base", base), ("theirs", theirs)):
            names.append(os.path.join(d, name))
            with open(names[-1], "w", encoding="utf8", errors="surrogateescape", newline="\n") as f:
                f.write("".join(t.replace("\\", "\\\\").replace("\n", "\\n") + "\n" for t in TOKEN.findall(text)))
        p = subprocess.run(["git", "merge-file", "-p", "-q", *names], capture_output=True)
        if p.returncode != 0:
            return None
        lines = p.stdout.decode("utf8", "surrogateescape").split("\n")[:-1]
        return "".join(re.sub(r"\\(.)", lambda m: "\n" if m[1] == "n" else m[1], t) for t in lines)


def settle(path, text, said):
    def one(m):
        mine, base, theirs = m.groups()
        line = text[: m.start()].count("\n") + 1
        if not base.strip():
            said.append(("both", path, line, mine, theirs))
            return theirs + mine
        both = by_words(mine, base, theirs)
        if both is not None:
            said.append(("words", path, line, mine, theirs))
            return both
        said.append(("mine", path, line, base, theirs))
        return mine

    return HUNK.sub(one, text)


def fence(text):
    body = "\n".join(l[:300] for l in text.rstrip("\n").split("\n")[:60])
    return f"```\n{body}\n```"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("theirs", nargs="?", default="upstream/master")
    ap.add_argument("--report", default="target/official-update.md")
    a = ap.parse_args()
    if git("status", "--porcelain", "--untracked-files=no").strip():
        sys.exit("there are changes here not committed yet: commit them first")
    new = git("rev-parse", a.theirs + "^{commit}").strip()
    head = git("rev-parse", "HEAD").strip()
    with open(NOW, encoding="utf8") as f:
        base = f.read().split()[0]
    git("cat-file", "-e", base + "^{commit}")
    if base == new:
        print("nothing new")
        sys.exit(2)
    if git("merge-base", new, base).strip() != base:
        sys.exit(f"{new[:8]} does not come after {base[:8]}, which is under the Stone UI now")
    log = git("log", "--no-merges", "--format=- %h %s", f"{base}..{new}").strip()
    # for the merge alone, this commit is said to come after theirs too
    parents = git("log", "-1", "--format=%P", head).split()
    git("replace", "--graft", head, *parents, base)
    try:
        git("-c", "merge.conflictStyle=diff3", "merge", "--no-commit", "--no-ff", new, ok=(0, 1))
    finally:
        git("replace", "-d", head)
    said, trouble = [], []
    # what is always the Stone UI's own
    for path in sorted(set((git("diff", "--name-only", "HEAD") + git("diff", "--name-only", "--diff-filter=U")).split("\n"))):
        if path.startswith(OURS_ALWAYS) or path.endswith(".md"):
            if git("ls-tree", "HEAD", "--", path).strip():
                git("checkout", "HEAD", "--", path)
            else:
                git("rm", "-q", "-f", "--ignore-unmatch", "--", path)
    for entry in sorted(set(git("diff", "--name-only", "--diff-filter=U").split("\n")) - {""}):
        # a file one side deleted has no two versions to settle
        stages = {l.split()[2] for l in git("ls-files", "-u", "--", entry).strip().split("\n")}
        if not {"1", "2", "3"} <= stages:
            if "2" in stages:
                git("checkout", "--ours", "--", entry)
                git("add", "--", entry)
                trouble.append(f"- `{entry}`: they deleted it; the Stone UI's stays")
            else:
                git("rm", "-q", "-f", "--", entry)
                trouble.append(f"- `{entry}`: the Stone UI deleted it; they changed it")
            continue
        with open(entry, encoding="utf8", errors="surrogateescape", newline="") as f:
            text = f.read()
        text = settle(entry, text, said)
        if re.search(r"^(<{7}|>{7}|\|{7}) ", text, re.M):
            sys.exit(f"{entry}: a conflict could not be read")
        with open(entry, "w", encoding="utf8", errors="surrogateescape", newline="") as f:
            f.write(text)
        git("add", "--", entry)
    with open(NOW, "w", encoding="utf8", newline="\n") as f:
        f.write(git("log", "-1", "--format=%H %cs %s", new))
    git("add", "--", NOW)
    for name in ("MERGE_HEAD", "MERGE_MODE", "MERGE_MSG", "AUTO_MERGE"):
        path = git("rev-parse", "--git-path", name).strip()
        if os.path.exists(path):
            os.remove(path)
    lost = [s for s in said if s[0] == "mine"]
    out = [f"# Official update to {new[:8]}", "", f"From {base[:8]}, {log.count(chr(10)) + 1} changes of theirs.", ""]
    out += [f"## Their code not taken ({len(lost)})", ""]
    out += ["Both sides changed these lines and yours stayed. Look for a fix worth having.", ""] if lost else ["None.", ""]
    for _, path, line, was, theirs in lost:
        out += [f"### `{path}` line {line}", "", "It was:", fence(was), "They made it:", fence(theirs), ""]
    out += trouble + ([""] if trouble else [])
    kept = [s for s in said if s[0] != "mine"]
    out += [f"## Both kept ({len(kept)})", ""] + [f"- `{p}` line {n}: {'both added lines' if k == 'both' else 'other words of the same line'}" for k, p, n, _, _ in kept]
    out += ["", "## What they changed", "", log, ""]
    os.makedirs(os.path.dirname(a.report) or ".", exist_ok=True)
    with open(a.report, "w", encoding="utf8", errors="replace", newline="\n") as f:
        f.write("\n".join(out))
    print(f"merged {new[:8]}: {len(kept)} spots with both kept, {len(lost)} where the Stone UI's stayed; {a.report}")


if __name__ == "__main__":
    main()
