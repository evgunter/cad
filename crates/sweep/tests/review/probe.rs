//! Shared fixtures, and the oracle: a Boolean reading of the added material.
use geom_core::test_support::RawEnds as _;
use geom_core::{Affine3, Angle, Point2, Point3, Real, Tol, UnitVec3, Vec3};
use sweep::test_support::{corners, extruded, finished, sketch_at};
use topo::{Assembled, Body, Draft, Drafted, DraftError, FaceKey, FinishedBody, NeutralPlane, draft_faces};

pub fn tol() -> Tol {
    Tol::witness()
}
pub trait Lane: topo::props::CertifiedPolicy + geom_core::CertifiedBounds {}
impl Lane for f64 {}
impl Lane for geom_core::Interval {}
pub type Done<T> = <T as topo::AtRestPolicy>::Finished;

pub fn prism<T: Lane>(outline: &[(f64, f64)], z: (f64, f64)) -> Body<T> {
    let ring: Vec<(Point2<T>, T)> = corners(outline);
    extruded(
        sketch_at(T::from_f64(z.0)),
        vec![profile::test_support::bulge_loop(ring)],
        T::from_f64(z.1 - z.0),
        tol(),
    )
}
pub fn boxed<T: Lane>(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<T> {
    prism(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], z)
}
pub fn block<T: Lane>() -> Body<T> {
    boxed((0.0, 4.0), (0.0, 3.0), (0.0, 2.0))
}
pub fn less<T: Lane>(base: Body<T>, tool: Body<T>) -> Body<T> {
    let (base, tool) = (finished("base", base, tol()), finished("tool", tool, tol()));
    let out = topo::subtract(&base, &tool, tol()).expect("cut");
    let cut: &Body<T> = &out.body().expect("material").body;
    cut.clone()
}
pub fn turned(body: &Body<f64>, axis: [f64; 3], by: f64, to: [f64; 3]) -> Body<f64> {
    let o = Point3::new(0.0, 0.0, 0.0);
    let axis = UnitVec3::chord(Vec3::new(axis[0], axis[1], axis[2])).0.get();
    let turn = geom_core::test_support::rigid(&Affine3::rotation_about_axis(o, axis, by), tol());
    let b = topo::transform_rigid(body, &turn).unwrap();
    let to = Vec3::new(to[0], to[1], to[2]);
    topo::transform_rigid(&b, &geom_core::RigidMotion::translation(to).unwrap()).unwrap()
}
pub fn try_beside<T: Lane>(parts: &[Body<T>]) -> Result<topo::Censused<T>, String> {
    let mut all = parts[0].clone();
    for part in &parts[1..] {
        topo::graft_disjoint(&mut all, part).map_err(|e| format!("{e:?}"))?;
    }
    topo::finish_assembled(Assembled::of_solids(all), tol()).map_err(|e| format!("{e:?}"))
}
pub fn beside<T: Lane>(parts: &[Body<T>]) -> topo::Censused<T> {
    try_beside(parts).unwrap()
}
pub fn along<T: Lane>(pull: [f64; 3], normal: [f64; 3], at: [f64; 3], angle: f64) -> Draft<T> {
    let v = |a: [f64; 3]| Vec3::new(T::from_f64(a[0]), T::from_f64(a[1]), T::from_f64(a[2]));
    Draft {
        pull: UnitVec3::chord(v(pull)).0,
        neutral: NeutralPlane {
            origin: Point3::new(T::from_f64(at[0]), T::from_f64(at[1]), T::from_f64(at[2])),
            normal: UnitVec3::chord(v(normal)).0,
        },
        angle: Angle::radians(T::from_f64(angle)),
    }
}
/// A wall leans out by `slope` per height from `z0`, where `slope` > 0.
pub fn out<T: Lane>(z0: f64, slope: f64) -> Draft<T> {
    let z = [0.0, 0.0, 1.0];
    along(z, z, [0.0, 0.0, z0], -slope.atan())
}
pub fn facing<T: Lane>(body: &Body<T>, n: [f64; 3], at: [f64; 3]) -> Vec<FaceKey> {
    let mid = |x: T| 0.5 * (x.lo() + x.hi());
    let near = |x: T, w: f64| (mid(x) - w).abs() < 1e-6;
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            topo::face_normal::face_plane(body, f).is_some_and(|p| {
                let o = p.origin;
                let off = (T::from_f64(at[0]) - o.x) * p.normal.x
                    + (T::from_f64(at[1]) - o.y) * p.normal.y
                    + (T::from_f64(at[2]) - o.z) * p.normal.z;
                near(p.normal.x, n[0]) && near(p.normal.y, n[1]) && near(p.normal.z, n[2]) && near(off, 0.0)
            })
        })
        .collect()
}
pub fn right<T: Lane>(body: &Body<T>) -> FaceKey {
    facing(body, [1.0, 0.0, 0.0], [4.0, 0.0, 0.0])[0]
}
pub fn draft<T: Lane>(body: &Done<T>, walls: &[FaceKey], d: Draft<T>) -> Result<Drafted<T>, DraftError<T>> {
    draft_faces(body, walls, d, tol())
}
/// (solid of the added, solid of the reached, sure), by place in the body.
pub fn pairs<T: Lane>(out: &Drafted<T>) -> Vec<(usize, usize, bool)> {
    let body: &Body<T> = &out.body;
    let at = |f| body.solids().position(|(s, _)| Some(s) == body.solid_of_face(f)).unwrap();
    let sure = out.made.overlaps.iter().map(|p| (at(p.added), at(p.reached), true));
    let not = out.made.undecided.iter().map(|p| (at(p.added), at(p.reached), false));
    sure.chain(not).collect()
}
pub fn volume(body: &Done<f64>) -> f64 {
    topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure.volume
}
/// The volume of `(after − before) ∩ other`, by Booleans alone.
pub fn added_volume(before: &Done<f64>, after: &Done<f64>, other: &Done<f64>) -> Option<f64> {
    // vol((A − B) ∩ C) = vol(A ∩ C) − vol(A ∩ B ∩ C)
    let first = topo::subtract(after, before, tol()).ok()?;
    let Some(first) = first.body() else { return Some(0.0) };
    let both = topo::intersect(&first.body, other, tol()).ok()?;
    Some(both.body().map_or(0.0, |b| volume(&b.body)))
}
pub fn records<T: Lane>(b: &Done<T>) -> Vec<String> {
    let mut all: Vec<String> = FinishedBody::records(b).cell_pairs().map(|p| format!("{p:?}")).collect();
    all.sort();
    all
}
