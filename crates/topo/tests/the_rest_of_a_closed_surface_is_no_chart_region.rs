//! **On a closed surface one loop bounds two regions**, the patch that its
//! polygon in the chart is and the rest of the surface, and a face's sense
//! says which of them it is. The chart-region door reads the patch, and
//! refuses the rest by name: taken for its own hole, the rest shares nothing
//! with a face elsewhere and an area with a face inside the hole, and both
//! are the wrong way round.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, FaceSense};
use geom_core::{Band, Point3, Size, Tol, Vec3};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, ChartOverlap, ChartRegionError, FaceKey, chart_region_overlap};

const RADIUS: f64 = 0.5;

fn tol() -> Tol {
    Tol::witness()
}

/// A closed surface about z whose meridians are circles of `RADIUS` centred
/// `out` from the axis: a torus, or a sphere where `out` is nothing.
fn closed(out: f64) -> Surface<f64> {
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    if out == 0.0 {
        Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(RADIUS, tol()),
        }
    } else {
        Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(out, RADIUS, tol()),
        }
    }
}

/// An arc from `a` to `b`, on the circle turned over where it runs back.
fn arc(
    centre: Point3<f64>,
    axis: Vec3<f64>,
    radius: f64,
    x: Vec3<f64>,
    a: f64,
    b: f64,
) -> EdgeCurveSpec<f64> {
    let s = (b - a).signum();
    let circle = Curve3::circle(centre, axis * s, Size::fixture(radius), x);
    EdgeCurveSpec::arc_of_circle(circle, s * a, s * b).unwrap()
}

/// The surface cut along the chart rectangle `u × v`: the body, the patch
/// and the rest, both of `sense`.
fn cut(
    out: f64,
    (u0, u1): (f64, f64),
    (v0, v1): (f64, f64),
    sense: FaceSense,
) -> (Body<f64>, FaceKey, FaceKey) {
    let surface = closed(out);
    let at = |u: f64, v: f64| surface.eval(u, v);
    let row = |v: f64, a: f64, b: f64| {
        let centre = Point3::new(0.0, 0.0, RADIUS * v.sin());
        arc(
            centre,
            Vec3::unit_z(),
            out + RADIUS * v.cos(),
            Vec3::unit_x(),
            a,
            b,
        )
    };
    let column = |u: f64, a: f64, b: f64| {
        let r = Vec3::new(u.cos(), u.sin(), 0.0);
        arc(
            Point3::origin() + r * out,
            r.cross(Vec3::unit_z()),
            RADIUS,
            r,
            a,
            b,
        )
    };
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(u0, v0), sense).unwrap();
    let on = FaceSurface::New {
        surface: surface.clone(),
        sense,
    };
    body.set_face_surface(seed.face, on).unwrap();
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let e1 = body.mev(lone, at(u1, v0), row(v0, u0, u1), tol()).unwrap();
    let after = |he| MevSite::Fan { he1: he, he2: he };
    let e2 = body
        .mev(after(e1.he_minus), at(u1, v1), column(u1, v0, v1), tol())
        .unwrap();
    let e3 = body
        .mev(after(e2.he_minus), at(u0, v1), row(v1, u1, u0), tol())
        .unwrap();
    let chord = MefSite::Chords {
        he1: e3.he_minus,
        he2: e1.he_plus,
    };
    let e4 = body
        .mef(chord, column(u0, v1, v0), FaceSurface::Inherit, tol())
        .unwrap();
    topo::mint_pcurves(&mut body, tol()).unwrap();
    (body, seed.face, e4.face)
}

/// **The rest is refused against a face elsewhere, one inside its hole and
/// one across its edge**, in both orders, where the patch reads. With both
/// senses turned the two faces of a cut change places, so it is the sense
/// that is read and not the way a loop was built.
///
/// Red where the door takes a loop's polygon for its face: the rest reads
/// `Empty` elsewhere and `PositiveArea` inside. Red on the sphere alone
/// where only a chart that closes both ways is taken for closed.
#[test]
fn the_rest_round_a_patch_is_refused_and_the_patch_reads() {
    let band = Band::linear(tol()).unwrap();
    let hole = ((0.4, 1.6), (0.2, 1.1));
    let others = [
        ("elsewhere", ((2.4, 3.2), (0.3, 0.9)), ChartOverlap::Empty),
        (
            "inside",
            ((0.7, 1.2), (0.5, 0.8)),
            ChartOverlap::PositiveArea,
        ),
        (
            "across",
            ((1.1, 2.1), (0.5, 0.8)),
            ChartOverlap::PositiveArea,
        ),
    ];
    for (name, out) in [("torus", 2.0), ("sphere", 0.0)] {
        for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
            let turned = |(body, a, b): (Body<f64>, FaceKey, FaceKey)| match sense {
                FaceSense::ALONG => (body, a, b),
                _ => (body, b, a),
            };
            let (a, patch, rest) = turned(cut(out, hole.0, hole.1, sense));
            for (pose, (u, v), want) in others {
                let (b, other, round) = turned(cut(out, u, v, sense));
                let what = format!("{name}, {sense:?}, {pose}");
                let both = |x: (&Body<f64>, FaceKey), y: (&Body<f64>, FaceKey)| {
                    let read = chart_region_overlap(x.0, x.1, y.0, y.1, band);
                    assert_eq!(
                        read,
                        chart_region_overlap(y.0, y.1, x.0, x.1, band),
                        "{what}"
                    );
                    read
                };
                assert_eq!(both((&a, patch), (&b, other)), Ok(want), "{what}");
                for y in [other, round] {
                    let read = both((&a, rest), (&b, y));
                    assert!(
                        matches!(read, Err(ChartRegionError::RestOfSurface { .. })),
                        "{what}: {read:?}"
                    );
                }
            }
        }
    }
}
