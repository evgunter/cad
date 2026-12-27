#!/usr/bin/env python3
"""compare.py <before.tsv> <after.tsv>: the results that `before` builds and
`after` does not, and the other way, by what is said; and the volumes that moved.

A result that `before` built counts as sound where the scene's volumes add up:
A - B with A & B is A, A | B with A & B is A + B, B - A with A & B is B (its own first operand), each
to 1e-6. One whose A & B did not build is `alone`: its volume is held by nothing
but the validators."""
import collections
import re
import sys


def read(path):
    out = {}
    for line in open(path):
        seed, step, op, told, a, b, said = line.rstrip("\n").split("\t")
        out[(int(seed), step, op)] = (told, float(a), float(b), said)
    return out


def volume(said):
    if said.startswith("ok "):
        return float(said[3:])
    return 0.0 if said == "empty" else None


def why(said):
    if said.startswith("refused") and "which side of a curved face" in said:
        tail = said.split("cannot be read")[-1]
        return "SIDE UNREAD" + re.sub(r"[-\d.e]+", "#", tail)[:110]
    return re.sub(r"[-+]?\d[\d.e+-]*", "#", said)[:170]


def sums(rows, key):
    seed, step, op = key
    told, a, b, said = rows[key]
    got = volume(said)
    if op == "chain":
        return "alone"
    both = rows.get((seed, step, "Intersect"))
    both = both and volume(both[3])
    if both is None or op == "Intersect":
        less = rows.get((seed, step, "Subtract"))
        less = less and volume(less[3])
        if op == "Intersect" and less is not None:
            return "sound" if abs(less + got - a) < 1e-6 else "WRONG"
        return "alone"
    want = {"Subtract": a - both, "Union": a + b - both, "Reverse": a - both}[op]
    return "sound" if abs(got - want) < 1e-6 else "WRONG"


def main():
    before, after = read(sys.argv[1]), read(sys.argv[2])
    shared = before.keys() & after.keys()
    built = lambda rows, keys: sum(volume(rows[k][3]) is not None for k in keys)
    scenes = lambda rows: len({k[0] for k in rows})
    print(f"scenes {scenes(before)} / {scenes(after)}, results asked {len(before)} / {len(after)}, "
          f"of both {len(shared)}: built {built(before, shared)} / {built(after, shared)}")
    for name, one, two in (("BUILT BEFORE, NOT AFTER", before, after), ("BUILT AFTER, NOT BEFORE", after, before)):
        found = collections.defaultdict(list)
        for key in sorted(shared):
            if volume(one[key][3]) is not None and volume(two[key][3]) is None:
                found[why(two[key][3])].append((key, sums(one, key)))
        print(f"\n{name}: {sum(map(len, found.values()))}")
        for said, keys in sorted(found.items(), key=lambda f: -len(f[1])):
            held = collections.Counter(s for _, s in keys)
            print(f"  {len(keys)} in {len({k[0] for k, _ in keys})} scenes, {dict(held)}: {said}")
            for key, held in keys[:4]:
                print(f"      {key} {one[key][0]} [{held}] {one[key][3]}")
    moved = [k for k in sorted(shared) if None not in (v := (volume(before[k][3]), volume(after[k][3]))) and abs(v[0] - v[1]) > 1e-6]
    print(f"\nVOLUMES MOVED: {len(moved)}")
    for k in moved[:10]:
        print("   ", k, before[k][0], before[k][3], after[k][3])
    for name, rows in (("before", before), ("after", after)):
        wrong = [k for k in rows if volume(rows[k][3]) is not None and sums(rows, k) == "WRONG"]
        side = [k for k in rows if "which side of a curved face" in rows[k][3]]
        print(f"{name}: volumes that do not add up {len(wrong)} {wrong[:6]}; sides unread {len(side)}; "
              f"panics {sum(r[3] == 'panic' for r in rows.values())}; unsound {sum(r[3].startswith('unsound') for r in rows.values())}")


main()
