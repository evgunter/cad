import os
import subprocess
import sys
import time

os.chdir('/home/user/cad')
D='crates/topo/src/pcurves/decision.rs'
R='crates/geom-brep/src/reach.rs'
W='crates/topo/src/wedge_reach.rs'
GB="-p geom-brep -E test(/reach::tests/)"
TW="-p topo -E test(/wedge_reach::tests/)"
SW="-p sweep -E test(/a_plane_through_a_pole_cuts_a_cap|contact_edge_must_carry|a_finished_body_reads_no_cover/)"
TOPO="-p topo --lib"
M=[
 ("bounds_swapped",[(R,"let lower = geom_core::k_stats::decide_reported(names.0, margin(reach.below), band)?;","let lower = geom_core::k_stats::decide_reported(names.0, margin(reach.above().unwrap_or(reach.below)), band)?;"),(R,"let upper = geom_core::k_stats::decide_reported(names.0, margin(above), band)?;","let upper = geom_core::k_stats::decide_reported(names.0, margin(reach.below), band)?;")],[GB]),
 ("fold_put_back",[(W,"geom_brep::checked_above(self.below, above, self.reader.band)","geom_brep::checked_above(self.below, above.max(self.below), self.reader.band)")],[TW,SW]),
 ("door_rebased_run",[("crates/topo/src/euler.rs","let reach_read = crate::wedge_reach::wedge_reach_unfinished(","let reach_read = crate::wedge_reach::wedge_reach(")],[TW,SW,TOPO]),
 ("door_attach",[("crates/topo/src/attach.rs","crate::wedge_reach::WedgeReach::unfinished(self, band)","crate::wedge_reach::WedgeReach::new(self, band)")],[TW,SW,TOPO]),
 ("door_graft",[("crates/topo/src/boolean/combine.rs","let reach_read = crate::wedge_reach::wedge_reach_unfinished(","let reach_read = crate::wedge_reach::wedge_reach(")],[TW,SW,TOPO]),
 ("door_pending_slot",[(W,"self.reader.unfinished || self.faces.into_iter().any(pending)","{ let _ = pending; self.reader.unfinished }")],[TW,SW,TOPO]),
 ("backstop_count",[(R,"        INVERTED.fetch_add(1, Ordering::Relaxed);\n","")],[GB,TW]),
 ("zero_served_below_only",[(R,"""        return Err(geom_core::k_stats::gate_rejection(
            names.0,
            lower,
            band,
            SizedPass::NonZero,
        ));""","""        let _ = SizedPass::NonZero; return Ok((lower, None));""")],[GB]),
 ("sign_served_above_only",[(R,"Sign::Positive => Err(geom_core::k_stats::straddle(names.1, lower, upper, band)),","Sign::Positive => Ok((upper, Some(above))),"),(R,"Sign::Negative => Err(geom_core::k_stats::straddle(names.1, upper, lower, band)),","Sign::Negative => Ok((upper, Some(above))),")],[GB]),
 ("pole_cap_turn",[("crates/topo/src/pcurves/decision.rs","geom::Surface::Sphere { .. } | geom::Surface::Torus { .. } => surface.cover().ok(),","geom::Surface::Sphere { .. } | geom::Surface::Torus { .. } => None,")],[SW]),
 ("placeholder_attribution",[(W,"self.reader.unfinished || self.faces.into_iter().any(pending)","{ let _ = pending; true }")],[TW,SW]),
 ("turn_minted_above_none",[(D,".and_then(|above| geom_brep::checked_above(below, above, band));",".and_then(|above| geom_brep::checked_above(below, above, band)).filter(|_| false);")],[SW]),
 ("turn_stored_above_none",[(D,"            above: bounds.above(),\n","            above: bounds.above().filter(|_| false),\n")],[SW]),
 ("door_tier3",[("crates/topo/src/validate.rs","let wedges = crate::WedgeReach::new(body, band);","let wedges = crate::WedgeReach::unfinished(body, band);")],[TW,SW,TOPO]),
]
only=sys.argv[1:]
env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR='/home/user/tl-m-target')
for name,edits,runs in M:
    if only and name not in only:
        continue
    files=set(f for f,_,_ in edits)
    for f,old,new in edits:
        s=open(f).read()
        assert s.count(old)==1,(name,f,old)
        open(f,'w').write(s.replace(old,new))
    try:
        for r in runs:
            t=time.time()
            p=subprocess.run(['cargo','nextest','run','--cargo-quiet','--no-fail-fast','--profile','default',*r.split()],env=env,capture_output=True,text=True)
            out=p.stdout+p.stderr
            fails=[line.strip() for line in out.splitlines() if line.strip().startswith(('FAIL','TIMEOUT','SIGSEGV','SIGABRT'))]
            summ=[line.strip() for line in out.splitlines() if 'Summary' in line or line.startswith('error')]
            with open('/home/user/tl-logs/mut/result.txt','a') as o:
                o.write(f"{name}\t{r}\t{int(time.time()-t)}s\t{summ[-1] if summ else 'NO SUMMARY rc=%d'%p.returncode}\n")
                for line in fails:
                    o.write(f"    {line[:200]}\n")
            open(f'/home/user/tl-logs/mut/{name}.log','a').write(out)
    finally:
        subprocess.run(['git','checkout','--',*sorted(files)])
open('/home/user/tl-logs/mut/result.txt','a').write("DONE\n")
