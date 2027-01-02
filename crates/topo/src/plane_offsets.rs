//! **How far an entity's points are offset from a plane** ([`offsets`]):
//! the read behind a selection by position (`docs/SELECT-DESIGN.md` §1,
//! "An entity is where all its points are").
//!
//! Each point `x` of the entity has the offset `(x − p)·n` from the whole
//! plane through `p` with the unit normal `n`. What is read is the least
//! of them and the greatest, each bounded from both sides. Nothing here
//! decides: a reader compares the two bounds of an end, and where they do
//! not agree the end is undecided.
//!
//! **The bound from outside** is the entity's region's: an edge's cover, or
//! a face's met with the support of its boundary and of its surface's
//! crests ([`face_support_along`]). **The bound from inside** is a point
//! of the entity: of its boundary, or a crest decided to lie on the face
//! ([`face_support_below`]). The two agree to rounding on a vertex, on an
//! edge whose cover reads it exactly
//! ([`geom_brep::extent::cover_is_exact`]), and on a face bounded by such
//! edges whose surface's crests are read (`carrier_crests`, `cover.rs`).
//! Elsewhere they part, by as much as the face bulges past its edges.

use geom_core::{Band, Point3, UnitVec3, Vec3};

use crate::body::Body;
use crate::cover::{
    EdgeUncovered, FaceUncovered, edge_cover, edge_support_below, face_cover, face_support_along,
    face_support_below,
};
use crate::entity::{EdgeKey, FaceKey, VertexKey};

/// **What is read**: an entity as it ends, a face with its edges and an
/// edge between its vertices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffsetOf {
    /// Every point of the body.
    Body,
    /// A face, and not its surface past its edges.
    Face(FaceKey),
    /// An edge.
    Edge(EdgeKey),
    /// A vertex.
    Vertex(VertexKey),
}

/// **One end of an entity's offsets**, in metres, bounded from both sides.
#[derive(Clone, Copy, Debug)]
pub struct OffsetEnd<T> {
    /// No more than it.
    pub below: T,
    /// No less than it.
    pub above: T,
}

/// **The least and the greatest offset** of an entity's points from a
/// plane, positive on the side its normal points to.
#[derive(Clone, Copy, Debug)]
pub struct Offsets<T> {
    /// The least.
    pub min: OffsetEnd<T>,
    /// The greatest.
    pub max: OffsetEnd<T>,
}

/// Why an entity's offsets were not read.
///
/// **[`EdgeUncovered`] is not on the façade's curated list, by decision**
/// (`scripts/payload-rung-sweep.py` names this rung; the disposition table
/// cites this paragraph as its home). None of its causes is the query's to
/// mend: a curve that is not certified, a carrier that bounds nothing and an
/// end that is no finite number are each a state of the body. A Rust caller
/// can match it, since `pncad` re-exports `topo` whole, and a Python caller
/// gets the refusal's variant and its sentence, which names the cause.
///
/// The falsifier is a Python caller that must tell those causes apart without
/// reading the sentence. When the façade carries the cause, delete this
/// paragraph and the disposition row with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OffsetUnread {
    /// The entity does not resolve in the body, or the body has no face.
    Unresolved,
    /// The region of a face, the one read or one of the body's, is not
    /// bounded.
    Face(FaceUncovered),
    /// The region the edge occupies is not bounded.
    Edge(EdgeUncovered),
}

impl core::fmt::Display for OffsetUnread {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unresolved => f.write_str("it names no point of the body"),
            Self::Face(why) => write!(f, "{why}"),
            Self::Edge(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for OffsetUnread {}

/// **The least and the greatest offset of `of`'s points from the plane
/// through `on` with the unit `normal`**, which are in the body's own
/// coordinates. Any point of the plane serves.
///
/// # Errors
///
/// [`OffsetUnread`].
///
/// # Panics
///
/// As [`face_cover`].
pub fn offsets<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    of: OffsetOf,
    (on, normal): (Point3<T>, UnitVec3<T>),
    band: Band,
) -> Result<Offsets<T>, OffsetUnread> {
    let up = normal.get();
    let [far, near] = match of {
        OffsetOf::Vertex(v) => {
            let at =
                crate::readback::vertex_point(body, v).map_err(|_| OffsetUnread::Unresolved)?;
            [up, -up].map(|e| exactly((at - on).dot(e)))
        }
        OffsetOf::Edge(e) => edge_reach(body, e, on, [up, -up], band)?,
        OffsetOf::Face(f) => face_reach(body, f, on, [up, -up], band)?,
        OffsetOf::Body => body
            .faces()
            .map(|(f, _)| face_reach(body, f, on, [up, -up], band))
            .reduce(|a, b| {
                let ([a0, a1], [b0, b1]) = (a?, b?);
                Ok([farther(a0, b0), farther(a1, b1)])
            })
            .ok_or(OffsetUnread::Unresolved)??,
    };
    Ok(Offsets {
        min: OffsetEnd {
            below: -near.above,
            above: -near.below,
        },
        max: far,
    })
}

/// A reach known to rounding.
fn exactly<T: Copy>(x: T) -> OffsetEnd<T> {
    OffsetEnd { below: x, above: x }
}

/// The reach of what is in either.
fn farther<T: geom_core::Real>(a: OffsetEnd<T>, b: OffsetEnd<T>) -> OffsetEnd<T> {
    OffsetEnd {
        below: a.below.max(b.below),
        above: a.above.max(b.above),
    }
}

/// The two bounds as an end's. Two roundings of one length may cross, and
/// an entity reaches no less than a point of it does.
///
/// # Panics
///
/// In a debug build, where they cross by a length that `band` calls
/// definite: rounding, and a vertex that stands off its curve by what its
/// certificate allows, are both within ε, so one of the bounds is no bound.
fn between<T: geom_core::Decide>(below: T, above: T, band: Band) -> OffsetEnd<T> {
    debug_assert!(
        !matches!(
            (below - above).sign_within(band),
            Ok(crossed) if crossed.sign == geom_core::Sign::Positive
        ),
        "an entity's point stands past the bound on it: {below:?} past {above:?}"
    );
    OffsetEnd {
        below,
        above: above.max(below),
    }
}

/// How far the edge reaches from `on` along each of `ways`.
fn edge_reach<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    on: Point3<T>,
    ways: [Vec3<T>; 2],
    band: Band,
) -> Result<[OffsetEnd<T>; 2], OffsetUnread> {
    let edge = body.edge(e).ok_or(OffsetUnread::Unresolved)?;
    // cover-reader: refuses — the edge's cover bounds its reach from above,
    // and a looser one leaves more undecided.
    let cover = edge_cover(body, e).map_err(OffsetUnread::Edge)?;
    Ok(ways.map(|way| {
        let above = cover.support_from(on, way);
        // cover-reader: namesake — a bound from below, at points of the edge
        let below = edge_support_below(body, edge, on, way);
        let Some(below) = below else {
            unreachable!("an edge with a cover has a certified curve")
        };
        between(below, above, band)
    }))
}

/// How far the face reaches from `on` along each of `ways`, unit.
fn face_reach<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    f: FaceKey,
    on: Point3<T>,
    ways: [Vec3<T>; 2],
    band: Band,
) -> Result<[OffsetEnd<T>; 2], OffsetUnread> {
    body.face(f).ok_or(OffsetUnread::Unresolved)?;
    // cover-reader: refuses — the face's cover bounds its reach from above,
    // and a looser one leaves more undecided.
    let cover = face_cover(body, f, band).map_err(OffsetUnread::Face)?;
    Ok(ways.map(|way| {
        let region = cover.support_from(on, way);
        // cover-reader: refuses — as the cover above.
        let above =
            face_support_along(body, f, on, way, band).map_or(region, |own| region.min(own));
        // cover-reader: namesake — a bound from below, at points of the face
        let below = face_support_below(body, f, on, way, band);
        between(below, above, band)
    }))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::test_support_fixtures::{
        bezier_lens_sheet, cone_cap_in, domed_cube, geometric_cube, oblique_rim_wall_in,
        seamless_cone_band, spiric_cap,
    };
    use geom_core::test_support::StandIn;
    use geom_core::{Interval, Margin, Sign, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The offsets of `of` from the plane through `on` square to `way`.
    fn read<T: geom_brep::ScalarLanes>(
        body: &Body<T>,
        of: OffsetOf,
        on: [f64; 3],
        way: [f64; 3],
    ) -> Result<Offsets<T>, OffsetUnread> {
        let [x, y, z] = on.map(T::from_f64);
        let [a, b, c] = way.map(T::from_f64);
        let normal = UnitVec3::new(Vec3::new(a, b, c), StandIn::Reading, band()).unwrap();
        offsets(body, of, (Point3::new(x, y, z), normal), band())
    }

    /// Both bounds of both ends are where they should be, by the band.
    fn holds<T: geom_brep::ScalarLanes>(got: &Offsets<T>, (min, max): (f64, f64), what: &str) {
        for (bound, want) in [
            (got.min.below, min),
            (got.min.above, min),
            (got.max.below, max),
            (got.max.above, max),
        ] {
            let off = Margin::of(bound - T::from_f64(want));
            let sign = geom_core::k_stats::decide(StandIn::Reading, off, band());
            assert_eq!(sign.ok(), Some(Sign::Zero), "{what}: {got:?}, not {want}");
        }
    }

    /// **A plain entity's two bounds are its own ends**, at both scalars and
    /// from any point of the plane: a cube's cell of each kind, and the
    /// cube.
    fn a_cubes_cells<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>() {
        let body = geometric_cube::<T>(Tol::witness()).body;
        let up = [0.0, 0.0, 1.0];
        let mut seen = [0; 3];
        let ends_of = |of| {
            let far = read(&body, of, [7.0, -3.0, 0.25], up).unwrap();
            let got = read(&body, of, [0.0, 0.0, 0.25], up).unwrap();
            for (a, b) in [(far.min, got.min), (far.max, got.max)] {
                let off = Margin::of(a.below - b.below);
                let sign = geom_core::k_stats::decide(StandIn::Reading, off, band());
                assert_eq!(sign.ok(), Some(Sign::Zero), "another point of the plane");
            }
            got
        };
        let kinds = [(-0.25, -0.25), (0.75, 0.75), (-0.25, 0.75)];
        for (f, _) in body.faces() {
            let got = ends_of(OffsetOf::Face(f));
            let on = |x: T, want: f64| {
                let off = Margin::of(x - T::from_f64(want));
                geom_core::k_stats::decide(StandIn::Reading, off, band()).ok() == Some(Sign::Zero)
            };
            let kind = kinds
                .iter()
                .position(|&(lo, hi)| on(got.min.below, lo) && on(got.max.above, hi))
                .expect("a floor, a top or a wall");
            holds(&got, kinds[kind], "a face");
            seen[kind] += 1;
        }
        assert_eq!(seen, [1, 1, 4], "floor, top, walls");
        holds(&ends_of(OffsetOf::Body), (-0.25, 0.75), "the cube");
        for (e, _) in body.edges() {
            let (a, b) = body.edge_vertices(e).unwrap();
            let ends = [a, b].map(|v| ends_of(OffsetOf::Vertex(v)));
            let got = ends_of(OffsetOf::Edge(e));
            let least = Margin::of(got.min.below - ends[0].min.below.min(ends[1].min.below));
            let most = Margin::of(got.max.above - ends[0].max.above.max(ends[1].max.above));
            for off in [least, most] {
                let sign = geom_core::k_stats::decide(StandIn::Reading, off, band());
                assert_eq!(sign.ok(), Some(Sign::Zero), "an edge ends at its vertices");
            }
        }
    }

    #[test]
    fn a_plain_entitys_bounds_are_its_own_ends() {
        a_cubes_cells::<f64>();
        a_cubes_cells::<Interval>();
    }

    /// **A cone's face is read to its apex where it holds it**, though its
    /// rim is its whole boundary, and never to an apex that it does not
    /// hold.
    #[test]
    fn a_cones_apex_is_read_where_the_face_holds_it() {
        let tol = Tol::witness();
        let up = [0.0, 0.0, 1.0];
        let (cap, wall) = cone_cap_in::<f64>(0.5, 1.0, tol);
        let got = read(&cap, OffsetOf::Face(wall), [0.0; 3], up).unwrap();
        holds(&got, (0.0, 1.0), "a cap");
        let (cap, wall) = cone_cap_in::<Interval>(0.5, 1.0, tol);
        let got = read(&cap, OffsetOf::Face(wall), [0.0; 3], up).unwrap();
        holds(&got, (0.0, 1.0), "a boxed cap");
        let (between, wall) = seamless_cone_band(0.5, 1.0, tol);
        let got = read(&between, OffsetOf::Face(wall), [0.0; 3], up).unwrap();
        holds(&got, (0.5, 1.0), "a band");
    }

    /// **An ellipse is read at its own extremes**, inside its span: a rim
    /// that a tilted plane cuts from the unit cylinder reaches `tan φ`
    /// either side of its centre along the axis, and `1` across it. Its one
    /// vertex stands at one of the first pair.
    fn an_ellipse<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>() {
        let phi = 0.5_f64;
        let (body, _, _) = oblique_rim_wall_in::<T>(phi);
        let (rim, _) = body.edges().next().unwrap();
        for (way, far) in [
            ([0.0, 0.0, 1.0], phi.tan()),
            ([1.0, 0.0, 0.0], 1.0),
            ([0.0, 1.0, 0.0], 1.0),
        ] {
            let got = read(&body, OffsetOf::Edge(rim), [0.0; 3], way).unwrap();
            holds(&got, (-far, far), "a rim");
        }
    }

    #[test]
    fn an_ellipse_is_read_at_its_own_extremes() {
        an_ellipse::<f64>();
        an_ellipse::<Interval>();
    }

    /// **Where the bounds do not close, the end lies between them**: a
    /// spiric and a spline edge against their own points, and a spline face
    /// whose crest is inside it, which stands `0.1` over its rim.
    #[test]
    fn a_loose_end_lies_between_its_bounds() {
        let tol = Tol::witness();
        let edges = |body: &Body<f64>| {
            for (e, _) in body.edges() {
                let curve = body.edge(e).unwrap().certified().unwrap();
                let (t0, t1) = curve.params();
                for way in [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [0.0, 0.6, 0.8]] {
                    let got = read(body, OffsetOf::Edge(e), [0.0; 3], way).unwrap();
                    let along = Vec3::new(way[0], way[1], way[2]);
                    let at = |i: u32| {
                        let t = t0 + (t1 - t0) * f64::from(i) / 4099.0;
                        (curve.carrier().eval(t) - Point3::origin()).dot(along)
                    };
                    let most = (0..=4099).map(at).fold(f64::NEG_INFINITY, f64::max);
                    let least = (0..=4099).map(at).fold(f64::INFINITY, f64::min);
                    // The densest sample is short of the end by its spacing's
                    // square.
                    let slack = 1e-6;
                    assert!(got.max.below <= most + slack && most <= got.max.above + slack);
                    assert!(got.min.below <= least + slack && least <= got.min.above + slack);
                }
            }
        };
        edges(&spiric_cap(2.0, 0.5, 0.3, (0.2, 2.0), tol).0);
        edges(&bezier_lens_sheet(0.7, 0.4, tol));

        let (body, top) = domed_cube();
        let got = read(&body, OffsetOf::Face(top), [0.0; 3], [0.0, 0.0, 1.0]).unwrap();
        assert!(
            got.max.below >= 1.0 && got.max.below <= 1.1 + 1e-12,
            "{got:?}"
        );
        assert!(got.max.above >= 1.1 - 1e-12, "{got:?}");
        assert!((got.min.below - 1.0).abs() < 1e-12 && (got.min.above - 1.0).abs() < 1e-12);
    }

    /// A key that names nothing of the body is no answer.
    #[test]
    fn a_stale_key_is_unresolved() {
        let body = geometric_cube::<f64>(Tol::witness()).body;
        for of in [
            OffsetOf::Face(FaceKey::default()),
            OffsetOf::Edge(EdgeKey::default()),
            OffsetOf::Vertex(VertexKey::default()),
        ] {
            let got = read(&body, of, [0.0; 3], [0.0, 0.0, 1.0]);
            assert_eq!(got.err(), Some(OffsetUnread::Unresolved), "{of:?}");
        }
    }

    /// Two bounds that cross by a rounding are one length, and by more they
    /// are no bounds of one.
    #[test]
    fn a_crossing_by_a_rounding_is_one_length() {
        let end = between(1.0 + 1e-15, 1.0, band());
        assert_eq!((end.below, end.above), (1.0 + 1e-15, 1.0 + 1e-15));
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        should_panic(expected = "stands past the bound on it")
    )]
    fn bounds_that_cross_by_a_definite_length_are_a_kernel_bug() {
        let far = 2.0 * band().escalate();
        let _ = between(1.0 + far, 1.0, band());
    }
}
