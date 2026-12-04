#!/usr/bin/env python3
"""Reviewer r1's delta mutants for PR 7262 at 276693b323, applied in a pristine worktree of that head."""
import os, subprocess, sys, time
os.chdir('/home/user/cad-clean')
DH='crates/geom-brep/src/dihedral.rs'; EN='crates/geom-brep/src/enters.rs'; SL='crates/topo/src/boolean/slit.rs'; D='crates/topo/src/pcurves/decision.rs'
P='acts: geom_brep::Acts::ZeroAs(geom_core::Sign::Positive),'
GB="-p geom-brep -E test(/reach::tests/)"
TW="-p topo -E test(/wedge_reach::tests|turn_reach_rows|cover_reach_rows|rim_face_opposed_rows|touch_sheets_part_rows/)"
CORE="--profile ci -p geom-brep -p topo"
SWEEP="--profile ci -p sweep"
M={
 # Every decision but the wedge and the two gates declares a Zero one action with a Positive, against its own code.
 "d1_other_rows_zero_as_positive":([
   (DH,"    name: TANGENT_SECOND_ORDER,\n    straddle: TANGENT_SECOND_ORDER_STRADDLE,\n    acts: Acts::EverySign,","    name: TANGENT_SECOND_ORDER,\n    straddle: TANGENT_SECOND_ORDER_STRADDLE,\n    acts: Acts::ZeroAs(geom_core::Sign::Positive),"),
   (DH,"    name: TANGENT_TUBE_MARGIN,\n    straddle: TANGENT_TUBE_MARGIN_STRADDLE,\n    acts: Acts::EverySign,","    name: TANGENT_TUBE_MARGIN,\n    straddle: TANGENT_TUBE_MARGIN_STRADDLE,\n    acts: Acts::ZeroAs(geom_core::Sign::Positive),"),
   (EN,"    straddle: \"enters_material_straddle\",\n    acts: crate::Acts::EverySign,","    straddle: \"enters_material_straddle\",\n    acts: crate::Acts::ZeroAs(geom_core::Sign::Positive),"),
   (SL,"    straddle: RIDER_WALL_BEND_ACROSS_STRADDLE,\n    acts: geom_brep::Acts::EverySign,","    straddle: RIDER_WALL_BEND_ACROSS_STRADDLE,\n    "+P),
   (SL,"    straddle: \"bool_rider_wall_side_straddle\",\n    acts: geom_brep::Acts::EverySign,","    straddle: \"bool_rider_wall_side_straddle\",\n    "+P),
   (D,"    straddle: \"pcurve_singular_turn_straddle\",\n    acts: geom_brep::Acts::EverySign,","    straddle: \"pcurve_singular_turn_straddle\",\n    "+P),
  ],[CORE]),
 "d2_wedge_rows_zero_as_positive":([(DH,"    name: DIHEDRAL_WEDGE,\n    straddle: DIHEDRAL_WEDGE_STRADDLE,\n    acts: Acts::EverySign,","    name: DIHEDRAL_WEDGE,\n    straddle: DIHEDRAL_WEDGE_STRADDLE,\n    acts: Acts::ZeroAs(geom_core::Sign::Positive),")],[GB,TW]),
 "d3_gates_zero_as_negative":([("crates/topo/src/boolean/join.rs","acts: geom_brep::Acts::ZeroAs(Sign::Positive),","acts: geom_brep::Acts::ZeroAs(Sign::Negative),"),("crates/topo/src/boolean/reduce.rs","acts: geom_brep::Acts::ZeroAs(Sign::Positive),","acts: geom_brep::Acts::ZeroAs(Sign::Negative),")],[TW]),
}
if sys.argv[1:]==['--check']:
    for n,(edits,_) in M.items():
        for f,old,new in edits:
            c=open(f).read().count(old)
            if c!=1: print("BAD",n,f,c)
    print("checked"); sys.exit()
env=dict(os.environ,CARGO_TARGET_DIR='/home/user/tgt-mut',CARGO_INCREMENTAL='0',CAD_FUZZ_SEED='0x2')
env.pop('CAD_TOLERANCE_EPS',None)
for name in sys.argv[1:]:
    edits,runs=M[name]
    files=sorted(set(f for f,_,_ in edits))
    for f,old,new in edits:
        s=open(f).read(); assert s.count(old)==1,(name,f); open(f,'w').write(s.replace(old,new))
    try:
        for r in runs:
            t=time.time()
            p=subprocess.run(['cargo','nextest','run','--cargo-quiet','--no-fail-fast',*r.split()],env=env,capture_output=True,text=True)
            out=p.stdout+p.stderr
            fails=sorted(set(l.strip().split(') ',1)[-1] for l in out.splitlines() if l.strip().startswith(('FAIL','TIMEOUT','SIGSEGV','SIGABRT'))))
            summ=[l.strip() for l in out.splitlines() if 'Summary' in l or l.startswith('error')]
            with open('/home/user/rv/d/mut2-result.txt','a') as o:
                o.write(f"{name}\t{r}\t{int(time.time()-t)}s\t{summ[-1] if summ else 'NO SUMMARY rc=%d'%p.returncode}\n")
                for l in fails: o.write(f"    FAIL {l[:220]}\n")
            open(f'/home/user/rv/d/mut2-{name}.log','a').write(out)
    finally:
        subprocess.run(['git','checkout','--',*files])
open('/home/user/rv/d/mut2-result.txt','a').write("DONE\n")
