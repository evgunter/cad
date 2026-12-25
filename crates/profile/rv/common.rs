use geom_core::{Interval, Point2, Tol, Vec2};
use profile::path::program::{pen, Pen};
use profile::{ArcCarrierScalar, ArcData, ArcSide, ReplayErrorKind, Step, Target, replay};
pub use test_utils::fuzz::Rng;
pub fn tol() -> Tol { Tol::witness() }
pub fn point(r: &mut Rng) -> Point2<f64> { Point2::new(r.range(-3.0, 3.0), r.range(-3.0, 3.0)) }
pub fn side(r: &mut Rng) -> ArcSide { if r.below(2) == 0 { ArcSide::Left } else { ArcSide::Right } }
pub fn leg(r: &mut Rng) -> Vec<Step<f64>> {
    match r.below(9) {
        0 | 1 => vec![Step::LineTo(Target::Point(point(r)))],
        2 => vec![Step::ArcTo(ArcData::Bulge { target: Target::Point(point(r)), b: r.range(-0.9, 0.9) })],
        3 => vec![Step::Tangent, Step::TangentArcTo(Target::Point(point(r)))],
        4 => vec![Step::Angle(r.range(-3.0, 3.0)), Step::Line(r.range(0.1, 2.0))],
        5 => vec![Step::Turn(r.range(-2.0, 2.0)), Step::ArcTo(ArcData::Sweep { r: r.range(0.3, 2.0), side: side(r), angle: r.range(0.2, 2.5) })],
        6 => vec![Step::Line(r.range(0.1, 1.0))],
        7 => vec![Step::Fillet { radius: r.range(0.05, 0.4) }, Step::At(point(r)), Step::Angle(r.range(-3.0, 3.0)), Step::Line(r.range(0.1, 1.0))],
        _ => vec![Step::Cusp, Step::ArcTo(ArcData::Sweep { r: r.range(0.3, 2.0), side: side(r), angle: r.range(0.2, 1.5) })],
    }
}
/// A head that ends at a leg end, and whether it can close straight on the start.
pub fn head(r: &mut Rng) -> (Vec<Step<f64>>, bool) {
    let start = point(r);
    let mut h = vec![Step::At(start)];
    let theta = r.range(-3.0, 3.0);
    if r.below(4) == 0 {
        h.push(Step::ArcTo(ArcData::Bulge { target: Target::Point(point(r)), b: r.range(-0.9, 0.9) }));
    } else {
        h.extend([Step::Angle(theta), Step::Line(r.range(0.1, 2.0))]);
    }
    for _ in 0..r.below(3) { h.extend(leg(r)); }
    let close = r.below(3) == 0;
    if close {
        let back = if r.below(2) == 0 { theta } else { r.range(-3.0, 3.0) };
        let u = Vec2::new(back.cos(), back.sin());
        let (near, far) = (r.range(0.1, 1.0), r.range(1.1, 2.0));
        h.push(Step::LineTo(Target::Point(start - u * far)));
        h.push(Step::LineTo(Target::Point(start - u * near)));
    }
    (h, close)
}
pub fn aim(r: &mut Rng, h: &[Step<f64>], close: bool) -> Option<Target<f64>> {
    let (eps, k) = (tol().eps(), tol().k());
    if close { return Some([Target::Start, Target::StartArriving][r.below(2)]); }
    let Ok(Some(Pen { at, heading: Some(u), .. })) = pen(h, None, tol()) else { return None };
    let u = u.get();
    let miss = [0.0, 0.0, 0.9, -0.9, 0.5 * (1.0 + k), 2.0 * k][r.below(6)] * eps;
    let along = [r.range(0.1, 2.0), r.range(0.1, 2.0), 5.0 * k * eps, -0.5][r.below(4)];
    Some(Target::Point(at + u * along + Vec2::new(-u.y, u.x) * miss))
}
pub fn tail(r: &mut Rng, close: bool) -> Vec<Step<f64>> {
    if close { return vec![]; }
    let mut t = Vec::new();
    if r.below(3) == 0 { t.push(Step::Line(r.range(0.1, 1.0))); }
    t.extend(leg(r));
    t.push(Step::LineTo(Target::Start));
    t
}
pub fn lowered<T: ArcCarrierScalar + core::fmt::Debug>(steps: &[Step<T>]) -> (Option<usize>, String) {
    match replay(steps, tol()) {
        Ok(lp) => (None, format!("{lp:?} J{:?}", lp.constructed_joints())),
        Err(e) => { let s = e.step(); match e.kind {
            ReplayErrorKind::Path(e) => (Some(s), format!("{:?} {:?}", e.kind(), e.refusal())),
            ReplayErrorKind::Transition { state, verb } => (Some(s), format!("{state:?} {verb:?}")),
        } }
    }
}
pub fn boxed(steps: &[Step<f64>], w: f64) -> Vec<Step<Interval>> {
    steps.iter().map(|s| s.fixture_at(|x| if w == 0.0 { Interval::from_bounds(x, x) } else { Interval::from_bounds(x - w, x + w) })).collect()
}
