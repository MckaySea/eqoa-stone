#!/usr/bin/env python3
"""What the drops' window knows of a server's loot categories (`extras::loot`): writes
crates/eqoa/src/extras/loot.txt.gz.

The server says of a category only its name, its chance a kill and how many things it may
be ("uncommon: one of 41 items"). Which things, and how likely each is, is in the open
database eqoa-server's owner publishes (github.com/DabDavis/eqoa-server, its Releases:
eqoa-open-<date>.db.gz), in the tables its corpses roll from. Taken of it are the names of
what each category holds, their weights and levels, and which region each creature's loot
is; nothing else.

    python -E -s tools/gen_loot.py --db eqoa.db --date 2026-12-19

A record a line, its fields parted by tabs, a list's by 0x1F:

    V  the database's date
    I  a thing: its name, its level, g gear or s a class's scroll (what the creature's
       level leaves out: the server's lootFits); told of by its number, from 0
    R  a category's chance a kill, or the shares of none, one, two of it... at once
    C  a region, and the creatures whose loot is that region's
    P  a category, a region (* any), the creatures' levels it is for, and its things with
       their weights
    O  a category, levels, things with their weights, and the creatures it is the own of
"""

import argparse
import collections
import gzip
import os
import sqlite3

SCROLL_ICON = -607649328
EVERY_CLASS = 0x7FFF
THROWN = 10


def key(name):
    """The server's NPCClassKey."""
    n = name.strip().lower()
    return (n[:-1] if n.endswith("$") else n).strip()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--db", required=True)
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default="crates/eqoa/src/extras/loot.txt.gz")
    a = ap.parse_args()
    db = sqlite3.connect(f"file:{a.db}?mode=ro", uri=True)
    q = lambda s: db.execute(s).fetchall()
    signed = lambda v: v - (1 << 32) if v >= 1 << 31 else v
    rows, number = [], {}

    def put(*f):
        f = [str(v) for v in f]
        assert not any(c in v for v in f for c in "\t\n\r"), f
        rows.append("\t".join(f))

    put("V", a.date)
    used = "SELECT DISTINCT patternid FROM lootpool WHERE weight > 0"
    for pid, name, level, slot, attack, classes, icon in q(f"SELECT patternid, itemname, levelreq, equipslot, attacktype, classuse, itemicon FROM itempattern WHERE patternid IN ({used}) ORDER BY patternid"):
        mask = classes & EVERY_CLASS
        scroll = signed(icon) == SCROLL_ICON and slot == -1 and mask not in (0, EVERY_CLASS)
        gear = 1 <= slot <= 19 and attack != THROWN
        number[pid] = len(number)
        put("I", " ".join(name.split()), level, "" if level <= 0 else "s" if scroll else "g" if gear else "")
    preset = q("SELECT name FROM lootpreset WHERE active <> 0 ORDER BY name LIMIT 1")[0][0]
    for cat, rate, counts in q(f"SELECT DISTINCT category, rate, counts FROM lootrate WHERE preset = '{preset}' ORDER BY category, rate, counts"):
        if counts or rate > 0:
            put("R", cat, counts.replace(" ", "") or f"{rate:.10g}")
    region, exact = {}, set()
    for name, where in q("SELECT npc_name, region FROM lootcreature ORDER BY rowid"):
        k = key(name)
        if name.startswith("#") and name[1:].isdigit():
            continue  # one spawn's, told by a number the client is not told
        if k not in region or (name == k and k not in exact):
            region[k] = where
        if name == k:
            exact.add(k)
    by = collections.defaultdict(list)
    for k, where in region.items():
        by[where].append(k)
    for where in sorted(by):
        put("C", where, "\x1f".join(sorted(by[where])))
    pools, own = collections.defaultdict(list), collections.defaultdict(lambda: collections.defaultdict(list))
    for cat, where, npc, pid, weight, low, high in q("SELECT category, region, npc_name, patternid, weight, minlevel, maxlevel FROM lootpool WHERE weight > 0 ORDER BY id"):
        if npc:
            own[cat, low, high][npc].append((number[pid], weight))
        else:
            pools[cat, where, low, high].append((number[pid], weight))
    things = lambda v: ",".join(f"{i}:{w}" for i, w in v)
    for (cat, where, low, high), v in sorted(pools.items()):
        put("P", cat, where, low, high, things(v))
    for (cat, low, high), who in sorted(own.items()):
        same = collections.defaultdict(list)
        for npc, v in who.items():
            same[things(v)].append(npc)
        for v, names in same.items():
            put("O", cat, low, high, v, "\x1f".join(sorted(names)))
    with open(a.out, "wb") as o:
        with gzip.GzipFile(filename="", mode="wb", fileobj=o, compresslevel=9, mtime=0) as z:
            z.write(("\n".join(rows) + "\n").encode("utf-8"))
    print(f"wrote {a.out}: {len(number)} things, {len(region)} creatures, {len(rows)} lines, {os.path.getsize(a.out)} bytes packed", flush=True)


if __name__ == "__main__":
    main()
