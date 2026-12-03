"""Mutants of the fold-back fix pass: apply one by name to injective.rs.

Usage: python3 muts.py <name> [<name> ...]   (applies all named, in order)
       python3 muts.py --list
"""
import sys

P = "/home/user/cad/crates/topo/src/injective.rs"
ZERO = "    if step.lo() == 0.0 && step.hi() == 0.0 {\n        return true;\n    }\n    line_advances(l, column, toward(!onward), band)"
M = {
    # --- reviewer A
    "A1_stop_ignored": [("let stop = through.filter(|th| th.stops).map(|th| th.end);", "let stop: Option<End> = None;")],
    "A2_finish_stop_off": [("let (at_first, at_last) = (stop == Some(End::Start), stop == Some(End::Finish));", "let (at_first, at_last) = (stop == Some(End::Start), false);")],
    "A3_reaches_end_true": [(".is_some_and(|&((_, i), offset)| offset == 0.0 && i == end.pick((0, PIECES - 1)))", ".is_some_and(|&((_, i), offset)| { let _ = (i, offset); true })")],
    "A4_zero_step_false": [(ZERO, ZERO.replace("return true;", "return false;"))],
    "A5_undecided_accepted": [("    line_advances(l, column, toward(!onward), band)\n}", "    column_advance(step * at(l.speed[column.index()]), band) != Some(toward(onward))\n}")],
    "A6_beside_dropped": [("                    && beside.is_empty()\n", "")],
    "A7_onward_flipped": [("let onward = rising != (th.end == End::Start);", "let onward = rising == (th.end == End::Start);")],
    "A11_stops_conic": [("    if stops && conic {\n        return Err(Unpresented::Structural(Stuck::at(c.vertex)));\n    }\n", "")],
    # --- reviewer B
    "B2_decided_false": [("    line_advances(l, column, toward(!onward), band)\n}", "    { let _ = toward(!onward); false }\n}")],
    "B4_straddle_is_zero": [("    if step.lo() == 0.0 && step.hi() == 0.0 {\n        return true;", "    if step.lo() <= 0.0 && step.hi() >= 0.0 {\n        return true;")],
    "B5_start_end_dropped": [("        if !reaches_end(&run, End::Start) {\n            return None;\n        }", "")],
    "B6_finish_end_dropped": [("        if !reaches_end(&run, End::Finish) {\n            return None;\n        }", "")],
    "B7_stop_flipped": [("let stop = through.filter(|th| th.stops).map(|th| th.end);", "let stop = through.filter(|th| th.stops).map(|th| match th.end { End::Start => End::Finish, End::Finish => End::Start });")],
    "B9_onward_to_stays_behind_flipped": [("&& stays_behind(&l, column, onward, band)", "&& stays_behind(&l, column, !onward, band)")],
    "B10_clip_near_side": [("let clipped = if onward { (a0, vc.hi()) } else { (vc.lo(), a1) };", "let clipped = if onward { (a0, vc.lo()) } else { (vc.hi(), a1) };")],
    "B10b_clip_midpoint": [("let clipped = if onward { (a0, vc.hi()) } else { (vc.lo(), a1) };", "let clipped = if onward { (a0, mid(vc)) } else { (mid(vc), a1) };")],
    "B12_corner_run_dropped": [("                    && !th.corner.run\n", "")],
    "B13_no_other_copy_off": [("    no_other_copy(surface, ends, k, r)?;\n", "")],
    "B14_t_whole": [("            let to_vertex = |(x, y), run| {\n                let t = th.end.pick(((th.t, tb), (ta, th.t)));", "            let to_vertex = |(x, y), run| {\n                let t = (ta, tb);")],
    # --- this pass
    "G_stops_guard_dropped": [("    if through.is_some_and(|th| th.stops) {\n        return None;\n    }\n", "")],
    "H_clip_at_vertex_alone": [("                        column.of((l.near[0], l.near[1])),\n", "                        column.of((vertex[0], vertex[1])),\n")],
    "H2_hull_within_dropped": [("                    if !within(vc, (a0, a1)) {\n                        return None;\n                    }\n", "")],
    "HELD_params_dropped": [("if !(ts <= th.t && th.t <= te && within(ends.along(th.t), (a0, a1)) && within(held, rb))", "if !(within(ends.along(th.t), (a0, a1)) && within(held, rb))")],
    # --- the PR's own
    "P1_stays_behind_true": [("fn stays_behind(l: &Leaving, column: Axis, onward: bool, band: Band) -> bool {\n", "fn stays_behind(l: &Leaving, column: Axis, onward: bool, band: Band) -> bool {\n    if true { let _ = (l, column, onward, band); return true; }\n")],
    "P3_face_side_dropped": [("                    && l.leaves == Leaves::Face\n                    && stays_behind", "                    && stays_behind")],
}
# Reviewer aliases (one mutant, two names).
ALIAS = {"B1": "A4_zero_step_false", "B3": "A5_undecided_accepted", "B8": "A1_stop_ignored",
         "B11": "A6_beside_dropped", "B15": "A11_stops_conic"}

if sys.argv[1] == "--list":
    print("\n".join(M))
    sys.exit()
s = open(P).read()
for name in sys.argv[1:]:
    for a, b in M[ALIAS.get(name, name)]:
        assert s.count(a) == 1, (name, a, s.count(a))
        s = s.replace(a, b)
open(P, "w").write(s)
