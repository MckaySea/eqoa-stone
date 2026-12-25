#!/usr/bin/env python3
"""The Find window's and the drops' database (`extras::database`): writes
crates/eqoa/src/extras/database.txt.gz.

EQOA-Data (github.com/Jadiction/EQOA-Data, ISC): its items, spells, class
masteries and quest guides, a record a line, its fields parted by tabs and the
lines of a long text by 0x1F, with the classes, races, wear slots, attack types
and stats as the game's own numbers.

    python -E -s tools/gen_database.py --eqoa-data ../external/EQOA-Data
"""

import argparse
import glob
import gzip
import json
import os
import re

CLASS = ["WAR", "RAN", "PAL", "SK", "MNK", "BRD", "ROG", "DRU", "SHM", "CLR", "MAG", "NEC", "ENC", "WIZ", "ALC"]
RACE = ["HUM", "ELF", "DELF", "GNO", "DWF", "TRL", "BAR", "HLF", "ERU", "OGR"]
STAT = {"str": 0, "sta": 1, "agi": 2, "dex": 3, "wis": 4, "int": 5, "cha": 6, "hp": 8, "pow": 10, "hot": 12, "pot": 13, "ac": 14, "pr": 22, "dr": 23, "fr": 24, "cr": 25, "lr": 26, "ar": 27}
WEAR = {"head": 1, "robe": 2, "earring": 3, "neck": 4, "chest": 5, "forearm": 6, "twoForearm": 7, "ring": 8, "belt": 9, "legs": 10, "feet": 11, "primary": 12, "shield": 13, "secondary": 14, "twoHand": 15, "bow": 16, "thrown": 17, "held": 18, "hands": 19, "fishing": 20, "weaponCraft": 22, "armorCraft": 23}
ATTACK = {"oneHandSlash": 1, "twoHandSlash": 2, "oneHandBlunt": 3, "twoHandBlunt": 4, "oneHandPierce": 5, "twoHandPierce": 6, "bow": 7, "crossbow": 8, "throw": 10}
PLAIN = {"\u2018": "'", "\u2019": "'", "\u201c": '"', "\u201d": '"', "\u2013": "-", "\u2014": "-", "\u2026": "...", "\u00a0": " ", "\u2192": "->", "\u2190": "<-", "\u00d7": "x", "\u2022": "-", "\u2705": "", "\u2248": "~"}


def plain(s):
    s = "".join(PLAIN.get(c, c) for c in str(s or ""))
    s = "".join(c for c in s if c in "\n\t" or 0x20 <= ord(c) < 0x7F or 0xC0 <= ord(c) < 0x180)
    return re.sub(r"[ \t]+", " ", s).strip()


def one(s):
    return " ".join(plain(s).split())


def mask(v, names):
    if not v or "ALL" in v:
        return -1
    return sum(1 << names.index(n) for n in set(v))


def prose(md):
    """A guide's markdown as lines: a heading starts with '#', a list's line with '- '."""
    out = []
    for l in plain(md.replace("\ufe0f", "").replace("\u20e3", "")).split("\n"):
        l = re.sub(r"!\[[^\]]*\]\([^)]*\)", "", l.strip())
        l = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", l)
        l = re.sub(r"<[^>]+>", "", l)
        l = l.lstrip("> ").replace("**", "").replace("__", "").replace("`", "'")
        l = re.sub(r"(?<!\w)\*(?!\s)(.+?)\*", r"\1", l)
        if re.fullmatch(r"[-*_=\s]*", l) or re.fullmatch(r"\|?[\s:|-]+\|?", l):
            l = ""
        if l.startswith("|"):
            l = "- " + ", ".join(c.strip() for c in l.strip("|").split("|") if c.strip())
        h = re.match(r"#+\s*(.*)", l)
        if h:
            l = "#" + h.group(1).strip(" :-") if h.group(1).strip() else ""
        l = re.sub(r"^[*\u2022]\s+", "- ", l)
        if l or (out and out[-1]):
            out.append(" ".join(l.split()))
    while out and not out[-1]:
        out.pop()
    return out


def field(text, *names):
    for n in names:
        m = re.search(r"(?:^|\n)[^\w\n]*" + n + r"[^\w\n]*:[^\w\n]*([^\n]+)", text, re.I)
        if m:
            return one(re.sub(r"\*+", "", m.group(1)))
    return ""


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--eqoa-data", default="../external/EQOA-Data")
    ap.add_argument("--out", default="crates/eqoa/src/extras/database.txt.gz")
    a = ap.parse_args()
    root = a.eqoa_data
    load = lambda f: json.load(open(f, encoding="utf-8"))
    rows, seen = [], set()

    def put(*f):
        f = ["" if v is None else str(v) for v in f]
        assert not any("\t" in v or "\n" in v for v in f), f
        r = "\t".join(f)
        if r not in seen:
            seen.add(r)
            rows.append(r)

    for f in sorted(glob.glob(os.path.join(root, "Information/databases/items/*.json"))):
        for i in load(f)["items"]:
            q, s = i.get("requirements") or {}, i.get("source") or {}
            kind = i["type"]
            attack = ATTACK.get(i.get("attackType"), 0)
            # (the ones of no kind it names, by how they are swung)
            wear = WEAR.get(kind, {1: 12, 3: 12, 5: 12, 2: 15, 4: 15, 6: 15, 7: 16, 8: 16, 10: 17}.get(attack, -1))
            stats = ",".join(f"{STAT[k]}:{v}" for k, v in (i.get("stats") or {}).items() if k in STAT and v)
            proc = (i.get("stats") or {}).get("proc")
            desc = one(i.get("description"))
            if proc:
                desc = (desc + " " if desc else "") + f"Effect: {one(proc)}."
            if i.get("assignedAttributes"):
                desc = (desc + " " if desc else "") + f"Used in {kind}, a {i.get('rarity', 'common')} one for {', '.join(i['assignedAttributes']).upper()}."
            flags = ("t" if i.get("noTrade") else "") + ("l" if i.get("lore") else "") + ("r" if i.get("rent") else "")
            put("I", one(i["name"]), kind, wear, q.get("level") or 0, mask(q.get("class"), CLASS), mask(q.get("race"), RACE), stats, i.get("damage") or 0, attack, i.get("itemHp") or 0, i.get("durability") or 0, i.get("maxStack") or 1, flags, s.get("type"), one(s.get("name")), one(s.get("location")), desc)
    items = len(rows)
    for f in sorted(glob.glob(os.path.join(root, "Information/databases/spells/*.json"))):
        d = load(f)
        for l in d["list"]:
            for s in l["abilities"]:
                put("S", one(s["name"]), one(d["title"]), l["level"], one(s.get("source")), one(s.get("icon")), one(s.get("description")))
    spells = len(rows) - items
    for f in sorted(glob.glob(os.path.join(root, "Information/databases/cms/*.json"))):
        d = load(f)
        for g in d["groups"]:
            for m in g["cms"]:
                ranks = []
                for r in m["ranks"]:
                    q, e = r.get("requirements") or {}, r.get("effects") or {}
                    need = [f"level {q['level']}"] if q.get("level") else []
                    need += [f"{v} {k}" for k, v in (q.get("stats") or {}).items()]
                    need += [x["name"] for x in q.get("requiredAbilities") or []]
                    gives = [f"{k} {'' if str(v)[0] in '+-' else '+'}{v}" for k, v in (e.get("stats") or {}).items()] + [f"{x['name']}" for x in e.get("addAbilities") or []]
                    ranks.append(f"#{r['name']}")
                    ranks.append(f"{r.get('cmCost', 0)} points" + (f", needs {', '.join(need)}" if need else ""))
                    if gives:
                        ranks.append("Gives " + ", ".join(gives))
                where = one(d["title"]).replace(" Class Masteries", "").replace(" Masteries", "")
                group = one(g["name"])
                put("M", one(m["name"]), where, "" if group in ("Class Masteries", where) else group, one(m.get("description")), "\x1f".join(one(x) for x in ranks))
    masteries = len(rows) - items - spells

    def guide(title, part, text, about=None):
        about = about or text
        put("G", one(title), part, field(about, "Level", "Levels"), field(about, "Class", "Classes"), field(about, "Quest NPC", "NPC", "Starting NPC"), field(about, "Location", "Zone"), "\x1f".join(prose(text)))

    for f in sorted(glob.glob(os.path.join(root, "Quests/**/*.json"), recursive=True)):
        if f.endswith("_meta.json"):
            continue
        d = load(f)
        part = os.path.relpath(f, os.path.join(root, "Quests")).replace("\\", "/").split("/")
        g, key = d["guide"], one(d["key"])
        if part[0] == "1-20":
            guide(f"{part[1].replace('-', ' ').title()} {key}, levels 1 to 20", "City quests", g)
            continue
        if part[0] == "17":
            guide(f"{key}, level 17", "City quests", g)
            continue
        name = {"23-47": "Level {} quests", "53-59": "Level {} quests", "30,40,49": "Epic quests, {}", "60": "Level 60 epic, {}", "TankExemplar": "{} Exemplar", "Weres": "{}"}.get(part[0], "{}").format(key)
        kind = {"Portal": "Portal quests", "Weres": "Were quests", "HuntAndGather": "Hunt and gather", "TankExemplar": "Exemplar quests", "60": "Epic quests", "30,40,49": "Epic quests"}.get(part[0], "Quests")
        cuts = re.split(r"(?m)^(?=## )", g)
        parts = [c for c in cuts if re.match(r"## .*Quest \d+:", c) or (c.startswith("## ") and "Quest Name:" in c)]
        if len(parts) > 1 and part[0] != "30,40,49":
            for c in parts:
                t = one(re.sub(r"^##\s*", "", c.split("\n")[0]).replace("*", ""))
                t = re.sub(r"^\W*Quest \d+:\s*", "", t)
                t = re.sub(r"\s*\(ABILITY\)", ", for an ability", t)
                if part[0][0].isdigit():
                    t = f"{re.sub(rf'^{key} | {key}$', '', t)}, level {key}"
                guide(t, kind, c)
        else:
            guide(name, kind, g)
    mc = load(os.path.join(root, "Information/mastercraft.json"))
    for cls, by in mc["classes"].items():
        lines = []

        def tell(v, k=""):
            if isinstance(v, dict):
                for kk, vv in v.items():
                    kk = one(re.sub(r"(?<=[a-z])(?=[A-Z])", " ", kk)).capitalize()
                    if isinstance(vv, (dict, list)):
                        lines.append("#" + kk if not k else kk + ":")
                        tell(vv, kk)
                    elif vv not in (None, ""):
                        lines.append(f"- {kk}: {one(vv)}")
            elif isinstance(v, list):
                for x in v:
                    if isinstance(x, (dict, list)):
                        tell(x, k or "x")
                    else:
                        lines.append(f"- {one(x)}")

        for lv, s in by.items():
            lines.append(f"#Level {lv}")
            tell(s, "x")
        put("G", f"{cls} mastercraft sets", "Crafting", "", cls, "", "", "\x1f".join(lines))
    text = "\n".join(rows) + "\n"
    assert "\r" not in text
    with open(a.out, "wb") as o:
        with gzip.GzipFile(filename="", mode="wb", fileobj=o, compresslevel=9, mtime=0) as z:
            z.write(text.encode("utf-8"))
    print(f"wrote {a.out}: {items} items, {spells} spells, {masteries} masteries, {len(rows) - items - spells - masteries} guides; {len(text)} bytes, {os.path.getsize(a.out)} packed", flush=True)


if __name__ == "__main__":
    main()
