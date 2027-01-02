//! **The scenes a draft row builds**: the block and the boxes about it, cuts
//! of them, the draft from a level plane, and the plane faces a row picks by
//! where they stand.

use geom_core::test_support::RawEnds as _;
use geom_core::{Angle, Interval, Point2, Point3, Tol, UnitVec3};
use sweep::test_support::{corners, extruded, finished, sketch_at};
use topo::{Body, Draft, FaceKey, NeutralPlane};

pub fn tol() -> Tol {
    Tol::witness()
}

/// The scalars the rows run at.
pub trait Lane: topo::props::CertifiedPolicy + geom_core::CertifiedBounds {}
impl Lane for f64 {}
impl Lane for Interval {}

pub type Done<T> = <T as topo::AtRestPolicy>::Finished;

pub const DEG: f64 = core::f64::consts::PI / 180.0;

/// A closed loop of straight sides.
pub fn ring<T: Lane>(pts: &[(f64, f64)]) -> profile::ProfileLoop<T> {
    let verts: Vec<(Point2<T>, T)> = corners(pts);
    profile::test_support::bulge_loop(verts)
}

/// The rectangle `[x0, x1] × [y0, y1]`, counterclockwise.
pub fn rect(x: (f64, f64), y: (f64, f64)) -> [(f64, f64); 4] {
    [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// The loops extruded over `z`, the first the outline.
pub fn slab<T: Lane>(loops: &[&[(f64, f64)]], z: (f64, f64)) -> Body<T> {
    extruded(
        sketch_at(T::from_f64(z.0)),
        loops.iter().map(|l| ring(l)).collect(),
        T::from_f64(z.1 - z.0),
        tol(),
    )
}

pub fn boxed<T: Lane>(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<T> {
    slab(&[&rect(x, y)], z)
}

/// The block that the rows draft, `[0,4] × [0,3] × [0,2]`.
pub fn block<T: Lane>() -> Body<T> {
    boxed((0.0, 4.0), (0.0, 3.0), (0.0, 2.0))
}

pub fn at_rest<T: Lane>(body: Body<T>) -> Done<T> {
    finished("the operand", body, tol())
}

/// `base` less `tool`, with the touches the cut recorded.
pub fn cut<T: Lane>(base: &Done<T>, tool: Body<T>) -> Done<T> {
    let out = topo::subtract(base, &at_rest(tool), tol()).expect("the fixture's cut succeeds");
    out.body().expect("the cut leaves material").body.clone()
}

/// `base` less `tool`, bare.
pub fn less<T: Lane>(base: Body<T>, tool: Body<T>) -> Body<T> {
    let out: &Body<T> = &cut(&at_rest(base), tool);
    out.clone()
}

/// Pulled along `+z`, from the level plane at `z0`, by `angle`.
pub fn from_level<T: Lane>(z0: f64, angle: f64) -> Draft<T> {
    Draft {
        pull: UnitVec3::exact_z(),
        neutral: NeutralPlane {
            origin: Point3::new(T::zero(), T::zero(), T::from_f64(z0)),
            normal: UnitVec3::exact_z(),
        },
        angle: Angle::radians(T::from_f64(angle)),
    }
}

pub fn mid<T: Lane>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

/// The plane faces whose outward normal is `n`, on the plane through `at`,
/// in the arena's order.
pub fn all_facing<T: Lane>(body: &Body<T>, n: [f64; 3], at: [f64; 3]) -> Vec<FaceKey> {
    let faces = body.faces().map(|(f, _)| f);
    faces
        .filter(|&f| {
            topo::face_normal::face_plane(body, f).is_some_and(|p| {
                let m = [mid(p.normal.x), mid(p.normal.y), mid(p.normal.z)];
                let o = [mid(p.origin.x), mid(p.origin.y), mid(p.origin.z)];
                let off: f64 = (0..3).map(|i| m[i] * (at[i] - o[i])).sum();
                (0..3).all(|i| (m[i] - n[i]).abs() < 1e-6) && off.abs() < 1e-6
            })
        })
        .collect()
}

/// The one plane face with outward normal `n` through `at`.
#[track_caller]
pub fn facing<T: Lane>(body: &Body<T>, n: [f64; 3], at: [f64; 3]) -> FaceKey {
    let found = all_facing(body, n, at);
    let [face] = found[..] else {
        panic!("one face stands there: {found:?}")
    };
    face
}
