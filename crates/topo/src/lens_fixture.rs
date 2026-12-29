//! **The sliver whose wall closes a lens at one vertex**, posed: the
//! seamless drum cut by a plane leaning on its rim's tangent at its one
//! vertex. Shared by the verdict's rows
//! (`tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`, whose
//! module doc draws it) and the rests' (`splitting::lens_rest_rows`).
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

/// How the drum and its plane are carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    /// Not at all.
    AsBuilt,
    /// Turned 0.7 rad about `(1, 2, 3)` through the origin.
    Turned,
    /// Moved a hundred units along `(1, 2, 3)`.
    FarOut,
    /// Mirrored across the plane through `(0.1, −0.2, 0.3)` square to
    /// `(1, 2, 3)`.
    Mirrored,
}

impl Pose {
    const EVERY: [Self; 4] = [Self::AsBuilt, Self::Turned, Self::FarOut, Self::Mirrored];

    const fn name(self) -> &'static str {
        match self {
            Self::AsBuilt => "as built",
            Self::Turned => "turned",
            Self::FarOut => "a hundred units out",
            Self::Mirrored => "mirrored",
        }
    }

    /// Whether it turns the drum's axis off `z`, where the split refuses
    /// at `Interval` ([`sliver`]).
    #[must_use]
    pub const fn turns_the_axis(self) -> bool {
        match self {
            Self::AsBuilt | Self::FarOut => false,
            Self::Turned | Self::Mirrored => true,
        }
    }

    /// Its motion, or its inverse where `back`; `None` as built and
    /// mirrored, which are none.
    fn motion<T: AtRestPolicy>(self, back: bool, tol: Tol) -> Option<RigidMotion<T>> {
        let signed = |x: f64| if back { -x } else { x };
        let along = [1.0, 2.0, 3.0];
        match self {
            Self::AsBuilt | Self::Mirrored => None,
            Self::Turned => {
                let band = Band::linear(tol).unwrap();
                let axis = UnitVec3::new(
                    vec::<T>(along),
                    geom_core::test_support::StandIn::Reading,
                    band,
                )
                .unwrap();
                Some(RigidMotion::rotation(axis, fixture::<T>(signed(0.7))).unwrap())
            }
            Self::FarOut => {
                let by = along.map(|x| signed(100.0) * x / 14.0_f64.sqrt());
                Some(RigidMotion::translation(vec::<T>(by)).unwrap())
            }
        }
    }

    /// Its inverse, at `f64`.
    fn back(self, tol: Tol) -> Affine3<f64> {
        match self {
            Self::Mirrored => mirror::<f64>(tol).to_affine(),
            _ => self
                .motion::<f64>(true, tol)
                .map_or_else(|| Affine3::translation(Vec3::zero()), |m| m.to_affine()),
        }
    }
}

fn mirror<T: AtRestPolicy>(tol: Tol) -> Reflection<T> {
    Reflection::across(point([0.1, -0.2, 0.3]), vec([1.0, 2.0, 3.0]), tol).expect("a mirror")
}

/// The drum and its cutting plane, each mapped as one pose maps them.
pub struct Posed<T: AtRestPolicy> {
    /// The pose.
    pub pose: Pose,
    /// The pose and the scalar, as a row names them.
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

/// The drum and its plane in every [`Pose`]; its radius and height
/// non-dyadic in each.
pub fn every_pose<T: AtRestPolicy>(scalar: &str, tol: Tol) -> Vec<Posed<T>> {
    let built = || crate::test_support::seamless_drum::<T>(RADIUS, HEIGHT, tol);
    let (origin, normal) = (
        point::<T>([RADIUS, 0.0, HEIGHT]),
        vec::<T>([-Real::sin(LEAN), 0.0, Real::cos(LEAN)]),
    );
    Pose::EVERY
        .map(|pose| {
            let what = format!("the sliver {}, at {scalar}", pose.name());
            let finished = |body| crate::test_support::finished(&what, body, tol);
            let (drum, origin, normal) = match (pose, pose.motion::<T>(false, tol)) {
                (Pose::Mirrored, _) => {
                    let reflection = mirror::<T>(tol);
                    let map = reflection.to_affine();
                    (
                        finished(built())
                            .mirrored(&reflection, tol)
                            .expect("a mirror keeps it finished"),
                        map.transform_point(origin),
                        map.transform_vec(normal),
                    )
                }
                (_, None) => (finished(built()), origin, normal),
                (_, Some(m)) => (
                    finished(crate::transform_rigid(&built(), &m).unwrap()),
                    m.transform_point(origin),
                    m.transform_vec(normal),
                ),
            };
            Posed {
                pose,
                back: pose.back(tol),
                drum,
                what,
                origin,
                normal,
            }
        })
        .into()
}

/// The piece of the drum on the normal's side of the plane through the
/// pose's origin: the sliver, as `above` splits it off (`topo::split`,
/// handed in: a fixture at the root names no engine's door). `None` where
/// the split refuses at `Interval` at its ring path's turn: in a pose that
/// turns the drum's axis off `z`
/// (`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`),
/// and since PR 11053 in every pose, the turn's margin in band with no
/// terminal sliver, which an agreeing ladder no longer passes over a box.
/// At `f64` every pose splits.
pub fn sliver<T: AtRestPolicy>(
    p: &Posed<T>,
    interval: bool,
    above: impl Fn(&T::Finished, Point3<T>, Vec3<T>) -> Result<Body<T>, String>,
) -> Option<Body<T>> {
    let body = match above(&p.drum, p.origin, p.normal) {
        Ok(body) => body,
        Err(read) => {
            assert!(
                interval
                    && read.starts_with("Join(Escalated")
                    && read.contains(crate::RingPathRead::Turn.key()),
                "{}: splits: {read}",
                p.what
            );
            return None;
        }
    };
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
