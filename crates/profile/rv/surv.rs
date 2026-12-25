#![allow(clippy::all)]
mod common; use common::*; use geom_core::Point2; use profile::{Step, Target};
fn to(x:f64,y:f64)->Step<f64>{Step::LineTo(Target::Point(Point2::new(x,y)))}
#[test] fn surv() {
    let e=tol().eps(); let short=|s:String| s.split(' ').next().unwrap().to_string();
    // a straight run whose every leg drifts 0.4 eps the same way
    let mut s=vec![Step::At(Point2::new(0.0,0.0)),to(1.0,0.0)];
    for k in 1..=40 { s.extend([Step::Tangent,to(1.0+k as f64,0.4*e*k as f64)]); }
    s.extend([to(41.0,50.0),Step::LineTo(Target::Start)]);
    let (at,o)=lowered(&s); println!("RUN refused at {at:?} {}",short(o));
    // a close whose own leg is the short one: seam turn 0.05 over 3 eps..100 eps
    for l in [5.0,40.0,1000.0] { let l=l*e; let a=0.05_f64; let q=Point2::new(-l*a.cos(),-l*a.sin());
        let s=vec![Step::At(Point2::new(0.0,0.0)),Step::Toward{dx:1.0,dy:0.0},Step::Line(1.0),to(1.0,1.0),to(-1.0,1.0),Step::LineTo(Target::Point(q)),Step::Angle(a),Step::LineTo(Target::Start)];
        let (at,o)=lowered(&s); println!("SEAM {l:e} at {at:?} {}",short(o)); }
}
