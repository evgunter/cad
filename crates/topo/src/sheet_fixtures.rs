//! **One face, open or bounded by a chain of edges**: the sheet a row reads
//! a carrier's trim on, for the rows of the Boolean and of the crate root.
// census-origin: crates/topo/src/boolean/section_cert_rows.rs (four builders, moved whole)

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::{Point3, Tol, Vec3};

use crate::body::Body;
use crate::construction::{MefSite, MevSite};
use crate::entity::FaceKey;
use crate::euler::FaceSurface;

fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

fn plane(origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    let normal = normal.normalize();
    Surface::Plane {
        frame: geom::Frame::new(origin, normal, normal.orthonormal_basis().0),
    }
}

fn torus(center: Point3<f64>, major: f64, minor: f64) -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(major, minor, Tol::witness()),
    }
}

/// **One face of `surface`, bounded by a chain of `n` edges grown by
/// `mev` from `start` and closed back to it by `mef`.** `step(body,
/// key, i)` is the `i`-th edge: its end point, and its spec (`None` for
/// a straight edge). `close(body, key, end)` is the closing edge, which
/// runs from `start` to the chain's last vertex `end`, as `mef` states
/// it. The face returned is the region the chain bounds, its sense
/// `true` with the loop that agrees with it
/// ([`crate::test_support_fixtures::set_sheet_sense`]).
pub(crate) fn chain_sheet(
    surface: Surface<f64>,
    start: Point3<f64>,
    n: usize,
    mut step: impl FnMut(
        &mut Body<f64>,
        crate::geometry::SurfaceKey,
        usize,
    ) -> (Point3<f64>, Option<EdgeCurveSpec<f64>>),
    close: impl FnOnce(&mut Body<f64>, crate::geometry::SurfaceKey, Point3<f64>) -> EdgeCurveSpec<f64>,
) -> (Body<f64>, FaceKey) {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(start, geom_brep::FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let mut edges: Vec<crate::construction::MevCreated> = Vec::new();
    for i in 0..n {
        let site = match edges.last() {
            None => MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Some(e) => MevSite::Fan {
                he1: e.he_minus,
                he2: e.he_minus,
            },
        };
        let (to, spec) = step(&mut body, key, i);
        edges.push(match spec {
            None => body.mev_line(site, to, tol).unwrap(),
            Some(spec) => body.mev(site, to, spec, tol).unwrap(),
        });
    }
    let (first, last) = (edges[0], edges[edges.len() - 1]);
    let end = crate::readback::vertex_point(&body, last.vertex).unwrap();
    let spec = close(&mut body, key, end);
    let face = body
        .mef(
            MefSite::Chords {
                he1: first.he_plus,
                he2: last.he_minus,
            },
            spec,
            FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap()
        .face;
    crate::test_support_fixtures::set_sheet_sense(
        &mut body,
        face,
        geom_brep::FaceSense::ALONG,
        tol,
    );
    (body, face)
}

/// The point at chart `(u, t)` on the ring torus `(R, r)` about `z`:
/// major angle `u` from `x`, minor angle `t` from the outer equator
/// towards `+z`.
pub(crate) fn torus_at((major, minor): (f64, f64), (u, t): (f64, f64)) -> Point3<f64> {
    let rho = major + minor * t.cos();
    p(rho * u.cos(), rho * u.sin(), minor * t.sin())
}

/// The iso arc of the ring torus `(R, r)` from chart point `a` to chart
/// point `b`, which share a coordinate: a parallel (a horizontal
/// section) when they share `t`, a meridian (an axial section) when they
/// share `u`. Either runs forward from `a` on the carrier whose `u_ref`
/// points at `a`.
pub(crate) fn torus_iso(
    body: &mut Body<f64>,
    torus: crate::geometry::SurfaceKey,
    (major, minor): (f64, f64),
    a: (f64, f64),
    b: (f64, f64),
) -> EdgeCurveSpec<f64> {
    let mid = (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1));
    let (center, axis, radius, u_ref, sweep, cut) = if a.1 == b.1 {
        let h = minor * a.1.sin();
        let axis = if b.0 > a.0 {
            Vec3::unit_z()
        } else {
            -Vec3::unit_z()
        };
        (
            p(0.0, 0.0, h),
            axis,
            major + minor * a.1.cos(),
            v(a.0.cos(), a.0.sin(), 0.0),
            (b.0 - a.0).abs(),
            plane(p(0.0, 0.0, h), Vec3::unit_z()),
        )
    } else {
        assert_eq!(a.0, b.0, "an iso arc shares a coordinate");
        let r_hat = v(a.0.cos(), a.0.sin(), 0.0);
        let n = r_hat.cross(Vec3::unit_z());
        (
            p(0.0, 0.0, 0.0) + r_hat * major,
            if b.1 > a.1 { n } else { -n },
            minor,
            r_hat * a.1.cos() + Vec3::unit_z() * a.1.sin(),
            (b.1 - a.1).abs(),
            plane(p(0.0, 0.0, 0.0), n),
        )
    };
    let cut = body.add_surface(cut);
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(torus, cut),
            selector: geom_brep::CurveSelector::Witness(torus_at((major, minor), mid)),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::Circle(geom::Circle::new(
            geom::Frame::new(center, axis, u_ref),
            geom_core::Size::fixture(radius),
        ))),
        param_start: 0.0,
        param_end: sweep,
    }
}

/// **One face of the ring torus `(R, r)` bounded by iso arcs through
/// the chart corners**, in order ([`chain_sheet`]): the torus face a
/// boolean mints where parallels and meridians cut the tube.
pub(crate) fn torus_sheet(ring: (f64, f64), corners: &[(f64, f64)]) -> (Body<f64>, FaceKey) {
    chain_sheet(
        torus(p(0.0, 0.0, 0.0), ring.0, ring.1),
        torus_at(ring, corners[0]),
        corners.len() - 1,
        |body, key, i| {
            let spec = torus_iso(body, key, ring, corners[i], corners[i + 1]);
            (torus_at(ring, corners[i + 1]), Some(spec))
        },
        |body, key, _| torus_iso(body, key, ring, corners[0], corners[corners.len() - 1]),
    )
}
