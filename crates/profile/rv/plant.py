import re,sys
R=sys.argv[1]
def sub(f,a,b,n=1):
    p=f"{R}/{f}"; s=open(p).read(); assert s.count(a)>=1,(f,a,s.count(a)); 
    if n==1: assert s.count(a)==1,(f,a,s.count(a))
    open(p,"w").write(s.replace(a,b))
P="crates/profile/src/path.rs"; G="crates/profile/src/path/program.rs"; SH="crates/profile/src/path/shape.rs"
fn='\n#[doc(hidden)]\n#[allow(missing_docs, unreachable_pub, dead_code)]\npub fn rvf(n: &str) -> bool { std::env::var("RV").is_ok_and(|v| v == n) }\n'
for c in ["profile","editor-core","pncad","pncad-py","viewer"]:
    p=f"{R}/crates/{c}/src/lib.rs"; s=open(p).read(); open(p,"w").write(s+fn)
# kernel
sub(P,"""        run.lands_on_ray(at, target, tol)?;
        let tip = emit_straight_leg_at(&mut self.core, target, dir, run, LineFrom::Chord)?;""",
"""        let l = if crate::rvf("k_noray") { T::one() } else { run.lands_on_ray(at, target, tol)? };
        let target = if crate::rvf("k_proj") { at + dir.get() * l } else { target };
        let run = if crate::rvf("k_rebind") { Run::bound(at, dir) } else { run };
        let tip = emit_straight_leg_at(&mut self.core, target, dir, run, LineFrom::Chord)?;""")
sub(P,"""        (self.tip.ang).map_or(Run::bound(at, dir), |bound| bound.run_at(at))""",
"""        if crate::rvf("k_norun") { return Run::bound(at, dir); }
        (self.tip.ang).map_or(Run::bound(at, dir), |bound| bound.run_at(at))""")
sub(P,"""        run.lands_on_ray(at, start_pos, tol)?;""","""        if !crate::rvf("k_startnoray") { run.lands_on_ray(at, start_pos, tol)?; }""")
sub(P,"""            seam,
            &Incoming::fresh(dir, held.get().length()),""","""            if crate::rvf("k_seamundecl") { SeamArrival::Undeclared } else if crate::rvf("k_seamdecl") { SeamArrival::Supplied } else { seam },
            &Incoming::fresh(dir, if crate::rvf("k_seamarm") { held.get().length() * T::from_f64(1e6) } else { held.get().length() }),""")
sub(P,"""        order::seam_reads_a_first_leg(self.core.drawn())?;""","""        if !crate::rvf("k_nofirst") { order::seam_reads_a_first_leg(self.core.drawn())?; }""")
sub(P,"""            let across = self.across(target);
            let along = self.along(at, target);
            let band = linear_band(tol)?;""","""            let across = self.across(target);
            let along = if crate::rvf("k_alonganchor") { self.along(self.anchor, target) } else { self.along(at, target) };
            let band = linear_band(tol)?;
            if crate::rvf("k_order") && matches!(decide(Gate::PathLegLength, Margin::of(along), band), Ok(Sign::Negative | Sign::Zero)) {
                return Err(PathError::NonpositiveLeg { length: length(along) });
            }""")
sub(P,"""                    return Err(PathError::ContinuationTargetOffRay {
                        across: length(across),
                        along: length(along),""","""                    return Err(PathError::ContinuationTargetOffRay {
                        across: length(if crate::rvf("k_acrosssign") { -across } else { across }),
                        along: length(along),""")
sub(P,"""            in_state::<T, HasPos<F>, HasAng>(core, tip).line_along_to_point(target, tol)""","""            let mut core = core;
            if crate::rvf("k_alldecl") { core.construct_last(); }
            in_state::<T, HasPos<F>, HasAng>(core, tip).line_along_to_point(target, tol)""")
# table dispatcher
sub(G,"""            Start.arrives_tangent(),
            tol,
        )?)),""","""            Start.arrives_tangent(),
            tol,
        )?)),""") if False else None
s=open(f"{R}/{G}").read(); a="fn do_line_to"; i=s.index(a); j=s.index("        // Every closer takes it",i)
s=s[:j]+"        Target::StartArriving if crate::rvf(\"g_arriving\") => Ok(Applied::Closed(LineTarget::line_from(p, Start, tol)?)),\n"+s[j:]; open(f"{R}/{G}","w").write(s)
# shape
sub(SH,"""                (S::DirectedPoint, StepForm::LineTo(_)) => false,
                _ => walk.along(state),""","""                (S::DirectedPoint, StepForm::LineTo(_)) => crate::rvf("s_point"),
                (S::DirectedIncoming, _) if crate::rvf("s_allalong") => true,
                (S::DirectedIncoming, StepForm::LineTo(_)) if crate::rvf("s_nonealong") => false,
                _ => walk.along(state),""")
# editor-core
sub("crates/editor-core/src/trace.rs","""            profile::PenAt::Heading { directed } if directed == wants_director => Ok(()),""","""            profile::PenAt::Heading { directed } if directed == wants_director && !crate::rvf("e_heading") => Ok(()),""")
sub("crates/editor-core/src/coincide.rs","""    let ProgramStep::AlongTrace { .. } = along else {
        return None;
    };""","""    let ProgramStep::AlongTrace { .. } = along else {
        return None;
    };
    if crate::rvf("e_nopoint") {
        let own = written.kernel_loops(loop_).find_map(|(_, drawn)| { let k = drawn.kernel_steps(at).next()?; Some(&steps[drawn.step(k)? as usize]) });
        if matches!(own, Some(ProgramStep::LineTo(ProgramTarget::Point(_) | ProgramTarget::Start | ProgramTarget::StartArriving))) { return None; }
    }""")
sub("crates/editor-core/src/program.rs","""        ProgramStep::LineTo(t) => Step::LineTo(res_target(t, res)?),""","""        ProgramStep::LineTo(t) if crate::rvf("e_cont") => Step::ContinueTo(res_target(t, res)?),
        ProgramStep::LineTo(t) => Step::LineTo(res_target(t, res)?),""")
# pncad / py
sub("crates/pncad/src/trace.rs","""        self.then(ProgramStep::Tangent)""","""        self.then(if crate::rvf("p_cusp") { ProgramStep::Cusp } else { ProgramStep::Tangent })""")
sub("crates/pncad-py/src/py/path.rs","""            PyTarget::StartArriving(_) => {
                out_closed($py, path.line_to(pf::Start.arrives_tangent(), tol))""","""            PyTarget::StartArriving(_) if crate::rvf("y_arriving") => out_closed($py, path.line_to(pf::Start, tol)),
            PyTarget::StartArriving(_) => {
                out_closed($py, path.line_to(pf::Start.arrives_tangent(), tol))""")
sub("crates/pncad-py/src/py/path.rs","""            PyTarget::Point(p) => out_point($py, path.line_to(pt(p), tol)),
            PyTarget::Start(_) => out_closed($py, path.line_to(pf::Start, tol)),""","""            PyTarget::Point(p) => out_point($py, path.line_to(pt(p), tol)),
            PyTarget::Start(_) if crate::rvf("y_start") => out_closed($py, path.line_to(pf::Start.arrives_tangent(), tol)),
            PyTarget::Start(_) => out_closed($py, path.line_to(pf::Start, tol)),""")
# viewer
sub("crates/viewer/src/sketch.rs","""            Step::LineTo(_) => self.bound,""","""            Step::LineTo(_) if crate::rvf("v_ahead") => false,
            Step::LineTo(_) if crate::rvf("v_always") => true,
            Step::LineTo(_) => self.bound,""")
sub("crates/viewer/src/test_support.rs","""                && (matches!(state, TipState::DirectedPlain | TipState::DirectedIncoming)""","""                && (!crate::rvf("v_census") && matches!(state, TipState::DirectedPlain | TipState::DirectedIncoming)""")
sub("crates/viewer/src/sketch.rs","""                Some(TipState::DirectedPlain | TipState::DirectedIncoming)
            ),
            next:""","""                Some(TipState::DirectedPlain | TipState::DirectedIncoming)
            ) && !(crate::rvf("v_plain") && matches!(tip_state_at(before, before.len(), tol), Some(TipState::DirectedPlain))),
            next:""")
