import subprocess, sys, shutil, os
ROOT='/home/user/cad'
F={'claim':'crates/geom-brep/src/claim.rs','extent':'crates/geom-brep/src/extent.rs','readings':'crates/geom/src/cover/readings.rs'}
M={
 'R1_far_from_below':('claim',"let (_, far) = cover.distance_range(&Site::Point(site));\n        let half","let (far, _) = cover.distance_range(&Site::Point(site));\n        let half"),
 'R2_floor_as_ceiling':('claim',"lo.max(T::zero()) + (T::zero() - hi).max(T::zero())\n}","lo.abs().max(hi.abs())\n}"),
 'R3_containment_always':('claim',"        range && tilt\n","        let _ = range && tilt;\n        true\n"),
 'R4_at_any_point':('claim',"listed(&self.reach, point).then_some(SomeNonzero {","(listed(&self.reach, point) || true).then_some(SomeNonzero {"),
 'R5_some_unlisted':('claim',"if !listed(reach, point) {\n        return Err(SomeRefused::NotKnown);","if false && !listed(reach, point) {\n        return Err(SomeRefused::NotKnown);"),
 'O1_tilt_containment_unchecked':('claim',"            not_below(far - reach)\n","            let _ = not_below(far - reach);\n            true\n"),
 'O2_cone_bounds_swapped':('readings',"(rho_lo * cos - h_most * sin, rho_hi * cos - h_least * sin)","(rho_lo * cos - h_least * sin, rho_hi * cos - h_most * sin)"),
 'O3_far_row_at_near_end':('claim',"let (datum, swing) = (mid_param(lo, hi), mid_param(lo, hi) - lo);","let (datum, swing) = (if lo.abs() < hi.abs() { lo } else { hi }, T::zero());"),
 'O3a_far_row_is_the_high_end_only':('claim',"let (datum, swing) = (mid_param(lo, hi), mid_param(lo, hi) - lo);","let (datum, swing) = (hi, T::zero());"),
 'O3b_far_row_at_half_the_swing':('claim',"let (datum, swing) = (mid_param(lo, hi), mid_param(lo, hi) - lo);","let (datum, swing) = (mid_param(lo, hi), (mid_param(lo, hi) - lo) * T::from_f64(0.5));"),
 'O14_some_floor_doubled':('claim',"        floor: value.abs(),\n    })\n}","        floor: value.abs() * T::from_f64(2.0),\n    })\n}"),
 'O15_span_middle_past_the_span':('extent',"[t0, geom_core::mid_param(t0, t1), t1]","[t0, t1 + (t1 - t0), t1]"),
 'O4_both_drops_tilt_site':('claim',"(interval, Bound::Both, proved(Some(r), Some(at)))","(interval, Bound::Both, proved(Some(r), None))"),
 'O5_spline_floor_from_above':('readings',"Some(self.cover().ok()?.distance_range(&super::Site::Point(p)).0)","Some(self.cover().ok()?.distance_range(&super::Site::Point(p)).1)"),
 'O6_nearest_not_farthest':('claim',".is_ok_and(|sign| sign == Sign::Positive)\n        };",".is_ok_and(|sign| sign == Sign::Negative)\n        };"),
 'O7_no_hull_with_known':('extent',"Some(at) => cover.hull(at),","Some(_) => cover,"),
 'O8_closed_face_point_off_carrier':('extent',"_ => vec![KnownPoint(carrier.eval(T::zero(), T::zero()))],","_ => vec![KnownPoint(Point3::origin())],"),
 'O9_tilt_site_along_ignored':('claim',"DatumAt::Along(axis) => reach.foot_on(axis),","DatumAt::Along(axis) => axis.origin,"),
 'O10_cone_h_least_no_straddle':('readings',"let h_least = h_lo.max(T::zero()) + (T::zero() - h_hi).max(T::zero());","let h_least = h_lo.abs().min(h_hi.abs());"),
 'O11_range_bound_recorded_as_tilt_interval':('claim',"(interval, Bound::Range, proved(Some(r), None))\n            } else if","(interval, Bound::Range, proved(Some(t), None))\n            } else if"),
 'O12_torus_minor_not_subtracted_hi':('readings',"                ring.minor_radius(),\n            ),","                ring.minor_radius() * T::from_f64(1.0001),\n            ),"),
}
names=sys.argv[1:] or list(M)
for n in names:
    k,a,b=M[n]; path=os.path.join(ROOT,F[k]); src=open(path).read()
    assert src.count(a)==1,(n,src.count(a))
    open(path,'w').write(src.replace(a,b))
    try:
        r=subprocess.run("CARGO_TARGET_DIR=/home/user/review-target cargo nextest run -p geom-brep claim::rows --no-fail-fast 2>&1",shell=True,cwd=ROOT,capture_output=True,text=True,timeout=570)
        out=r.stdout
        comp='Compiling geom-brep' in out
        fails=sorted(set(l.split('claim::rows::')[1].strip() for l in out.splitlines() if ' FAIL ' in l and 'claim::rows::' in l))
        summ=[l.strip() for l in out.splitlines() if 'Summary' in l or 'error[' in l or 'error:' in l][:3]
        print(n, '| compiled:',comp,'|', 'RED' if fails else ('SURVIVED' if 'passed' in ' '.join(summ) and r.returncode==0 else 'BROKEN'), fails, summ, flush=True)
    finally:
        open(path,'w').write(src)
