"""Plants each mutant of PR 7262's table on the tree it runs in, runs the
tests named beside it, records which fail, and restores the files.

Run from the repository root: python3 analysis/oneround/turn-lever/mutants.py
[name ...] [--out FILE]. Results go to FILE (default: mutants-result.txt in
the current directory), one line per run.

The environment is the caller's, and the table was taken in this one:
- CARGO_TARGET_DIR set to a target directory of the run's own;
- CI's test-job build settings exported (`.github/workflows/ci.yml`, job
  `test`): CARGO_PROFILE_{DEV,TEST}_DEBUG=line-tables-only,
  CARGO_PROFILE_TEST_STRIP=debuginfo, CARGO_PROFILE_{DEV,TEST}_OPT_LEVEL=1,
  CARGO_PROFILE_{DEV,TEST}_LTO=off. Without them cargo builds at its default
  settings, slower and larger;
- nothing else building on the box. Each mutant rebuilds geom-brep, topo and
  sweep's test binaries, and one reviewer's run beside an editor-core build
  was killed for memory.
The script sets CARGO_INCREMENTAL=0 itself. It plants each mutant in the
working tree and restores the file after the run, so run it on a clean tree.
"""

import os
import re
import subprocess
import sys
import time

R = "crates/geom-brep/src/reach.rs"
EN = "crates/geom-brep/src/enters.rs"
DH = "crates/geom-brep/src/dihedral.rs"
SL = "crates/topo/src/boolean/slit.rs"
W = "crates/topo/src/wedge_reach.rs"
D = "crates/topo/src/pcurves/decision.rs"
C = "crates/topo/src/cover.rs"

GB = "-p geom-brep -E test(/reach::reach_rows/)"
TW = (
    "-p topo -E test(/wedge_reach::wedge_reach_rows|turn_reach_rows|cover_reach_rows"
    "|rim_face_opposed_rows|touch_sheets_part_rows/)"
)
SLIT = "-p topo -E test(/pole_slit_tests|a_slit_tip_at_a_cone_apex/)"
SW = (
    "-p sweep -E test(/a_plane_through_a_pole_cuts_a_cap|contact_edge_must_carry"
    "|a_finished_body_reads_no_cover/)"
)

ZERO_REFUSED = """        return Err(geom_core::k_stats::gate_rejection(
            rows.name,
            lower,
            band,
            SizedPass::NonZero,
        ));"""
STRADDLES = """        Sign::Positive => Err(geom_core::k_stats::straddle(
            rows.straddle,
            lower,
            upper,
            band,
        )),
        Sign::Negative => Err(geom_core::k_stats::straddle(
            rows.straddle,
            upper,
            lower,
            band,
        )),"""
TURN_REFUSED = """        Err(cause) => Err(geom_brep::WalkStop {
            miss: BranchMiss::Undecided(cause),
            astride: stop.astride,
        }),"""
UNFINISHED = "let reach_read = crate::wedge_reach::wedge_reach_unfinished("
PLANE_PANIC = """    assert!(
        !matches!(surface, Some(Surface::Plane { .. })),"""

def declared(path, const, to):
    """A rows constant re-declared `to` (`EverySign` or `ZeroAsPositive`,
    with its path), its type and its value alike, so the build fails, where
    it fails, at the caller that acts on the answer: the delta reviews'
    `Acts` mutants. The anchor is the constant's block as the tree holds it."""
    with open(path) as fh:
        text = fh.read()
    i = text.index(f"const {const}:")
    old = text[i:text.index("};", i) + 2]
    new = re.sub(r"(?:crate::|geom_brep::)?(?:EverySign|ZeroAsPositive)\b", to, old)
    assert new != old, (path, const)
    return (path, old, new)


M = [
    ("bounds_swapped", [
        (R, "decide_reported(rows.name, reading.at(reach.below()), band)?;",
         "decide_reported(rows.name, reading.at(reach.above(band).unwrap_or(reach.below())), band)?;"),
        (R, "decide_reported(rows.name, reading.at(above), band)?;",
         "decide_reported(rows.name, reading.at(reach.below()), band)?;")], [GB]),
    ("zero_served_below_only", [(R, ZERO_REFUSED, "        return Ok(lower);")], [GB, TW]),
    ("sign_served_above_only", [(R, STRADDLES, "        _ => Ok(A::answer(lower)),")], [GB, TW]),
    ("r2_every_zero_served_from_below", [(R, "    if reach.is_exact() {", "    if true || reach.is_exact() {")],
     [GB, TW, SLIT, SW]),
    ("acts_ignored", [(R, "        sign if A::alike(sign) => Ok(A::answer(lower)),\n", "")], [GB, TW]),
    ("gate_rows_every_sign", [
        declared("crates/topo/src/boolean/join.rs", "RIM_FACE_OPPOSED", "geom_brep::EverySign"),
        declared("crates/topo/src/boolean/reduce.rs", "TOUCH_SHEETS_PART", "geom_brep::EverySign")], [TW]),
    ("acts_second_order_zero_as", [declared(DH, "TANGENT_SECOND_ORDER_ROWS", "crate::ZeroAsPositive")], [GB]),
    ("acts_tube_margin_zero_as", [declared(DH, "TANGENT_TUBE_MARGIN_ROWS", "crate::ZeroAsPositive")], [GB]),
    ("acts_wedge_zero_as", [declared(DH, "DIHEDRAL_WEDGE_ROWS", "crate::ZeroAsPositive")], [GB]),
    ("acts_enters_material_zero_as", [declared(EN, "ENTERS_MATERIAL_ROWS", "crate::ZeroAsPositive")], [GB]),
    ("acts_rider_wall_side_zero_as", [declared(SL, "RIDER_WALL_SIDE_ROWS", "geom_brep::ZeroAsPositive")], [TW]),
    ("acts_rider_wall_bend_zero_as", [declared(SL, "RIDER_WALL_BEND_ACROSS_ROWS", "geom_brep::ZeroAsPositive")], [TW]),
    ("acts_singular_turn_zero_as", [declared(D, "SINGULAR_TURN", "geom_brep::ZeroAsPositive")], [TW]),
    ("cap_no_bound_without_a_cover", [
        (R, "        Some(cover(self.above).map_or(cap, |read| read.min(cap)))",
         "        cover(self.above).map(|read| read.min(cap))")], [GB]),
    ("binding_fold_reads_the_cover", [(R, "            return Some(cap);", "            let _ = cap;")], [GB]),
    ("enters_material_below_only", [
        (EN, "        crate::Levered::first(rise),\n        reach,\n        band,",
         "        crate::Levered::first(rise),\n        crate::ReachBounds::exact(reach.below()),\n        band,")],
     [GB]),
    ("fold_put_back", [(W, "            Some(above)\n        })", "            Some(above.max(self.below))\n        })")], [TW]),
    ("r1_exact_from_below", [(W, "ReachBounds::lazy(self.below, self)", "ReachBounds::exact(self.below)")],
     [TW, SLIT, SW]),
    ("r1_every_reach_unbounded", [(W, "ReachBounds::lazy(self.below, self)", "ReachBounds::below_only(self.below)")],
     [TW, SW]),
    ("door_rebased_run", [("crates/topo/src/euler.rs", UNFINISHED, "let reach_read = crate::wedge_reach(")], [TW]),
    ("door_attach", [("crates/topo/src/attach.rs", "WedgeReach::unfinished(self, band)", "WedgeReach::new(self, band)")],
     [TW]),
    ("door_graft", [("crates/topo/src/boolean/combine.rs", UNFINISHED, "let reach_read = crate::wedge_reach(")], [TW]),
    ("r1_doors_finished_needle_in_comment", [
        ("crates/topo/src/euler.rs", UNFINISHED,
         "// wedge_reach_unfinished(\n            let reach_read = crate::wedge_reach(")], [TW]),
    ("door_tier3", [("crates/topo/src/validate.rs", "let wedges = crate::WedgeReach::new(body, band);",
                     "let wedges = crate::WedgeReach::unfinished(body, band);")], [SW, "-p topo --lib"]),
    ("plane_cover_miss_not_a_bug", [(W, PLANE_PANIC, "    assert!(\n        true,")], [TW]),
    ("curved_cover_miss_kept", [
        (W, "    if crate::cover::holds_points(&cover, points, band) {",
         "    if true || crate::cover::holds_points(&cover, points, band) {")], [TW]),
    ("pole_cap_turn", [
        (C, "Surface::Torus { .. } => surface\n            .cover()\n            .ok()\n",
         "Surface::Torus { .. } => None::<Cover<T>>\n")], [SW]),
    ("turn_minted_above_none", [(D, "&points, band)\n        .map(", "&points, band)\n        .filter(|_| false)\n        .map(")], [SW]),
    ("turn_stored_above_none", [(D, "            above: read.above_now(),", "            above: None,")], [SLIT]),
    ("r1_turn_on_mark_below_only", [(D, TURN_REFUSED, "        Err(_) => Err(stop),")], [TW, SLIT]),
    ("r1_nearer_takes_the_farther_above", [(D, "(Some(a), Some(b)) => Some(a.min(b)),",
                                            "(Some(a), Some(b)) => Some(a.max(b)),")], [TW, SLIT]),
    ("r1_farther_takes_the_nearer", [
        (W, "self.0.below.max(self.1.below)", "self.0.below.min(self.1.below)"),
        (W, "Some(self.0.above()?.max(self.1.above()?))", "Some(self.0.above()?.min(self.1.above()?))")], [TW]),
    ("r1_minted_cover_a_union", [(C, "Some(arcs.hull(held).convex())", "Some(arcs.hull(held))")], [TW]),
    ("r1_minted_cover_first_arc_only", [
        (C, ".reduce(|a, b| Some(a?.hull(b?)))\n            .flatten()?;\n        let held",
         ".reduce(|a, _| a)\n            .flatten()?;\n        let held")], [TW]),
    ("v2_hold_uncharged", [(C, "let near = geom_core::running::distance_toward_zero(near, scale);",
                            "let (near, _) = (near, scale);")], [TW]),
    ("r1_cone_cover_without_apex", [(C, "Surface::Cone { frame, .. } => ruled(Some(frame.origin())),",
                                     "Surface::Cone { .. } => ruled(None),")], [TW]),
]


def main() -> None:
    args = sys.argv[1:]
    out = "mutants-result.txt"
    if "--out" in args:
        i = args.index("--out")
        out = args[i + 1]
        del args[i:i + 2]
    env = dict(os.environ, CARGO_INCREMENTAL="0")
    for name, edits, runs in M:
        if args and name not in args:
            continue
        files = sorted({f for f, _, _ in edits})
        for f, old, new in edits:
            with open(f) as fh:
                text = fh.read()
            assert text.count(old) == 1, (name, f, old)
            with open(f, "w") as fh:
                fh.write(text.replace(old, new))
        try:
            for r in runs:
                t = time.time()
                cmd = ["cargo", "nextest", "run", "--cargo-quiet", "--no-fail-fast", *r.split()]
                p = subprocess.run(cmd, env=env, capture_output=True, text=True)
                text = p.stdout + p.stderr
                fails = sorted({
                    line.strip().split("] ")[-1]
                    for line in text.splitlines()
                    if line.strip().startswith(("FAIL", "SIGABRT", "TIMEOUT"))
                })
                built = "error[" not in text and "could not compile" not in text
                with open(out, "a") as o:
                    o.write(f"{name}\t{r}\t{int(time.time() - t)}s\t"
                            f"{'builds' if built else 'DOES NOT BUILD'}\t{len(fails)} failed\n")
                    for line in fails:
                        o.write(f"    {line[:200]}\n")
        finally:
            subprocess.run(["git", "checkout", "--", *files], check=True)
    with open(out, "a") as o:
        o.write("DONE\n")


if __name__ == "__main__":
    main()
