import sys, pathlib
R = pathlib.Path('/home/user/cad')
INJ = 'crates/topo/src/injective.rs'
OT = 'crates/topo/src/order_two.rs'
M = {
 # author's
 'depth_dropped': [(OT, "matches!(decide(site, Margin::of(depth), band), Ok(Sign::Zero)).then_some(depth)",
                        "{ let _ = (site, band); Some(depth) }")],
 'bend_at_vertex': [(INJ, "let bend = || h.second_rate(held, t) * at(sigma);",
                          "let bend = || h.second_rate(held, at(t_v)) * at(sigma);")],
 'face_side_flipped': [(INJ, "    let (side, least) = if bend.lo() > 0.0 {\n        (Sign::Positive, bend.lo())\n    } else if bend.hi() < 0.0 {\n        (Sign::Negative, -bend.hi())",
                             "    let (side, least) = if bend.lo() > 0.0 {\n        (Sign::Negative, bend.lo())\n    } else if bend.hi() < 0.0 {\n        (Sign::Positive, -bend.hi())")],
 'horn_guard_dropped': [(INJ, "        along.is_certified() && along.hi() < 0.0\n", "        let _ = along; true\n")],
 'off_line': [(INJ, "        straight && side_at_order_two(rate, bend, speed[held.index()], band) == Some(Sign::Positive)",
                    "        false && straight && side_at_order_two(rate, bend, speed[held.index()], band) == Some(Sign::Positive)")],
 'off_leaving': [(INJ, "        _ if th.corner.on != OnShared::Both\n            && column_advance(da)",
                       "        _ if false && th.corner.on != OnShared::Both\n            && column_advance(da)")],
 'off_curve': [(INJ, "        let Some(((slope, second, sign), (slope_v, _, _))) = graph else {\n            return false;",
                     "        let Some(((slope, second, sign), (slope_v, _, _))) = graph.filter(|_| false) else {\n            return false;")],
 # own
 'bend_far_end': [(INJ, "let bend = || h.second_rate(held, t) * at(sigma);",
                        "let bend = || h.second_rate(held, at(end.pick((t.hi(), t.lo())))) * at(sigma);")],
 'no_speed': [(INJ, "straight && side_at_order_two(rate, bend, speed[held.index()], band)",
                    "straight && side_at_order_two(rate, bend, 1.0, band)"),
              (INJ, "    let metres_per_unit = speed[0].max(speed[1]);\n    let order_two",
                    "    let metres_per_unit = 1.0;\n    let order_two"),
              (INJ, "                speed[0].max(speed[1]),\n                band,\n            ) =>",
                    "                1.0,\n                band,\n            ) =>")],
 'far_not_negated': [(INJ, "            line_away.map(|w| -w),", "            line_away.map(|w| w), // MUT")],
 'second_is_rate': [(INJ, "                .second_rate_box(at(row_t.lo()), at(row_t.hi()))",
                          "                .rate_box(at(row_t.lo()), at(row_t.hi()))")],
 'onward_dropped_curve': [(INJ, "        column_advance(ha * away) == Some(onward)\n            && side_at_order_two",
                                "        column_advance(ha * away).is_some()\n            && side_at_order_two")],
 'onward_dropped_leaving': [(INJ, "            && column_advance(da) == Some(toward(rising != (th.end == End::Start)))\n",
                                  "            && column_advance(da).is_some()\n")],
 'both_guard_dropped': [(INJ, "_ if th.corner.on != OnShared::Both\n            && column_advance(da)", "_ if true\n            && column_advance(da)"),
                        (INJ, ".filter(|((_, _, s), (_, _, s_v))| s == s_v && th.corner.on != OnShared::Both);", ".filter(|((_, _, s), (_, _, s_v))| s == s_v);")],
 'rate_not_zero_check': [(INJ, "    if !(rate.lo() <= 0.0 && 0.0 <= rate.hi()) {\n        return None;\n    }\n    let bend = bend();", "    let bend = bend();")],
 'sign_check_dropped_curve': [(INJ, ".filter(|((_, _, s), (_, _, s_v))| s == s_v && th.corner.on != OnShared::Both);", ".filter(|_| th.corner.on != OnShared::Both);")],
 'harmonic_sign_flipped': [('crates/geom-brep/src/pcurve_cache/rate.rs', "                    zero - pa,\n                    zero - pb,\n", "                    pa,\n                    pb, // MUT\n")],
}
name, mode = sys.argv[1], sys.argv[2]
for f, a, b in M[name]:
    p = R / f
    s = p.read_text()
    if mode == 'apply':
        assert s.count(a) == 1, (name, f, a[:60], s.count(a))
        s = s.replace(a, b)
    else:
        assert s.count(b) == 1, (name, f, b[:60])
        s = s.replace(b, a)
    p.write_text(s)
print(name, mode, 'ok')
