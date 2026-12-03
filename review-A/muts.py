import sys
M = {
 "M1_stop_ignored": [("let stop = through.filter(|th| th.stops).map(|th| th.end == End::Start);", "let stop: Option<bool> = None;")],
 "M2_at_last_off": [("let (at_first, at_last) = (stop == Some(true), stop == Some(false));", "let (at_first, at_last) = (stop == Some(true), false);")],
 "M3_at_end_true": [("offset == 0.0 && i == if last { PIECES - 1 } else { 0 }", "{ let _ = (offset, i, last); true }")],
 "M4_zero_step_false": [("    if step.lo() == 0.0 && step.hi() == 0.0 {\n        return true;", "    if step.lo() == 0.0 && step.hi() == 0.0 {\n        return false;")],
 "M5_inband_accepted": [("interval_sign_as(advance, SELF_INTERSECTION_COLUMN, band) == Some(back)", "interval_sign_as(advance, SELF_INTERSECTION_COLUMN, band) != Some(if back == Sign::Negative { Sign::Positive } else { Sign::Negative })")],
 "M6_beside_dropped": [("                    && beside.is_empty()\n                    && l.leaves == Leaves::Face", "                    && l.leaves == Leaves::Face")],
 "M7_onward_flipped": [("let onward = rising != (th.end == End::Start);", "let onward = rising == (th.end == End::Start);")],
 "M11_stops_conic": [("    if stops && conic {\n        return Err(Unpresented::Structural(Stuck::at(c.vertex)));\n    }\n", "")],
 "M12_face_side_dropped_on_V_only": [("                    && l.leaves == Leaves::Face\n                    && stays_behind", "                    && (l.leaves == Leaves::Face || column == Axis::V)\n                    && stays_behind")],
}
name = sys.argv[1]
p = "/home/user/cad/crates/topo/src/injective.rs"
s = open(p).read()
for a, b in M[name]:
    assert s.count(a) == 1, (name, a, s.count(a))
    s = s.replace(a, b)
open(p, "w").write(s)
