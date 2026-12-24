#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::common;
use common::{tol, try_replay_at};
use geom_core::Point2;
use profile::{ArcData, ArcSweep, ConstructedProfile, SketchPlane, Step, Target};
fn pt(x: f64, y: f64) -> Point2<f64> { Point2::new(x, y) }
fn at(x: f64, y: f64) -> Step<f64> { Step::At(pt(x, y)) }
fn to(x: f64, y: f64) -> Step<f64> { Step::LineTo(Target::Point(pt(x, y))) }
fn arc(cx: f64, cy: f64, p: Target<f64>) -> Step<f64> {
    Step::ArcTo(ArcData::Center { c: pt(cx, cy), winding: ArcSweep::Ccw, target: p })
}
fn p(x: f64, y: f64) -> Target<f64> { Target::Point(pt(x, y)) }
fn run(what: &str, steps: Vec<Step<f64>>) {
    match try_replay_at::<f64>(&steps) {
        Err(e) => println!("PROBE {what}: REFUSED {:.230}", format!("{e}").replace('\n', " ")),
        Ok(l) => {
            let v = ConstructedProfile::new(SketchPlane::xy(), vec![l.clone()]).validate(tol());
            println!("PROBE {what}: closes, joints {:?}, valid {}", l.constructed_joints(), v.is_ok());
        }
    }
}
#[test]
fn probe() {
    use Target::{Start, StartArriving};
    run("whole, one leg", vec![at(1., 0.), arc(0., 0., Start)]);
    run("whole, two legs bare", vec![at(1., 0.), arc(0., 0., p(-1., 0.)), arc(0., 0., Start)]);
    run("whole, .tangent() first", vec![at(1., 0.), arc(0., 0., p(-1., 0.)), Step::Tangent, arc(0., 0., StartArriving)]);
    run("half and chord", vec![at(1., 0.), arc(0., 0., p(-1., 0.)), Step::LineTo(Start)]);
    // wall then head, half section, up the wall
    run("wall then head", vec![at(0., 0.), to(1., 0.), to(1., 2.), arc(0., 2., p(0., 3.)), Step::LineTo(Start)]);
    run("wall .tangent() head", vec![at(0., 0.), to(1., 0.), to(1., 2.), Step::Tangent, arc(0., 2., p(0., 3.)), Step::LineTo(Start)]);
    run("head then wall", vec![at(0., 3.), arc(0., 2., p(-1., 2.)), Step::Tangent, Step::Line(2.), to(0., 0.), Step::LineTo(Start)]);
    run("two heads, seam at joint", vec![at(1., 2.), arc(0., 2., p(0., 3.)), to(0., -1.), arc(0., 0., p(1., 0.)), Step::ContinueTo(StartArriving)]);
    run("two heads, seam at pole", vec![at(0., -1.), arc(0., 0., p(1., 0.)), Step::Tangent, Step::Line(2.), arc(0., 2., p(0., 3.)), Step::LineTo(Start)]);
    // slot: right end, top, left end, bottom closes
    run("slot, seam at joint into end", vec![at(2., -1.), arc(2., 0., p(2., 1.)), Step::Tangent, Step::Line(4.), arc(-2., 0., p(-2., -1.)), Step::Tangent, Step::ContinueTo(StartArriving)]);
    run("bud: head, cone", vec![at(1., 0.), arc(0., 0., p(0., 1.)), to(0., -2.), Step::LineTo(Start)]);
    // The same outlines with the smooth joint declared and constructed, on circles.
    let tan = |t| Step::TangentArcTo(t);
    run("declared: whole", vec![at(1., 0.), arc(0., 0., p(-1., 0.)), Step::Tangent, tan(StartArriving)]);
    run("declared: wall then head", vec![at(0., 0.), to(1., 0.), to(1., 2.), Step::Tangent, tan(p(0., 3.)), Step::LineTo(Start)]);
    run("declared: two heads, seam at pole", vec![at(0., -1.), arc(0., 0., p(1., 0.)), Step::Tangent, Step::Line(2.), Step::Tangent, tan(p(0., 3.)), Step::LineTo(Start)]);
    run("declared: slot", vec![at(2., -1.), arc(2., 0., p(2., 1.)), Step::Tangent, Step::Line(4.), Step::Tangent, tan(p(-2., -1.)), Step::ContinueTo(StartArriving)]);
}
