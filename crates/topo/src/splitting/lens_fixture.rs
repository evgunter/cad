//! **The sliver whose wall closes a lens at one vertex**, posed: the
//! seamless drum cut by a plane leaning on its rim's tangent at its one
//! vertex. Shared by the verdict's rows
//! (`tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`, whose
//! module doc draws it) and the rests' (`rest_rows::lens`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::fixture;
use geom_core::{Affine3, Band, Point3, Real, RigidMotion, Tol, UnitVec3, Vec3};

use crate::{AtRestPolicy, Body, FinishedBody as _, Reflection};

/// The drum's radius.
pub(crate) const RADIUS: f64 = 0.53;
/// The drum's height.
pub(crate) const HEIGHT: f64 = 1.1;
/// The cutting plane's lean into the drum, in radians.
pub(crate) const LEAN: f64 = 0.2;

fn vec<T: AtRestPolicy>(x: [f64; 3]) -> Vec3<T> {
    Vec3::new(x[0], x[1], x[2]).map(fixture::<T>)
}

fn point<T: AtRestPolicy>(x: [f64; 3]) -> Point3<T> {
    Point3::new(fixture::<T>(x[0]), fixture::<T>(x[1]), fixture::<T>(x[2]))
}

/// The drum and its cutting plane, each mapped as one pose maps them.
pub struct Posed<T: AtRestPolicy> {
    /// The pose and the scalar.
    pub what: String,
    /// The drum, posed.
    pub drum: T::Finished,
    /// A point of the cutting plane, the sliver's one vertex.
    pub origin: Point3<T>,
    /// The cutting plane's normal, into the sliver.
    pub normal: Vec3<T>,
    /// The pose's inverse, at `f64`: a posed point's place as built.
    pub back: Affine3<f64>,
}

/// The drum and its plane as built, turned 0.7 rad about `(1, 2, 3)`
/// through the origin, moved a hundred units out along `(1, 2, 3)`, and
/// mirrored across the plane through `(0.1, −0.2, 0.3)` square to
/// `(1, 2, 3)`; its radius and height non-dyadic in every pose.
pub fn every_pose<T: AtRestPolicy>(scalar: &str, tol: Tol) -> Vec<Posed<T>> {
    let band = Band::linear(tol).unwrap();
    let axis = UnitVec3::new(vec::<T>([1.0, 2.0, 3.0]), "the turn's axis", band).unwrap();
    let motions = [
        ("as built", None),
        (
            "turned",
            Some(RigidMotion::rotation(axis, fixture::<T>(0.7)).unwrap()),
        ),
        (
            "a hundred units out",
            Some(
                RigidMotion::translation(vec::<T>(
                    [1.0, 2.0, 3.0].map(|x| 100.0 * x / 14.0_f64.sqrt()),
                ))
                .unwrap(),
            ),
        ),
    ];
    let back = |name: &str| {
        let axis = UnitVec3::new(vec::<f64>([1.0, 2.0, 3.0]), "the turn's axis", band).unwrap();
        match name {
            "turned" => RigidMotion::rotation(axis, -0.7).unwrap().to_affine(),
            "a hundred units out" => {
                Affine3::translation(vec([1.0, 2.0, 3.0].map(|x| -100.0 * x / 14.0_f64.sqrt())))
            }
            _ => Affine3::translation(Vec3::zero()),
        }
    };
    let built = || crate::test_support::seamless_drum::<T>(RADIUS, HEIGHT, tol);
    let (origin, normal) = (
        point::<T>([RADIUS, 0.0, HEIGHT]),
        vec::<T>([-Real::sin(LEAN), 0.0, Real::cos(LEAN)]),
    );
    let mut posed: Vec<Posed<T>> = motions
        .into_iter()
        .map(|(name, motion)| {
            let what = format!("the sliver {name}, at {scalar}");
            let (body, origin, normal) = match motion {
                None => (built(), origin, normal),
                Some(m) => (
                    crate::transform_rigid(&built(), &m).unwrap(),
                    m.transform_point(origin),
                    m.transform_vec(normal),
                ),
            };
            Posed {
                back: back(name),
                drum: crate::test_support::finished(&what, body, tol),
                what,
                origin,
                normal,
            }
        })
        .collect();
    let reflection =
        Reflection::across(point([0.1, -0.2, 0.3]), vec([1.0, 2.0, 3.0]), tol).expect("a mirror");
    let mirror = reflection.to_affine();
    let what = format!("the sliver mirrored, at {scalar}");
    let drum = posed[0]
        .drum
        .mirrored(&reflection, tol)
        .expect("a mirror keeps it finished");
    posed.push(Posed {
        back: Reflection::across(point([0.1, -0.2, 0.3]), vec([1.0, 2.0, 3.0]), tol)
            .expect("a mirror")
            .to_affine(),
        what,
        drum,
        origin: mirror.transform_point(origin),
        normal: mirror.transform_vec(normal),
    });
    posed
}

/// The piece of the drum on the normal's side of the plane through the
/// pose's origin: the sliver. `None` where the split refuses at
/// `Interval` in a pose that turns the drum's axis off `z`, as it does at
/// its ring path's turn
/// (`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`);
/// every other pose splits.
pub fn sliver<T: AtRestPolicy>(p: &Posed<T>, interval: bool, tol: Tol) -> Option<Body<T>> {
    let plane = crate::test_support::split_plane(p.origin, p.normal, tol);
    let cut = match crate::split(&p.drum, &plane, tol) {
        Ok(cut) => cut,
        Err(e) => {
            let read = format!("{e:?}");
            assert!(
                interval
                    && (p.what.contains("turned") || p.what.contains("mirrored"))
                    && read.starts_with("Join(Escalated")
                    && read.contains("split_ring_path_turn"),
                "{}: splits: {read}",
                p.what
            );
            return None;
        }
    };
    let body = cut
        .above
        .body()
        .unwrap_or_else(|| panic!("{}: material above", p.what))
        .clone()
        .into_body();
    assert_eq!(
        (
            body.vertices().count(),
            body.edges().count(),
            body.faces().count()
        ),
        (1, 2, 3),
        "{}: one vertex, two edges, three faces",
        p.what
    );
    Some(body)
}
