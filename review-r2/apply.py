#!/usr/bin/env python3
"""apply.py <name>: apply one mutant to /home/user/r2m-wt (exact-string replace, must match once)."""
import sys
W='/home/user/r2m-wt/'
M={
 # change 1/2: the arc's inner weights wrong
 'gb_weight': ('crates/geom-brep/src/intersect/conic_arc.rs', "weights.push((g0 + g1) / two);", "weights.push(g0);"),
 # the arc slightly wrong: inner weights off by 1e-6
 'gb_weight_small': ('crates/geom-brep/src/intersect/conic_arc.rs', "weights.push((g0 + g1) / two);", "weights.push((g0 + g1) / two * T::from_f64(1.000001));"),
 # change 1: the arc cut short of the region by a tenth at each end
 'gb_short': ('crates/geom-brep/src/intersect/conic_arc.rs', "        Some(self.arc(self.at_height(lo), self.at_height(hi), band))", "        let (lo, hi) = (lo + (hi - lo) * T::from_f64(0.1), hi - (hi - lo) * T::from_f64(0.1));\n        Some(self.arc(self.at_height(lo), self.at_height(hi), band))"),
 # change 3: a branch dropped unless decided inside (drops in band)
 'gb_drop_in_band': ('crates/geom-brep/src/intersect/conic_arc.rs', "                (x - (pad + pad)).sign_within(band),\n                Ok(Decided {\n                    sign: Sign::Negative,\n                    ..\n                })\n            )", "                (x - (pad + pad)).sign_within(band),\n                Ok(Decided {\n                    sign: Sign::Positive,\n                    ..\n                })\n            )"),
 # change 3: never dropped
 'gb_never_drop': ('crates/geom-brep/src/intersect/conic_arc.rs', "        if clear(depth) {\n            return None;\n        }", "        if false && clear(depth) {\n            return None;\n        }"),
 # change 3: the pad taken off: dropped where the unpadded region is clear by any amount decided
 # change 3: never dropped, at either test
 'gb_never_drop2': ('crates/geom-brep/src/intersect/conic_arc.rs', "        let clear = |x: T| {\n            matches!(", "        let clear = |x: T| {\n            false && matches!("),
 # change 3: dropped in the band too (anything not decided positive)
 'gb_drop_band': ('crates/geom-brep/src/intersect/conic_arc.rs', "        let clear = |x: T| {\n            matches!(\n                // NO-DECISION: which branches to list, a listed one clear of the region sound.\n                (x - (pad + pad)).sign_within(band),\n                Ok(Decided {\n                    sign: Sign::Negative,\n                    ..\n                })\n            )", "        let clear = |x: T| {\n            !matches!(\n                // NO-DECISION: which branches to list, a listed one clear of the region sound.\n                (x - (pad + pad)).sign_within(band),\n                Ok(Decided {\n                    sign: Sign::Positive,\n                    ..\n                })\n            )"),
 'gb_no_pad': ('crates/geom-brep/src/intersect/conic_arc.rs', "let reach = region.radius() + (pad + pad + pad);", "let reach = region.radius() - (pad + pad + pad) * T::from_f64(1e5);"),
 # change 4 reverted: a stretch reads the whole carrier
 'g_whole': ('crates/geom/src/curves/nurbs.rs', "            .reduce(|(i, s), (j, t)| (i.min(j), s.max(t)))\n            .unwrap_or(self.whole)", "            .reduce(|(i, s), (j, t)| (i.min(j), s.max(t)))\n            .map(|_| self.whole)\n            .unwrap_or(self.whole)"),
 # change 4 unsound: only the first span the stretch meets
 'g_first_span': ('crates/geom/src/curves/nurbs.rs', "            .reduce(|(i, s), (j, t)| (i.min(j), s.max(t)))\n            .unwrap_or(self.whole)", "            .next()\n            .unwrap_or(self.whole)"),
 # change 4 unsound: the curvature floor read as the sup
 'g_floor_sup': ('crates/geom/src/carrier_speed.rs', "            let floor = speed_between(carrier, run.0, run.1).0;\n            n.accel_upper_bound_over(run) / floor.get().max(T::zero()).powi(2)", "            let floor = speed_between(carrier, run.0, run.1).1;\n            n.accel_upper_bound_over(run) / floor.get().max(T::zero()).powi(2)"),
 # change 4 unsound: the walk's reach read over half the piece
 'g_walk_half': ('crates/geom/src/curves/on_carrier.rs', "SupSpeed::new(hi.get().min(spans.over((a, b)).1))", "SupSpeed::new(hi.get().min(spans.over((a, mid)).1))"),
 # change 5: the first vertex alone
 't_first_vertex': ('crates/topo/src/chord_join.rs', "            // On the boundary, or a curved region with no verdict.\n            Ok(_) => {}\n            Err(ContainError::StaleFace(face)) => crate::contain::driver_face_stale(face),", "            // On the boundary, or a curved region with no verdict.\n            Ok(_) => return Ok(None),\n            Err(ContainError::StaleFace(face)) => crate::contain::driver_face_stale(face),"),
 # change 5: in and out swapped
 't_flip': ('crates/topo/src/chord_join.rs', "            Ok((CurvedPlacement::Trim(Some(FaceContainment::In)), _, _)) => return Ok(Some(true)),", "            Ok((CurvedPlacement::Trim(Some(FaceContainment::In)), _, _)) => return Ok(Some(false)),"),
 # change 5, second half: the paths' escalation stands
 't_no_fallback': ('crates/topo/src/chord_join.rs', "                        Err(banded @ JoinError::Escalated { .. }) => {\n                            match ring_in_run(body, ring, newf, self.band) {", "                        Err(banded @ JoinError::Escalated { .. }) if false => {\n                            match ring_in_run(body, ring, newf, self.band) {"),
 # claim 3: a stripped fitted component reads as a closed form
 't_any_spline': ('crates/topo/src/ring_path.rs', "        (component.certificate.is_some() || closed_form)", "        (component.certificate.is_some() || closed_form || true)"),
 # claim 3 reverted: only a certificate makes an arc
 't_cert_only': ('crates/topo/src/ring_path.rs', "        (component.certificate.is_some() || closed_form)", "        (component.certificate.is_some())"),
}
name=sys.argv[1]
f,a,b=M[name]
s=open(W+f).read()
assert s.count(a)==1, (name, s.count(a))
open(W+f,'w').write(s.replace(a,b))
print('applied',name,'to',f)
