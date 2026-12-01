#!/usr/bin/env python3
"""Reviewer r1's mutants for PR 7262, applied in a pristine worktree of the frozen head."""
import os, subprocess, sys, time
ROOT='/home/user/cad-clean'
os.chdir(ROOT)
R='crates/geom-brep/src/reach.rs'; W='crates/topo/src/wedge_reach.rs'; D='crates/topo/src/pcurves/decision.rs'; C='crates/topo/src/cover.rs'
GB="-p geom-brep -E test(/reach::tests/)"
TW="-p topo -E test(/wedge_reach::tests/)"
SW="-p sweep -E test(/a_plane_through_a_pole_cuts_a_cap|contact_edge_must_carry|a_finished_body_reads_no_cover|a_short_shallow|a_tiny_lune/)"
CORE="-p geom-brep -p topo"
TOPO="-p topo"
SWEEP="-p sweep"
M={
 "r1_bounds_swapped":([(R,"let lower = geom_core::k_stats::decide_reported(names.0, margin(reach.below), band)?;","let lower = geom_core::k_stats::decide_reported(names.0, margin(reach.above().unwrap_or(reach.below)), band)?;"),(R,"let upper = geom_core::k_stats::decide_reported(names.0, margin(above), band)?;","let upper = geom_core::k_stats::decide_reported(names.0, margin(reach.below), band)?;")],[GB]),
 "r1_zero_served_below_only":([(R,"""        return Err(geom_core::k_stats::gate_rejection(
            names.0,
            lower,
            band,
            SizedPass::NonZero,
        ));""","""        let _ = SizedPass::NonZero; return Ok((lower, None));""")],[GB]),
 "r1_sign_served_above_only":([(R,"Sign::Positive => Err(geom_core::k_stats::straddle(names.1, lower, upper, band)),","Sign::Positive => Ok((upper, Some(above))),"),(R,"Sign::Negative => Err(geom_core::k_stats::straddle(names.1, upper, lower, band)),","Sign::Negative => Ok((upper, Some(above))),")],[GB]),
 "r1_backstop_never_drops":([(R,"        INVERTED.fetch_add(1, Ordering::Relaxed);\n        return None;","        INVERTED.fetch_add(1, Ordering::Relaxed);")],[GB,TW,SW]),
 # The unit's whole rule undone at its source in topo: every edge's reach exact at its bound from below (the merge base's lever).
 "r1_exact_from_below":([(W,"""        if self.unbounded() {
            ReachBounds::below_only(self.below)
        } else {
            ReachBounds::lazy(self.below, self)
        }
    }

    /// Whether nothing""","""        let _ = self.unbounded();
        ReachBounds::exact(self.below)
    }

    /// Whether nothing""")],[CORE,SWEEP]),
 "r1_every_reach_unbounded":([(W,"    fn unbounded(&self) -> bool {\n        self.reader.unfinished\n    }","    fn unbounded(&self) -> bool {\n        let _ = self.reader.unfinished;\n        true\n    }")],[TW,SW]),
 "r1_fold_put_back":([(W,"geom_brep::checked_above(self.below, above, self.reader.band)","geom_brep::checked_above(self.below, above.max(self.below), self.reader.band)")],[TW,SW]),
 # The three unfinished doors read finished, the source check's needle left in a comment.
 "r1_doors_finished_needle_in_comment":([("crates/topo/src/euler.rs","let reach_read = crate::wedge_reach::wedge_reach_unfinished(","// was wedge_reach_unfinished(\n            let reach_read = crate::wedge_reach::wedge_reach("),("crates/topo/src/attach.rs","crate::wedge_reach::WedgeReach::unfinished(self, band)","crate::wedge_reach::WedgeReach::new(self, band) /* was WedgeReach::unfinished( */"),("crates/topo/src/boolean/combine.rs","let reach_read = crate::wedge_reach::wedge_reach_unfinished(","// was wedge_reach_unfinished(\n        let reach_read = crate::wedge_reach::wedge_reach(")],[CORE,SWEEP]),
 "r1_pole_cap_no_cover":([(C,"Surface::Sphere { .. } | Surface::Torus { .. } => surface.cover().ok(),","Surface::Sphere { .. } | Surface::Torus { .. } => None,")],[SW]),
 # The turn's Zero served from the bound from below alone.
 "r1_turn_on_mark_below_only":([(D,"""        Ok(_) => Err(stop),
        Err(cause) => Err(refused(cause)),""","""        Ok(_) => Err(stop),
        Err(cause) => { let _ = refused(cause); Err(stop) }""")],[TOPO,SW]),
 "r1_nearer_takes_the_farther_above":([(D,"(Some(a), Some(b)) => Some(a.min(b)),","(Some(a), Some(b)) => Some(a.max(b)),")],[TOPO,SW]),
 "r1_farther_takes_the_nearer":([(W,"let below = self.0.below.max(self.1.below);","let below = self.0.below.min(self.1.below);"),(W,"Some(self.0.above()?.max(self.1.above()?))","Some(self.0.above()?.min(self.1.above()?))")],[TOPO,SW]),
 # A minted plane/cylinder/cone face covered by its first boundary arc alone.
 "r1_minted_cover_first_arc_only":([(C,"            .reduce(|a, b| Some(a?.hull(b?)))\n            .flatten()\n    };\n    match surface {","            .reduce(|a, _b| a)\n            .flatten()\n    };\n    match surface {")],[TOPO,SW]),
 "r1_cone_cover_without_apex":([(C,"Surface::Cone { frame, .. } => Some(hull()?.hull(Cover::points(vec![frame.origin()])?)),","Surface::Cone { .. } => hull(),")],[TOPO,SW]),
}
only=sys.argv[1:]
env=dict(os.environ,CARGO_TARGET_DIR='/home/user/tgt-mut',CARGO_INCREMENTAL='0')
env.pop('CAD_TOLERANCE_EPS',None)
for name in only:
    edits,runs=M[name]
    files=sorted(set(f for f,_,_ in edits))
    for f,old,new in edits:
        s=open(f).read()
        assert s.count(old)==1,(name,f,old,s.count(old))
        open(f,'w').write(s.replace(old,new))
    try:
        for r in runs:
            t=time.time()
            p=subprocess.run(['cargo','nextest','run','--cargo-quiet','--no-fail-fast','--profile','ci',*r.split()],env=env,capture_output=True,text=True)
            out=p.stdout+p.stderr
            fails=sorted(set(l.strip().split(') ',1)[-1] for l in out.splitlines() if l.strip().startswith(('FAIL','TIMEOUT','SIGSEGV','SIGABRT'))))
            summ=[l.strip() for l in out.splitlines() if 'Summary' in l or l.startswith('error')]
            with open('/home/user/rv/mut/result.txt','a') as o:
                o.write(f"{name}\t{r}\t{int(time.time()-t)}s\t{summ[-1] if summ else 'NO SUMMARY rc=%d'%p.returncode}\n")
                for l in fails: o.write(f"    FAIL {l[:220]}\n")
            open(f'/home/user/rv/mut/{name}.log','a').write(out)
    finally:
        subprocess.run(['git','checkout','--',*files])
open('/home/user/rv/mut/result.txt','a').write("DONE "+" ".join(only)+"\n")
