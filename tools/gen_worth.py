#!/usr/bin/env python3
"""What a merchant pays for each thing in the game (`floats::worth`): writes
crates/eqoa/src/extras/worth.txt.gz.

The server sends a thing's value with the thing, so this is only for what the player has
not been shown: what a creature drops, what Find finds. It is taken from the open database
eqoa-server's owner publishes (github.com/DabDavis/eqoa-server, its Releases:
eqoa-open-<date>.db.gz): the things' names and values, nothing else.

    python -E -s tools/gen_worth.py --db eqoa.db

A thing a line, in the order of their bytes: its name in small letters, its value, and the
most where things of one name have several, parted by tabs.
"""

import argparse
import gzip
import os
import sqlite3


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--db", required=True)
    ap.add_argument("--out", default="crates/eqoa/src/extras/worth.txt.gz")
    a = ap.parse_args()
    db = sqlite3.connect(f"file:{a.db}?mode=ro", uri=True)
    known = {}
    for name, value in db.execute("SELECT itemname, itemcost FROM itempattern"):
        k = " ".join(name.split()).lower()
        if k:
            low, high = known.get(k, (value, value))
            known[k] = (min(low, value), max(high, value))
    lines = [f"{k}\t{low}" if low == high else f"{k}\t{low}\t{high}" for k, (low, high) in known.items()]
    lines.sort(key=lambda l: l.split("\t")[0].encode("utf-8"))
    with open(a.out, "wb") as o:
        with gzip.GzipFile(filename="", mode="wb", fileobj=o, compresslevel=9, mtime=0) as z:
            z.write(("\n".join(lines) + "\n").encode("utf-8"))
    print(f"wrote {a.out}: {len(lines)} names, {os.path.getsize(a.out)} bytes packed", flush=True)


if __name__ == "__main__":
    main()
