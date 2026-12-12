#!/usr/bin/env python3
"""Apply one named mutant to the worktree given (exact single replacements)."""
import sys
root, name = sys.argv[1], sys.argv[2]
I = "crates/geom-brep/src/intersect.rs"; C = "crates/geom-brep/src/intersect/conic_arc.rs"; P = "crates/geom-brep/src/pair_section/plane_torus.rs"
M = {
 "cone_plain": [(I, "    let apex_gap = site.offset(apex);", "    let apex_gap = (apex - site.origin()).dot(n);")],
 "conic_sized_plain": [(I, "    let t = (T::zero() - apex_gap) / c;", "    let apex_gap = (apex - site.origin()).dot(n);\n    let t = (T::zero() - apex_gap) / c;")],
 "sphere_plain": [(I, "    let s = site.offset(c);", "    let s = (c - site.origin()).dot(n);")],
 "torus_d_plain": [(I, "            let d = T::zero() - site.offset(c);", "            let d = n.dot(site.origin() - c);")],
 "torus_h_plain": [(I, "    let h = (T::zero() - site.offset(c)) / a.dot(n);", "    let h = n.dot(site.origin() - c) / a.dot(n);")],
 "meridian_h_plain": [(P, "            h: T::zero() - site.offset(center),", "            h: n.dot(site.origin() - center),")],
 "cyl_tstar_plain": [(I, "    let t_star = (T::zero() - geom::plane_offset(q, n, o)) / c;", "    let t_star = (q - o).dot(n) / c;")],
 "pp_plain": [(I, "    let (d1, d2) = (T::zero() - fa.height(at), T::zero() - fb.height(at));", "    let (d1, d2) = (n1.dot(fa.origin() - at), n2.dot(fb.origin() - at));")],
 # my own
 "torus_d_sign": [(I, "            let d = T::zero() - site.offset(c);", "            let d = site.offset(c);")],
 "torus_h_sign": [(I, "    let h = (T::zero() - site.offset(c)) / a.dot(n);", "    let h = site.offset(c) / a.dot(n);")],
 "cyl_tstar_sign": [(I, "    let t_star = (T::zero() - geom::plane_offset(q, n, o)) / c;", "    let t_star = geom::plane_offset(q, n, o) / c;")],
 "pp_sign": [(I, "    let (d1, d2) = (T::zero() - fa.height(at), T::zero() - fb.height(at));", "    let (d1, d2) = (fa.height(at), fb.height(at));")],
 "sphere_sign": [(I, "    let s = site.offset(c);", "    let s = T::zero() - site.offset(c);")],
 "cone_sign": [(I, "    let apex_gap = site.offset(apex);", "    let apex_gap = T::zero() - site.offset(apex);")],
 "openconic_other_delta": [(I, "                        (n, apex_gap),", "                        (n, T::zero() - apex_gap),")],
 "openconic_abs_delta": [(I, "                        (n, apex_gap),", "                        (n, apex_gap.abs()),")],
 "meridian_new_disagrees": [(P, "        Self::of_site(torus, crate::PlaneSite::new(q, n.normalize()))", "        Self::of_site(torus, crate::PlaneSite::new(q, -n.normalize()))")],
 "meridian_new_no_normalize": [(P, "        Self::of_site(torus, crate::PlaneSite::new(q, n.normalize()))", "        Self::of_site(torus, crate::PlaneSite::new(q, n))")],
 "meridian_h_sign": [(P, "            h: T::zero() - site.offset(center),", "            h: site.offset(center),")],
 # the restored c charge: both nappes take the far start where |c| does not clear its rounding
 "c_charge_restored": [(I, "    let (plus, minus) = (unlike(near, far), unlike(far, near));",
     "    let c_room = c.abs() - T::from_f64(4.0 * f64::EPSILON);\n    let (plus, minus) = (c_room.select_le_zero(far, unlike(near, far)), c_room.select_le_zero(far, unlike(far, near)));")],
 # the nappe choice inverted outright
 "nappe_inverted": [(I, "    let (plus, minus) = (unlike(near, far), unlike(far, near));", "    let (plus, minus) = (unlike(far, near), unlike(near, far));")],
 # c's sign ignored (read as positive)
 "c_sign_ignored": [(I, "            c.select_le_zero(when_like, when_unlike),\n            c.select_le_zero(when_unlike, when_like),", "            when_unlike,\n            when_like,")],
 # the gap's charge restored on the reach (base's e_delta), decisions otherwise posed
 "gap_charge_restored": [(I, "        let size = apex_gap.abs();\n        const PN_APEX_PAIR_REACH", "        let size = apex_gap.abs() + T::from_f64(2.5 * f64::EPSILON) * ((apex.x - site.origin().x).abs() * n.x.abs() + (apex.y - site.origin().y).abs() * n.y.abs() + (apex.z - site.origin().z).abs() * n.z.abs());\n        const PN_APEX_PAIR_REACH")],
 # zero-size arms restored to the apex point
 "zero_size_circle_apex": [(I, "        true => Ok(PlaneConeSection::AxisNormalCircle(Curve3::Circle(\n            geom::Circle::new(\n                carrier_frame.with_origin(apex + a * t),\n                section_size(rim_r, \"axis-normal circle's radius\")?,\n            ),\n        ))),",
     "        true => match Size::new(rim_r) {\n            Ok(radius) => Ok(PlaneConeSection::AxisNormalCircle(Curve3::Circle(geom::Circle::new(carrier_frame.with_origin(apex + a * t), radius)))),\n            Err(SizeRefusal::Zero { .. }) => Ok(PlaneConeSection::ApexPoint(apex)),\n            Err(refusal) => Err(SectionError::Size { what: \"axis-normal circle's radius\", refusal }),\n        },")],
}
for path, old, new in M[name]:
    p = root + "/" + path; s = open(p).read()
    assert s.count(old) == 1, (name, s.count(old), old)
    open(p, "w").write(s.replace(old, new))
print("applied", name)
