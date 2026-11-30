import subprocess, sys, os, time
F='/home/user/cad/crates/topo/src/boolean/carrier_touch.rs'
orig=open(F).read()
M=[
 ('S1_no_turn_check', '''    if !matches!(
        prove(
            "bool_touch_exit_turn",
            Margin::sign_of(T::from_f64(0.25) - reach * curl)
        ),
        Ok(Sign::Positive)
    ) {
        return Ok(None);
    }
''', ''),
 ('S2_escalate_term', 'self.curl * ((r + escalate).powi(2) + escalate * r)', 'self.curl * r.powi(2)'),
 ('S3_no_pb_in_holds', 'let r = self.span_of(m, ell) + escalate + (self.at - self.base).norm();', 'let r = self.span_of(m, ell) + escalate;'),
 ('N1_by_exit_no_holds', '.any(|e| e.holds(m, ell, self.escalate) && e.would_clear(m, self.escalate))', '.any(|e| e.would_clear(m, self.escalate))'),
 ('N2_end_band_to_escalate', '''                        band
                    ),
                    Ok(Sign::Zero)
                )
            });''', '''                        band
                    ),
                    Ok(Sign::Zero) | Err(_)
                )
            });'''),
 ('N3_no_escalate_in_holds', 'let r = self.span_of(m, ell) + escalate + (self.at - self.base).norm();', 'let r = self.span_of(m, ell) + (self.at - self.base).norm();'),
 ('N4_bent_base_only', '        bent = bent.max(k);\n', '        let _ = k;\n'),
 ('N5_on_edge_not_positive', '''            decide("bool_touch_exit_on_edge", Margin::norm3(p - foot), band),
            Ok(Sign::Zero)''', '''            decide("bool_touch_exit_on_edge", Margin::norm3(p - foot), band),
            Ok(Sign::Zero) | Err(_)'''),
 ('N6_no_carrier_curvature', '''            MedialDistance::Bounded(rho) => T::one() / rho,
            MedialDistance::Unbounded => T::zero(),
        };
    if''', '''            MedialDistance::Bounded(rho) => T::zero() * rho,
            MedialDistance::Unbounded => T::zero(),
        };
    if'''),
 ('N7_isolated_ignored', '''                    if !gap_clears((point - p).norm(), exit_reach, band) {
                        return Ok(None);
                    }''', '''                    let _ = point;'''),
 ('N8_start_exit_only', '''            .flatten()
            .any(|e| e.clears(m, ell, self.escalate))''', '''            .take(1)
            .flatten()
            .any(|e| e.clears(m, ell, self.escalate))'''),
 ('N9_quarter_allowance', 'self.curl * ((r + escalate).powi(2) + escalate * r)', 'self.curl * T::from_f64(0.25) * ((r + escalate).powi(2) + escalate * r)'),
 ('N10_slack_no_feet', 'slack = slack.max((b - base).norm() + d.cross(along).norm() * reach);', 'slack = slack.max(d.cross(along).norm() * reach + (b - base).norm() * T::zero());'),
 ('N11_slack_no_angle', 'slack = slack.max((b - base).norm() + d.cross(along).norm() * reach);', 'slack = slack.max((b - base).norm() + d.cross(along).norm() * reach * T::zero());'),
 ('N12_probe_tenth', 'distance(surface, base + dir * (reach * T::from_f64(0.5)))?', 'distance(surface, base + dir * (reach * T::from_f64(0.05)))?'),
 ('N13_near_radius_half', 'if !edge_clear_of_ball(y, edge.key(), p, exit_reach, band)? {', 'if !edge_clear_of_ball(y, edge.key(), p, exit_reach * T::from_f64(0.5), band)? {'),
 ('N14_no_end_band', '            if at_end {\n', '            if at_end && false {\n'),
]
env=dict(os.environ, CARGO_TARGET_DIR=os.path.expanduser('~/.local/share/cad-work/rev7876c/target'))
only=sys.argv[1:]
for name,old,new in M:
    if only and name not in only: continue
    assert orig.count(old)==1,(name,orig.count(old))
    open(F,'w').write(orig.replace(old,new))
    res=[]
    for eps in ['','1e-6','1e-12']:
        e=dict(env)
        if eps: e['CAD_TOLERANCE_EPS']=eps
        r=subprocess.run(['cargo','nextest','run','-p','topo','--no-fail-fast','carrier_touch_rows'],cwd='/home/user/cad',env=e,capture_output=True,text=True)
        fails=sorted(set(l.split('carrier_touch_rows::')[1].strip() for l in r.stderr.splitlines() if l.strip().startswith('FAIL')))
        if 'error' in r.stderr and 'could not compile' in r.stderr: fails=['COMPILE-ERROR']
        res.append((eps or 'default',fails))
    print(name,res,flush=True)
    open(F,'w').write(orig)
open(F,'w').write(orig)
print('DONE',flush=True)
