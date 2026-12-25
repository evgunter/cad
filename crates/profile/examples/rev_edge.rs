use geom_core::{Point2, Tol};
use profile::*;
use std::f64::consts::PI;
fn p(x: f64, y: f64) -> Point2<f64> { Point2::new(x, y) }
fn t(x: f64, y: f64) -> Target<f64> { Target::Point(p(x, y)) }
fn show(what: &str, st: &[Step<f64>]) {
    let tol = Tol::witness();
    let forms: Vec<_> = st.iter().map(Step::form).collect();
    let r = replay_recording(st, tol);
    let shape = chain_shape(&forms);
    match r {
        Err(e) => println!("{what}: REFUSE @{} {}   [shape {}]", e.raised_at(), e.to_string().chars().take(230).collect::<String>(), shape.map(|_| "ok".to_string()).unwrap_or_else(|f| format!("{:?}", f.kind))),
        Ok((l, _)) => {
            let segs: Vec<String> = l.segments().iter().map(|s| match s.segment() { Segment::Arc(a) => format!("arc r={:.9} c=({:.6},{:.6}) sw={:.6}", a.radius, a.centre.x, a.centre.y, a.sweep), o => format!("{o:?}").chars().take(20).collect() }).collect();
            let j = l.constructed_joints().to_vec();
            let v = ConstructedProfile::new(SketchPlane::xy(), vec![l]).validate(tol).map(|_| "VALID".to_string()).unwrap_or_else(|e| format!("INVALID {}", e.to_string().chars().take(200).collect::<String>()));
            println!("{what}: {v}; joints {j:?} segs {segs:?} continues {:?}", shape.map(|s| s.continues()));
        }
    }
}
fn main() {
    let eps = Tol::witness().eps();
    let bulge = |target, b| Step::ArcTo(ArcData::Bulge { target, b });
    // cusp off a straight leg into a zero / near-zero bulge, straight back
    for b in [0.0, -0.0, 1e-300, 1e-15, 1e-10, 1e-8, 1e-3] {
        show(&format!("line.cusp.bulge({b:e})"), &[Step::At(p(0.0, 0.0)), Step::LineTo(t(4.0, 0.0)), Step::Cusp, bulge(t(1.0, 0.0), b), Step::LineTo(t(1.0, 3.0)), Step::LineTo(Target::Start)]);
    }
    show("line.cusp.line (for comparison)", &[Step::At(p(0.0, 0.0)), Step::LineTo(t(4.0, 0.0)), Step::Cusp, Step::Line(3.0), Step::LineTo(t(1.0, 3.0)), Step::LineTo(Target::Start)]);
    show("line.zero-bulge undeclared straight on", &[Step::At(p(0.0, 0.0)), Step::LineTo(t(4.0, 0.0)), Step::Tangent, bulge(t(6.0, 0.0), 0.0), Step::LineTo(t(1.0, 3.0)), Step::LineTo(Target::Start)]);
    show("angle.zero-bulge close StartArriving", &[Step::At(p(0.0, 0.0)), Step::LineTo(t(4.0, 0.0)), Step::LineTo(t(4.0, 3.0)), Step::LineTo(t(-3.0, 3.0)), Step::LineTo(t(-3.0, 0.0)), Step::Angle(0.0), bulge(Target::StartArriving, 0.0)]);
    show("angle.zero-bulge close Start", &[Step::At(p(0.0, 0.0)), Step::LineTo(t(4.0, 0.0)), Step::LineTo(t(4.0, 3.0)), Step::LineTo(t(-3.0, 3.0)), Step::LineTo(t(-3.0, 0.0)), Step::Angle(0.0), bulge(Target::Start, 0.0)]);
    // tiny leg washes out the next declared joint
    for ch in [0.5 * eps, 0.0] {
      show(&format!("tangent tiny bulge {ch:e} then tangent line at 90"), &[Step::At(p(0.0, 0.0)), Step::LineTo(t(4.0, 0.0)), Step::Tangent, bulge(t(4.0, ch), 0.0), Step::Tangent, Step::Line(3.0), Step::LineTo(t(-1.0, 3.0)), Step::LineTo(Target::Start)]);
      show(&format!("tiny bulge from entry {ch:e} then tangent line"), &[Step::At(p(0.0, 0.0)), bulge(t(0.0, ch), 0.3), Step::Tangent, Step::Line(3.0), Step::LineTo(t(-1.0, 3.0)), Step::LineTo(Target::Start)]);
      show(&format!("entry angle(1) tiny bulge {ch:e} then tangent line"), &[Step::At(p(0.0, 0.0)), Step::Angle(1.0), bulge(t(0.0, ch), 0.3), Step::Tangent, Step::Line(3.0), Step::LineTo(t(-1.0, 3.0)), Step::LineTo(Target::Start)]);
      let open = replay_open(&[Step::At(p(0.0, 0.0)), Step::LineTo(t(4.0, 0.0)), Step::Tangent, bulge(t(4.0, ch), 0.0), Step::Tangent, Step::Line(3.0)], Tol::witness());
      println!("   open path: {}", open.map(|c| format!("DREW {} legs joints {:?}", c.legs().count(), c.joints().map(|j| format!("{:?}", j.kind)).collect::<Vec<_>>())).unwrap_or_else(|e| e.to_string()));
    }
    // two-arc loop whose closing arc passes only within tolerance: how far apart are the circles
    for c in [1e-1, 1e-2, 1e-3] {
        let half = (c / 2.0f64).asin();
        let sw = 2.0 * half; let end = p(sw.sin(), 1.0 - sw.cos());
        let tilt = 0.9 * eps / c;
        let rest = 2.0 * PI - sw - 2.0 * tilt;
        show(&format!("two-arc circle chord {c}"), &[Step::At(p(0.0, 0.0)), Step::Toward { dx: 1.0, dy: 0.0 }, Step::ArcTo(ArcData::Sweep { r: 1.0, side: ArcSide::Left, angle: sw }), Step::Tangent, bulge(Target::StartArriving, (rest / 4.0).tan())]);
        let _ = end;
    }
    // entry bound direction + slack arc, then a seam read against it
    for k in [0.0, 0.9] {
        let a = k * eps; // off by <eps over arm 1
        show(&format!("entry toward, quarter leaves {k} eps off"), &[Step::At(p(0.0, 0.0)), Step::Angle(a), Step::ArcTo(ArcData::Center { c: p(0.0, 1.0), winding: ArcSweep::Ccw, target: t(1.0, 1.0) }), Step::Tangent, Step::ArcTo(ArcData::Via { q: p(0.5f64.sqrt() * 1.0, 1.0 + 0.5f64.sqrt()), target: t(0.0, 2.0) }), Step::Tangent, Step::Line(3.0), Step::Tangent, Step::ArcTo(ArcData::Center { c: p(-3.0, 1.0), winding: ArcSweep::Ccw, target: t(-3.0, 0.0) }), Step::ContinueTo(Target::StartArriving)]);
        show(&format!("same closed by line tangent(k={k})"), &[Step::At(p(0.0, 0.0)), Step::Angle(a), Step::ArcTo(ArcData::Center { c: p(0.0, 1.0), winding: ArcSweep::Ccw, target: t(1.0, 1.0) }), Step::Tangent, Step::ArcTo(ArcData::Via { q: p(0.5f64.sqrt() * 1.0, 1.0 + 0.5f64.sqrt()), target: t(0.0, 2.0) }), Step::Tangent, Step::Line(3.0), Step::Tangent, Step::ArcTo(ArcData::Center { c: p(-3.0, 1.0), winding: ArcSweep::Ccw, target: t(-3.0, 0.0) }), Step::Tangent, Step::ContinueTo(Target::StartArriving)]);
    }
    // seam margin compounding: entry heading off by .9 eps one way, seam arrival .9 the other: joint is 1.8 eps
    {
        let o = 0.9 * eps;
        let (s, c) = o.sin_cos(); let _ = c;
        // first arc leaves along +x exactly; bound entry says +o; closing line arrives along +2o
        let far = p(-1.0, -(2.0 * o).tan());
        show("entry off +.9, seam off +.9 more", &[Step::At(p(0.0, 0.0)), Step::Angle(o), Step::ArcTo(ArcData::Center { c: p(0.0, 1.0), winding: ArcSweep::Ccw, target: t(1.0, 1.0) }), Step::LineTo(t(1.0, 4.0)), Step::LineTo(t(-1.0, 4.0)), Step::LineTo(t(far.x, far.y)), Step::LineTo(Target::StartArriving)]);
        show("entry off +.9, seam undeclared at 9.5+.9", &[Step::At(p(0.0, 0.0)), Step::Angle(-o), Step::ArcTo(ArcData::Center { c: p(0.0, 1.0), winding: ArcSweep::Ccw, target: t(1.0, 1.0) }), Step::LineTo(t(1.0, 4.0)), Step::LineTo(t(-1.0, 4.0)), Step::LineTo(t(-1.0, -(9.5 * eps).tan())), Step::LineTo(Target::Start)]);
        show("same, entry free", &[Step::At(p(0.0, 0.0)), Step::ArcTo(ArcData::Center { c: p(0.0, 1.0), winding: ArcSweep::Ccw, target: t(1.0, 1.0) }), Step::LineTo(t(1.0, 4.0)), Step::LineTo(t(-1.0, 4.0)), Step::LineTo(t(-1.0, -(9.5 * eps).tan())), Step::LineTo(Target::Start)]);
        let _ = s;
    }
    // nothing drawn, closing
    for tgt in [Target::Start, Target::StartArriving] { for lead in [Step::Angle(0.3), Step::Toward { dx: 0.0, dy: 1.0 }] {
        for s in [ArcData::Bulge { target: tgt, b: 0.3 }, ArcData::Bulge { target: tgt, b: 0.0 }, ArcData::Via { q: p(1.0, 1.0), target: tgt }, ArcData::Center { c: p(1.0, 0.0), winding: ArcSweep::Cw, target: tgt }, ArcData::End { target: tgt }] {
            show(&format!("nothing drawn {:?}", s.mode()), &[Step::At(p(0.0, 0.0)), lead, Step::ArcTo(s)]);
        } } }
    // bound arrival with each closing form and a closing target; and an arc starting inside the trim
    for s in [ArcData::Bulge { target: Target::Start, b: 0.3 }, ArcData::Via { q: p(9.0, 9.0), target: Target::StartArriving }, ArcData::Center { c: p(4.0, 0.0), winding: ArcSweep::Cw, target: t(7.0, 3.0) }] {
        show("bound arrival at..toward", &[Step::At(p(0.0, 0.0)), Step::Angle(0.0), Step::Fillet { radius: 1.0 }, Step::At(p(4.0, 3.0)), Step::Toward { dx: 0.0, dy: 1.0 }, Step::ArcTo(s)]);
        show("bound arrival toward..at", &[Step::At(p(0.0, 0.0)), Step::Angle(0.0), Step::Fillet { radius: 1.0 }, Step::Toward { dx: 0.0, dy: 1.0 }, Step::At(p(4.0, 3.0)), Step::ArcTo(s)]);
        show("bound arrival inside trim", &[Step::At(p(0.0, 0.0)), Step::Angle(0.0), Step::Fillet { radius: 1.0 }, Step::At(p(4.0, 0.5)), Step::Toward { dx: 0.0, dy: 1.0 }, Step::ArcTo(s)]);
        show("open fillet, at only", &[Step::At(p(0.0, 0.0)), Step::Angle(0.0), Step::Fillet { radius: 1.0 }, Step::At(p(4.0, 3.0)), Step::ArcTo(s)]);
    }
}
