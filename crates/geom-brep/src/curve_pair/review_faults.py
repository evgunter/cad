import sys,subprocess,re,os
R='/root/.local/share/cad-work/rv-meet/'
S='/root/.local/share/cad-work/scratch-rv-meet/'
P=R+'crates/geom-brep/src/curve_pair/pose.rs'; C=R+'crates/geom-brep/src/curve_pair.rs'; W=R+'crates/geom-brep/src/curve_pair/walk.rs'
BOX='core::any::type_name::<T>().contains("Interval")'
F={
'0-none':(C,'    match &met {\n        Ok(met) => met.says(),','    match &met {\n        Ok(met) => met.says(),'),
'U1-run_left_open':(P,"        if open.is_some() {\n            geom_core::k_stats::splice(record);\n        }\n    }\n    match read {","        let _ = (open, record);\n    }\n    match read {"),
'U2-is_whole':(P,"            Err(open) => left_open(open, record),","            Err(_) => {}"),
'U3-one_curve':(P,"    if let Err(MeetFault::Escalated(open)) = read {\n        left_open(open, record);\n    }","    let _ = (read, record);"),
'U4-passes':(C,"if matches!(root, Root::Crossing) && self.points.iter().any(crossing) {","if false && matches!(root, Root::Crossing) && self.points.iter().any(crossing) {"),
'U5-run_beside':(P,"run_beside(kb, ka.point_at(theta))","kb.derivative_at(c.tb)"),
'P1-meeting-dropped-over-a-box':(C,"    match &met {\n        Ok(met) => met.says(),","    let mut met = met;\n    if %s && let Ok(m) = &mut met && m.points.len() > 1 {\n        m.points.pop();\n    }\n    match &met {\n        Ok(met) => met.says(),"%BOX),
'P2-crossing-undecided-over-a-box':(C,"    match &met {\n        Ok(met) => met.says(),","    let mut met = met;\n    if %s && let Ok(m) = &mut met {\n        for p in &mut m.points {\n            if matches!(p.kind, MeetingKind::Crossing) {\n                p.kind = MeetingKind::Undecided;\n            }\n        }\n    }\n    match &met {\n        Ok(met) => met.says(),"%BOX),
'P3-escalations-swallowed':(C,"|| meet_by_route(a, b, band), |_| true)","|| meet_by_route(a, b, band), |_| false)"),
'P4-escalations-swallowed-where-it-answers':(C,"|| meet_by_route(a, b, band), |_| true)","|| meet_by_route(a, b, band), |m| m.is_err())"),
'P5-refusal-not-said':(C,"        Err(_) => geom_core::k_stats::unanswered(),","        Err(_) => {}"),
'P6-undecided-said-as-touchless-crossing':(C,"MeetingKind::Undecided => (Some(Negative), None),","MeetingKind::Undecided => (Some(Positive), None),"),
'P7-second-side-not-said':(C,"            sides.map(|s| s.1),\n        ]","            sides.map(|s| s.0),\n        ]"),
'P8-beside-not-said':(C,"        if self.shared.is_some() {\n            lists.push(","        if false && self.shared.is_some() {\n            lists.push("),
'P9-common-swallowed-kind-SpeedNear-true':(W,"        .then(|| near.bend / near.half.powi(2));","        .then(|| near.bend / near.half.powi(2)).or(Some(T::zero()));"),
}
E=os.environ.get('RV_E','test(curve_pair::) - test(review_rows)'); X=os.environ.get('RV_X','').split()
def run(name):
    p,a,b=F[name]; s=open(p).read(); assert s.count(a)==1,(name,s.count(a))
    open(p,'w').write(s.replace(a,b))
    try:
        out=subprocess.run(['cargo','nextest','run','--profile','ci','--build-jobs','2','-j','2','-p','geom-brep','--lib','--no-fail-fast','-E',E]+X,cwd=R,capture_output=True,text=True,env={**os.environ,'RUST_MIN_STACK':'8388608'},timeout=1500)
    finally: open(p,'w').write(s)
    t=out.stdout+out.stderr
    open(S+'fault-'+name+'.log','w').write(t)
    red=sorted(set(re.findall(r'^\s+(?:FAIL|SIGABRT|TIMEOUT)[^\n]*?geom-brep (\S+)',t,re.M)))
    print(name,'::',re.findall(r'Summary.*',t)[-1:] or re.findall(r'^error.*',t,re.M)[:3], red,flush=True)
for n in (sys.argv[1:] or F): run(n)
