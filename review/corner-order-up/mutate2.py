import sys, pathlib
R = pathlib.Path('/home/user/cad')
INJ = 'crates/topo/src/injective.rs'
OT = 'crates/topo/src/order_two.rs'
M = {
 'flip_side': [(INJ, "    if enclosure_sign_as(bend, SELF_INTERSECTION_CORNER_BEND) != Some(Sign::Positive) {\n        return false;\n    }\n    crate::order_two::depth_within(\n        SELF_INTERSECTION_CORNER_DEPTH,\n        rate,\n        bend.lo(),",
                      "    if enclosure_sign_as(bend, SELF_INTERSECTION_CORNER_BEND) != Some(Sign::Negative) {\n        return false;\n    }\n    crate::order_two::depth_within(\n        SELF_INTERSECTION_CORNER_DEPTH,\n        rate,\n        -bend.hi(), // MUT")],
 'no_depth': [(OT, "matches!(decide(site, Margin::of(depth), band), Ok(Sign::Zero)).then_some(depth)",
                   "{ let _ = (site, band); Some(depth) }")],
 'no_onward_both': [(INJ, "    let straight = straight_angle(h.rate(a, t_v) * away, onward);\n", "    let straight = true; // MUT\n"),
                    (INJ, "            (AtOrder::Two, Some(g)) if straight && on == Some(onward) => {", "            (AtOrder::Two, Some(g)) if straight && on.is_some() => {")],
 'far_not_negated_plane': [(INJ, "            Some(2.0 * vx - 1.0),", "            Some(1.0 - 2.0 * vx), // MUT")],
 'far_not_negated_chart': [(INJ, "            line_away.map(|w| -w),", "            line_away.map(|w| w), // MUT")],
 'no_gap_term': [(INJ, "            at: jet.at_vertex.1 / jet.at_vertex.0 + second * gap,", "            at: jet.at_vertex.1 / jet.at_vertex.0 + second * gap * at(0.0),")],
 'guard_rate': [(INJ, "    if enclosure_sign_as(rate, SELF_INTERSECTION_CORNER_DEPARTS).is_some() {\n        return false;\n    }\n    let bend = bend();",
                      "    let bend = bend(); // MUT")],
 'speed_nonneg': [(OT, "        && metres_per_unit > 0.0)", "        && metres_per_unit >= 0.0)")],
 'sum_gap': [(INJ, "                || h.second_rate(held, t) * at(sigma),\n                speed[held.index()],\n                band,",
                   "                || h.second_rate(held, t) * at(sigma),\n                { let s = shifted(start, k); let g = ((s[0] - vertex[0]) * at(speed[0])).abs().hi() + ((s[1] - vertex[1]) * at(speed[1])).abs().hi(); speed[held.index()] * band.zero() / (band.zero() - g) },\n                band,")],
 'no_speed_curve': [(INJ, "    let metres_per_unit = speed[0].max(speed[1]);\n    // The advance along", "    let metres_per_unit = 1.0; // MUT\n    // The advance along")],
 'guard_s_v': [(INJ, "        if column_advance(jet.at_vertex.0) != Some(sign) {", "        if false && column_advance(jet.at_vertex.0) != Some(sign) {")],
}
name, mode = sys.argv[1], sys.argv[2]
for f, a, b in M[name]:
    p = R / f; s = p.read_text()
    if mode == 'apply':
        assert s.count(a) == 1, (name, a[:60], s.count(a)); s = s.replace(a, b)
    else:
        assert s.count(b) == 1, (name, b[:60]); s = s.replace(b, a)
    p.write_text(s)
print(name, mode, 'ok')
