#!/usr/bin/env python3
"""Find a Place's list (`extras::finder`): writes crates/eqoa/src/extras/places.rs.

EQOA-Data's Map/zones.json (github.com/Jadiction/EQOA-Data, MIT): its zones,
towns and points of interest (camps, quest targets, rare and raid creatures,
portals and other places), put in the game's world coordinates by the
per-world linear fit of its sheet to the game's map (world 0 fitted on the 29
towns both name, median 4 units off; world 2 on the guide camps, about 100
units). Tunaria and Odus only: the sheet holds no other world.

    python -E -s tools/gen_places.py --eqoa-data ../external/EQOA-Data \\
        [--out crates/eqoa/src/extras/places.rs]
"""

import argparse
import json
import os

# EQOA-Data map (x, y) -> game (x, z): x = a * mx + b, z = c * my + d.
FITS = {
    0: (2.130026, -3626.1, 2.130393, 3799.8),
    2: (2.357471, 3964.1, 2.363101, -17038.4),
}


def map_world(mx, my):
    return 2 if mx < 3700 and my > 7400 else 0


def game_at(mx, my):
    w = map_world(mx, my)
    a, b, c, d = FITS[w]
    return w, round(a * mx + b, 1), round(c * my + d, 1)


def rust_str(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--eqoa-data", default="../external/EQOA-Data")
    ap.add_argument("--out")
    a = ap.parse_args()
    zones = json.load(open(os.path.join(a.eqoa_data, "Map", "zones.json")))

    rows = []
    seen = set()

    def add(kind, name, detail, mx, my):
        name = " ".join(name.split())
        if not name:
            return
        w, x, z = game_at(mx, my)
        key = (kind, name.lower(), w, round(x / 8), round(z / 8))
        if key in seen:
            return
        seen.add(key)
        rows.append((kind, name, detail, w, x, z))

    for t in zones.get("towns", []):
        add("town", t["name"], "town", t["x"], t["y"])
    for zn in zones.get("zones", []):
        add("zone", zn["name"], "zone", zn["x"], zn["y"])
    kinds = {"camp": "camp", "quest": "quest", "rare-mob": "rare", "raid-mob": "raid", "other": "poi"}
    for q in zones.get("pois", []):
        kind = kinds.get(q.get("category", ""), "poi")
        detail = kind
        if kind == "camp":
            lv = q.get("levelRange")
            if lv:
                detail = f"camp {lv}"
        add(kind, q["name"], detail, q["x"], q["y"])

    order = {"town": 0, "zone": 1, "camp": 2, "quest": 3, "rare": 4, "raid": 5, "poi": 6}
    rows.sort(key=lambda r: (order.get(r[0], 9), r[1].lower(), r[3], r[4], r[5]))

    out = []
    out.append("// Code written by tools/gen_places.py; DO NOT EDIT: change the tool and run it again.")
    out.append("//")
    out.append("// EQOA-Data (github.com/Jadiction/EQOA-Data, MIT)'s Map/zones.json: zones, towns and points of")
    out.append("// interest in game world coordinates: what Find a Place looks through (`extras::finder`).")
    out.append("")
    out.append("/// One place the search knows: its name, a short kind/level note and where it stands.")
    out.append("pub struct Entry {")
    out.append("    pub name: &'static str,")
    out.append("    pub detail: &'static str,")
    out.append("    pub kind: &'static str,")
    out.append("    /// `gWorldInfo`'s index: 0 Tunaria, 2 Odus.")
    out.append("    pub world: i16,")
    out.append("    pub x: f32,")
    out.append("    pub z: f32,")
    out.append("}")
    out.append("")
    out.append(f"pub static ENTRIES: &[Entry] = &[")
    for kind, name, detail, w, x, z in rows:
        out.append(f"    Entry {{ name: {rust_str(name)}, detail: {rust_str(detail)}, kind: {rust_str(kind)}, world: {w}, x: {x}, z: {z} }},")
    out.append("];")
    out.append("")
    text = "\n".join(out)
    if a.out:
        open(a.out, "w", encoding="utf-8", newline="\n").write(text)
        print(f"wrote {a.out}: {len(rows)} entries", flush=True)
    else:
        print(text)


if __name__ == "__main__":
    main()
