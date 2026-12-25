#![allow(clippy::all)]
mod common; use common::*;
use geom_core::{Point2, Vec2, Interval};
use profile::path::program::{pen, Pen};
use profile::{ArcData, PathErrorKind, ReplayErrorKind, ShapeFaultKind, Step, StepForm, Target, chain_shape, replay};
use std::collections::BTreeMap;
type Hist = BTreeMap<String, usize>;

/// 1: continue_to == tangent + line_to, f64 and boxes.
#[test] fn spellings() {
    let mut r = Rng::from_seed(0xabc1); let mut built=[0;3]; let mut n=0; let mut bad=0; let mut k=Hist::new();
    for _ in 0..50_000 {
        let (h, close) = head(&mut r); let Some(t) = aim(&mut r, &h, close) else { continue }; let tl = tail(&mut r, close); n+=1;
        let a=[&h[..], &[Step::ContinueTo(t)], &tl].concat(); let b=[&h[..], &[Step::Tangent, Step::LineTo(t)], &tl].concat();
        let pairs=[(lowered(&a),lowered(&b)),(lowered(&boxed(&a,0.0)),lowered(&boxed(&b,0.0))),(lowered(&boxed(&a,1e-13)),lowered(&boxed(&b,1e-13)))];
        for (i,(x,y)) in pairs.into_iter().enumerate() {
            let s=x.0.map(|at| at+usize::from(at>=h.len()));
            if (s,&x.1)!=(y.0,&y.1) { bad+=1; if bad<4 { println!("DIFF lane {i} {a:?}\n {x:?}\n {y:?}"); } }
            if x.0.is_none() {built[i]+=1} else if x.0==Some(h.len()) {*k.entry(format!("{i} {}",x.1.split(' ').next().unwrap())).or_default()+=1}
        }
    }
    println!("SPELL n {n} built {built:?} bad {bad} {k:?}"); assert_eq!(bad,0);
}

fn director(r:&mut Rng, h:&[Step<f64>]) -> (Vec<Step<f64>>, &'static str) {
    match r.below(8) {
        0 => (vec![Step::Angle(r.range(-3.1,3.1))],"angle"),
        1 => (vec![Step::Toward{dx:r.range(-1.0,1.0),dy:r.range(-1.0,1.0)}],"toward"),
        2 => (vec![Step::Turn(r.range(-3.0,3.0))],"turn"),
        3 => (vec![Step::Turn([1e-9,1e-8,3e-9,1e-7,0.0,core::f64::consts::PI][r.below(6)])],"smallturn"),
        4 => (vec![Step::Cusp],"cusp"),
        5 => (vec![Step::Tangent],"tangent"),
        6 => { let Ok(Some(Pen{heading:Some(u),..}))=pen(h,None,tol()) else {return (vec![Step::Tangent],"tangent")}; let g=u.get(); let e=[1e-9,-1e-8,1e-7][r.below(3)]; (vec![Step::Toward{dx:g.x-g.y*e,dy:g.y+g.x*e}],"neartoward") }
        _ => (vec![Step::Fillet{radius:r.range(0.05,0.5)},Step::At(point(r)),Step::Angle(r.range(-3.1,3.1))],"arrival"),
    }
}
/// 2+3: same tip, line(len) vs line_to(its vertex): verdict, joints, vertices.
#[test] fn parity() {
    let mut r = Rng::from_seed(0xabc2); let mut hist=Hist::new(); let mut bad=0;
    for _ in 0..80_000 {
        let entry = r.below(6)==0;
        let h = if entry { vec![Step::At(point(&mut r))] } else { head(&mut r).0 };
        if !entry && !matches!(pen(&h,None,tol()),Ok(Some(_))) {continue}
        let (d,name)= if entry { (vec![Step::Angle(r.range(-3.0,3.0))],"entry") } else {director(&mut r,&h)};
        let hd=[&h[..],&d].concat();
        let Ok(Some(Pen{at,heading:Some(u),..}))=pen(&hd,None,tol()) else {continue};
        let len=[r.range(0.1,2.0),1e-3,1e-6,3e-8][r.below(4)];
        let q=at+u.get()*len;
        let tl=[leg(&mut r),vec![Step::LineTo(Target::Start)]].concat();
        let a=[&hd[..],&[Step::Line(len)],&tl].concat(); let b=[&hd[..],&[Step::LineTo(Target::Point(q))],&tl].concat();
        let f=|s:&[Step<f64>]| match replay(s,tol()) {
            Ok(l)=>Ok((l.vertices().iter().map(|v|(v.x.to_bits(),v.y.to_bits())).collect::<Vec<_>>(),l.constructed_joints().to_vec())),
            Err(e)=>Err((e.step(),match e.kind {ReplayErrorKind::Path(p)=>format!("{:?}",p.kind()),_=>"Transition".into()}))};
        let (x,y)=(f(&a),f(&b));
        *hist.entry(format!("{name} {}",match &x {Ok(_)=>"built".into(),Err((s,k)) if *s<=hd.len()=>format!("leg:{k}"),Err(_)=>"later".into()})).or_default()+=1;
        if x!=y { bad+=1; *hist.entry(format!("!DIFF {name} {:?} / {:?}",x.as_ref().map(|_|()).map_err(|e|&e.1),y.as_ref().map(|_|()).map_err(|e|&e.1))).or_default()+=1; if bad<4 {println!("PAR {name} len {len}\n{b:?}\n{x:?}\n{y:?}");} }
    }
    println!("PARITY bad {bad}\n{hist:#?}");
}
/// 2: vertex bit for bit, off-ray / behind / both / band, from every director.
#[test] fn targets() {
    let mut r=Rng::from_seed(0xabc3); let (eps,k)=(tol().eps(),tol().k()); let mut hist=Hist::new(); let mut moved=0;
    for _ in 0..80_000 {
        let entry=r.below(6)==0; let h=if entry {vec![Step::At(point(&mut r))]} else {head(&mut r).0};
        let (d,name)=if entry {(vec![Step::Angle(r.range(-3.0,3.0))],"entry")} else {director(&mut r,&h)};
        let hd=[&h[..],&d].concat();
        let Ok(Some(Pen{at,heading:Some(u),..}))=pen(&hd,None,tol()) else {continue}; let u=u.get();
        let (mn,m)=[("on",0.0),("in",0.8),("band",0.5*(1.0+k)),("off",2.0*k),("far",1e6*k)][r.below(5)];
        let (an,a)=[("ahead",1.0),("tip",0.0),("lenband",0.5*(1.0+k)*eps),("behind",-1.0)][r.below(4)];
        let s=if r.below(2)==0 {1.0} else {-1.0};
        let q=at+u*a+Vec2::new(-u.y,u.x)*(m*eps*s);
        let st=[&hd[..],&[Step::LineTo(Target::Point(q))]].concat();
        let out=match pen(&st,None,tol()) {Ok(Some(p))=>{ if (p.at.x.to_bits(),p.at.y.to_bits())!=(q.x.to_bits(),q.y.to_bits()) {moved+=1} "Ok".to_string()}
            Ok(None)=>"nopen".into(), Err(e)=>match e.kind {ReplayErrorKind::Path(p)=>format!("{:?}",p.kind()),_=>"Transition".into()}};
        let _=name; *hist.entry(format!("{mn}/{an} -> {out}")).or_default()+=1;
    }
    println!("TARGETS moved {moved}\n{hist:#?}"); assert_eq!(moved,0);
}
/// 3: a target inside the fillet's trimmed run (anchor inside the trimmed zone, or before it)
#[test] fn arrivals() {
    let mut r=Rng::from_seed(0xabc4); let mut hist=Hist::new(); let mut bad=0;
    for _ in 0..60_000 {
        let h=vec![Step::At(Point2::new(0.0,0.0)),Step::Toward{dx:1.0,dy:0.0}];
        let rad=r.range(0.1,1.0); let x=r.range(0.5,3.0); let anchor=r.range(-0.5,2.0); let th=r.range(0.3,2.8);
        let u=Vec2::new(th.cos(),th.sin()); let c=Point2::new(x,0.0); let setback=rad*(th/2.0).tan();
        let p=c+u*anchor; let s=r.range(-1.0,3.0); let q=c+u*s;
        let st=[&h[..],&[Step::Fillet{radius:rad},Step::At(p),Step::Toward{dx:u.x,dy:u.y},Step::LineTo(Target::Point(q)),Step::LineTo(Target::Point(Point2::new(-3.0,7.0))),Step::LineTo(Target::Start)]].concat();
        let out=replay(&st,tol());
        let inside = s < setback-1e-6; let short = s<anchor-1e-6;
        let o=match &out {Ok(_)=>"built".into(),Err(e)=>match &e.kind {ReplayErrorKind::Path(p)=>format!("{:?}@{}",p.kind(),e.step()),_=>"T".into()}};
        if out.is_ok() && (inside||short) {bad+=1; println!("BAD {st:?}");}
        *hist.entry(format!("inside {inside} short {short} {o}")).or_default()+=1;
    }
    println!("ARRIVALS bad {bad} {hist:#?}"); assert_eq!(bad,0);
}
/// 4: shape and replay agree on legality for every line_to form at every director.
#[test] fn shape() {
    let mut r=Rng::from_seed(0xabc5); let mut hist=Hist::new(); let mut bad=0;
    for _ in 0..80_000 {
        let entry=r.below(4)==0; let (h,close)=if entry {(vec![Step::At(point(&mut r))],false)} else {head(&mut r)};
        let (d,name)=if entry {[(vec![Step::Angle(1.0)],"entry"),(vec![Step::Fillet{radius:0.2}],"x")][0].clone()} else {director(&mut r,&h)};
        let d = if close {vec![[Step::Tangent,Step::Cusp][r.below(2)].clone()]} else {d};
        let t=[Target::Start,Target::StartArriving][r.below(2)];
        let st=[&h[..],&d,&[Step::LineTo(t)]].concat();
        let forms:Vec<StepForm>=st.iter().map(|s|s.form()).collect();
        let sh=chain_shape(&forms); let rp=replay(&st,tol());
        let at=st.len()-1;
        let key=match (&sh,&rp) {
            (Ok(_),Ok(_))=>"both".to_string(),
            (Ok(_),Err(e))=>match &e.kind {ReplayErrorKind::Path(p)=>{ if p.kind()==PathErrorKind::UnderdeterminedLeg {bad+=1} format!("geom {:?} at-close {}",p.kind(),e.step()==at)},_=>{bad+=1;"TRANSITION".into()}},
            (Err(f),Ok(_))=>{bad+=1;format!("SHAPE ONLY {f:?}")},
            (Err(f),Err(e))=>{ let k=match &e.kind {ReplayErrorKind::Path(p)=>p.kind(),_=>{bad+=1;PathErrorKind::Escalated}}; if e.step()==f.step && !matches!(f.kind,ShapeFaultKind::Order(_)) {bad+=1} format!("both refuse {:?} at {}",k,if e.step()==f.step {"same"} else {"earlier"})}};
        *hist.entry(format!("{t:?} {} {key}",if entry {"ENTRY"} else {name})).or_default()+=1;
    }
    println!("SHAPE bad {bad} {hist:#?}"); assert_eq!(bad,0);
}
/// Interval: a target whose box straddles.
#[test] fn boxes() {
    for w in [0.0,1e-13,1e-10,5e-10,2e-9,1e-7] {
        let st=vec![Step::At(Point2::new(0.0,0.0)),Step::Toward{dx:1.0,dy:0.0},Step::Line(1.0),Step::Tangent,Step::LineTo(Target::Point(Point2::new(2.0,0.0))),Step::LineTo(Target::Point(Point2::new(2.0,1.0))),Step::LineTo(Target::Start)];
        let mut b=boxed(&st,0.0); b[4]=Step::LineTo(Target::Point(Point2::new(Interval::from_bounds(2.0,2.0),Interval::from_bounds(-w,w))));
        println!("BOX {w:e} {}",lowered(&b).1.chars().take(150).collect::<String>());
    }
}
#[allow(dead_code)] fn unused(_:ArcData<f64>){}
