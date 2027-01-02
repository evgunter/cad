"""The figures of readout-1.md, from readout-1-units.csv beside it.

Run: python3 readout-1.py. Standard library only; the resampling is seeded.
"""
import csv
import math
import random
import statistics as st
from pathlib import Path

RNG = random.Random(20270102)  # noqa: S311 — a pinned seed for resampling, no secret
ROWS = list(csv.DictReader(open(Path(__file__).with_name("readout-1-units.csv"))))
PAIRS = [r for r in ROWS if r["counted"] == "yes"]
OO = [r for r in PAIRS if r["arm"] == "OO"]
OF = [r for r in PAIRS if r["arm"] == "OF"]
DRAWS = 20000
# Dollars per million tokens: uncached input, cache read, cache write (5 minutes), output.
PRICE = {"Opus": (4, 0.20, 5, 20), "Fable": (8, 0.20, 10, 40)}


def num(row, key):
    v = row[key]
    return None if v in ("missing", "not counted", "no second review") else float(v)


def dollars(row, slot):
    model = "Fable" if row["arm"] == "OF" and slot == 2 else "Opus"
    t = [num(row, f"r{slot}_{k}_tokens") for k in ("uncached_input", "cache_read", "cache_write", "output")]
    if None in t[1:]:
        return None
    return sum((x or 0) * p for x, p in zip(t, PRICE[model], strict=True)) / 1e6


def interval(stat, *groups):
    """95% percentile bootstrap over whole pairs."""
    got = sorted(stat(*[RNG.choices(g, k=len(g)) for g in groups]) for _ in range(DRAWS))
    return got[int(0.025 * DRAWS)], got[int(0.975 * DRAWS)]


def shuffle_p(a, b):
    """How often a random split of the same pairs differs by as much."""
    gap, both, hits = abs(st.mean(a) - st.mean(b)), a + b, 0
    for _ in range(DRAWS):
        RNG.shuffle(both)
        hits += abs(st.mean(both[: len(a)]) - st.mean(both[len(a):])) >= gap - 1e-12
    return hits / DRAWS


def wilson(k, n, z=1.96):
    p, d = k / n, 1 + z * z / n
    mid, half = p + z * z / (2 * n), z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return (mid - half) / d, (mid + half) / d


def compare(name, f, g=None):
    a, b = [f(r) for r in OO], [(g or f)(r) for r in OF]
    lo, hi = interval(lambda x, y: st.mean(x) - st.mean(y), a, b)
    print(f"{name:44} OO {sum(a):5g} ({st.mean(a):.2f})  OF {sum(b):5g} ({st.mean(b):.2f})"
          f"  OO-OF {st.mean(a) - st.mean(b):+.2f} [{lo:+.2f}, {hi:+.2f}]  p {shuffle_p(a, b):.2f}")


def col(key):
    return lambda r: num(r, key)


def wide(slot):
    return lambda r: num(r, f"r{slot}_only_major")


def half(key):
    """The mean of the two reviews of a pair."""
    return lambda r: (num(r, key.format(1)) + num(r, key.format(2))) / 2


def geo(logs):
    return math.exp(st.mean(logs))


S, F = "r{}_only_major_demonstrated", "r{}_only_major_firm"
print(f"fair concurrent pairs: OO {len(OO)}, OF {len(OF)}\n\nPER PAIR")
compare("second alone, demonstrated MAJOR", col(S.format(2)))
compare("  the same, firm", col(F.format(2)))
compare("  the same, wide", wide(2))
compare("  OO read both ways", half(S), col(S.format(2)))
compare("  OO read both ways, firm", half(F), col(F.format(2)))
compare("first alone, demonstrated MAJOR", col(S.format(1)))
compare("  the same, firm", col(F.format(1)))
compare("MAJOR for the second, lower for the first", col("major_by_r2_lower_by_r1"))
compare("MAJOR for the first, lower for the second", col("major_by_r1_lower_by_r2"))
for s in (2, 1):
    for k in ("minor", "note"):
        compare(f"{k.upper()} of review {s} alone", col(f"r{s}_only_{k}"))
for s in (1, 2):
    for k in ("major", "minor", "note"):
        compare(f"all {k.upper()} of review {s}", col(f"r{s}_{k}"))

print("\nPAIRS WITH AT LEAST ONE")
for name, g in (("OO", OO), ("OF", OF), ("both", PAIRS)):
    for key in (S.format(2), F.format(2), S.format(1)):
        k = sum(num(r, key) > 0 for r in g)
        lo, hi = wilson(k, len(g))
        print(f"{name:5}{key:34}{k:3} of {len(g)}  {k / len(g):.0%} [{lo:.0%}, {hi:.0%}]")

print("\nFIRST MINUS SECOND, INSIDE A PAIR")
for name, g in (("OO", OO), ("OF", OF)):
    for key in (S, F):
        d = [num(r, key.format(1)) - num(r, key.format(2)) for r in g]
        lo, hi = interval(st.mean, d)
        print(f"{name} {key.format('N'):34} {st.mean(d):+.2f} [{lo:+.2f}, {hi:+.2f}]")

print("\nWHAT THE SECOND ALONE FOUND, BY WHETHER THE FIRST RAISED A MAJOR")
for label, want in (("first raised none", False), ("first raised one or more", True)):
    for name, g in (("OO", OO), ("OF", OF), ("both", PAIRS)):
        h = [r for r in g if (num(r, "r1_major") > 0) == want]
        k, kf = sum(num(r, S.format(2)) > 0 for r in h), sum(num(r, F.format(2)) > 0 for r in h)
        lo, hi = wilson(k, len(h))
        print(f"{label:26}{name:5}{k:3} of {len(h)} [{lo:.0%}, {hi:.0%}]; firm {kf}")

print("\nCOST: the second review over the first, in one pair (geometric mean)")
COST = {"minutes": lambda r, s: num(r, f"r{s}_minutes"), "output tokens": lambda r, s: num(r, f"r{s}_output_tokens"),
        "cache reads": lambda r, s: num(r, f"r{s}_cache_read_tokens"), "cache writes": lambda r, s: num(r, f"r{s}_cache_write_tokens"),
        "harness total": lambda r, s: num(r, f"r{s}_harness_total_tokens"), "list price, $": dollars}
for what, f in COST.items():
    for name, g in (("OO", OO), ("OF", OF)):
        h = [(f(r, 1), f(r, 2)) for r in g if f(r, 1) and f(r, 2)]
        logs = [math.log(b / a) for a, b in h]
        lo, hi = interval(geo, logs)
        print(f"{what:15}{name}  n {len(h):2}  median first {st.median(a for a, _ in h):>12,.1f}  second {st.median(b for _, b in h):>12,.1f}"
              f"  mean second {st.mean(b for _, b in h):>12,.1f}  ratio {geo(logs):.2f} [{lo:.2f}, {hi:.2f}]")

print("\nWERE THE UNITS ALIKE? The first reviewer is the same model in both arms")
for key in ("r1_major", "r1_minor", "r1_note", "r1_grade_idiom", "r1_grade_tests", "r1_grade_docs", "r1_minutes",
            "r1_output_tokens", "pr_lines_added", "pr_files"):
    a, b = ([num(r, key) for r in g if num(r, key) is not None] for g in (OO, OF))
    print(f"{key:20} OO mean {st.mean(a):>10,.2f} median {st.median(a):>8,g} (n {len(a)})   OF {st.mean(b):>10,.2f} {st.median(b):>8,g} (n {len(b)})   p {shuffle_p(a, b):.2f}")

a, b = ([num(r, S.format(2)) for r in g] for g in (OO, OF))
se = math.sqrt(st.variance(a) / len(a) + st.variance(b) / len(b))
gap = abs(st.mean(a) - st.mean(b))
print(f"\nsmallest difference seen four times in five: {2.8 * se:.2f} per pair;"
      f" pairs an arm to see {gap:.2f}: {(st.variance(a) + st.variance(b)) * (2.8 / gap) ** 2:.0f}")
off = [r for r in ROWS if r["counted"] == "no: row not on main" and r["kind"] == "concurrent"]
a += [num(r, "r2_only_major") for r in off if r["arm"] == "OO"]
b += [num(r, "r2_only_major") for r in off if r["arm"] == "OF"]
lo, hi = interval(lambda x, y: st.mean(x) - st.mean(y), a, b)
print(f"with the {len(off)} rows not on main: OO {sum(a):g}/{len(a)}, OF {sum(b):g}/{len(b)}, {st.mean(a) - st.mean(b):+.2f} [{lo:+.2f}, {hi:+.2f}]")
