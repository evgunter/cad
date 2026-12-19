"""Plants each mutant of the admission-floor unit's table on the tree it runs
in, runs the tests named beside it, records which fail, and restores the
file.

Run from the repository root:
    python3 analysis/oneround/admission-floor/mutants.py [name ...] [--out FILE]
Results go to FILE (default: mutants-result.txt in the current directory),
one line per mutant. CARGO_TARGET_DIR is the caller's; the script sets
CARGO_INCREMENTAL=0. It edits the working tree and restores each file after
its run, so run it on a clean tree.

A mutant is RED when at least one of its tests fails; every mutant here must
be red.
"""

import os
import subprocess
import sys
import time

TOL = "crates/geom-core/src/tolerance.rs"
FAM = "crates/geom-core/tests/admission_families.rs"
BOX = "crates/geom-brep/src/session_box.rs"
CON = "crates/geom/src/curves/conic.rs"

FLOOR_TEST = (
    "-p geom-core -E test(/the_floor_is_the_rounding_budget_at_the_session_boxs_diagonal"
    "|every_family_holds_its_reading_within_the_floor_at_the_diagonal/)"
)
FAMILY_TEST = "-p geom-core -E test(/every_family_holds_its_reading_within_the_floor_at_the_diagonal/)"
KINDS_TEST = "-p geom-brep -E test(/every_carrier_kinds_stored_lengths_are_asked_against_the_reach/)"
HELD_TEST = "-p geom-brep -E test(/a_carrier_held_about_a_point_of_its_piece_is_asked_that_point_alone/)"

# name: (file, old text, new text, tests, what it plants)
MUTANTS = {
    "floor-16u-box": (
        TOL,
        "pub const ADMISSION_FLOOR: f64 = ROUNDING_BUDGET_UNITS * UNIT_ROUNDOFF * SESSION_BOX_DIAGONAL;",
        "pub const ADMISSION_FLOOR: f64 = 16.0 * UNIT_ROUNDOFF * SESSION_BOX_EXTENT;",
        FLOOR_TEST,
        "the constant: main's 16·u·box back",
    ),
    "reach-no-refusal": (
        BOX,
        "    let reach = geom_core::tolerance::rounding_reach(band.zero(), band.k());\n    lengths\n        .iter()",
        "    let reach = geom_core::tolerance::rounding_reach(band.zero(), band.k());\n    if reach > 0.0 {\n        return None;\n    }\n    lengths\n        .iter()",
        KINDS_TEST,
        "the reach door: no length is ever past the reach",
    ),
    "reach-refuses-arc-held": (
        CON,
        "            Held::Arc { .. } => crate::StoredLengths::of(&[(Anchor, at)]),",
        "            Held::Arc { .. } => crate::StoredLengths::of(&[\n"
        "                (Centre, at),\n"
        "                (SemiAxis, self.semi_u.get()),\n"
        "                (SemiAxis, self.semi_v.get()),\n"
        "            ]),",
        HELD_TEST,
        "the reach door: an arc-held ellipse asked for its centre and semi-axes",
    ),
    "family-charged-slack": (
        FAM,
        "            let s = spread(*v, *e);",
        "            let s = spread(*v + 16.0 * UNIT_ROUNDOFF * SESSION_BOX_DIAGONAL, *e);",
        FAMILY_TEST,
        "the family test: the f64 reading charged with a slack of 16 u·D",
    ),
}


def run(name, out):
    path, old, new, tests, what = MUTANTS[name]
    text = open(path).read()
    if text.count(old) != 1:
        out.write(f"{name}: ANCHOR MOVED in {path}\n")
        return
    open(path, "w").write(text.replace(old, new))
    try:
        env = dict(os.environ, CARGO_INCREMENTAL="0")
        t = time.time()
        p = subprocess.run(
            ["cargo", "nextest", "run", "--no-fail-fast", *tests.split(" ", 2)[:2], "-E", tests.split(" -E ", 1)[1]],
            capture_output=True, text=True, env=env,
        )
        log = p.stdout + p.stderr
        failed = sorted({ln.split(") ", 1)[1].strip() for ln in log.splitlines() if ln.lstrip().startswith("FAIL [") and ") " in ln})
        built = "error[" not in log and "could not compile" not in log
        verdict = "RED" if failed else ("BUILD-FAILED" if not built else "GREEN (mutant survives)")
        out.write(f"{name} ({what}): {verdict} in {time.time() - t:.0f} s; failing: {', '.join(failed) or '-'}\n")
    finally:
        open(path, "w").write(text)
    out.flush()


def main():
    args = sys.argv[1:]
    dest = "mutants-result.txt"
    if "--out" in args:
        i = args.index("--out")
        dest = args[i + 1]
        del args[i : i + 2]
    names = args or list(MUTANTS)
    with open(dest, "a") as out:
        for n in names:
            run(n, out)


if __name__ == "__main__":
    main()
