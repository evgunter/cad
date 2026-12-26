//! **A vertex piercing a lofted lens's NURBS wall**: the shape of the
//! lily's leaf grown out of its stem (the tour's lily wall 8), at a
//! scale the per-PR gate runs.
//!
//! The blade is a straight loft of one lens section, so its ridge wall
//! is a NURBS face minted at rest. A pyramid's apex sits on the ridge
//! at the wall's mid chart point; its base stands across the wall a
//! little way along the blade, so two of the apex's edges dip into the
//! blade and two rise out of it: the apex pierces the wall. The
//! vertex-on-face pass mints the pierce's ring in the complete wall
//! (`Body::ring_vertex`), and every operation builds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::loft_body;
use topo::FaceKey;

/// The lens on chord `width`, rising `ridge` above it and dropping
/// `keel` below.
fn lens([width, ridge, keel]: [f64; 3]) -> Vec<ProfileLoop<f64>> {
    let half = 0.5 * width;
    vec![bulge_loop(vec![
        (Point2::new(half, 0.0), -ridge / half),
        (Point2::new(-half, 0.0), -keel / half),
    ])]
}

/// The lens lofted straight along `+x` from the origin to `x = 1`.
fn blade(tol: Tol) -> topo::AtRestBody<f64> {
    let band = Band::linear(tol).unwrap();
    let mut sections = Vec::new();
    let mut places = Vec::new();
    for k in 0..3 {
        let p = Point3::new(0.5 * f64::from(k), 0.0, 0.0);
        sections.push(lens([0.4, 0.1, 0.08]));
        places.push(SketchPlane::from_frame(
            RigidMotion::gram_schmidt(
                p,
                Vec3::unit_y(),
                Vec3::unit_z(),
                geom_core::test_support::StandIn::Reading,
                band,
            )
            .unwrap(),
        ));
    }
    let lofted = loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 2, tol)
        .unwrap()
        .body;
    topo::test_support::finished("a lens blade", lofted, tol)
}

/// The blade's upper NURBS wall and its point at the middle of its knot
/// domain.
fn ridge(b: &topo::Body<f64>) -> (FaceKey, Point3<f64>) {
    b.faces()
        .filter_map(|(f, _)| match b.face_surface(f) {
            Ok(geom::Surface::Nurbs(n)) => {
                let (u0, u1) = n.knot_values_u().domain();
                let (v0, v1) = n.knot_values_v().domain();
                Some((f, n.eval(0.5 * (u0 + u1), 0.5 * (v0 + v1))))
            }
            _ => None,
        })
        .max_by(|(_, p), (_, q)| p.z.total_cmp(&q.z))
        .expect("the lens has NURBS walls")
}

/// The area between a chord `width` long and the arc that rises `rise`
/// over it.
fn segment(width: f64, rise: f64) -> f64 {
    let half = 0.5 * width;
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let turn = 4.0 * (rise / half).atan();
    0.5 * radius * radius * (turn - turn.sin())
}

/// **The pierce's ring is minted in the complete wall in either operand
/// order, and every operation builds with its volume.** The join reads
/// the carried section of the pyramid's planar face and the wall, and
/// each chord it cuts from it certifies at rest on the wall's own image
/// of it. The chords close a ring on the wall, which the join winds; the
/// inside/outside test crosses the wall; and the union's framed wall and
/// the common part's island are read by the trimmed volume lane: together
/// they hold the two operands, whose volumes are closed forms, within the
/// half-widths stated with them.
///
/// Red against: a chord's at-rest certificate missing the lane's own
/// image of it (`Join(Euler(DescriptionUncertified { PlaneNurbs }))`);
/// and a volume lane that reads no ring on a spline wall.
#[test]
fn a_vertex_piercing_a_lens_wall_builds_every_operation() {
    let tol = Tol::witness();
    let b = blade(tol);
    let (_, p) = ridge(&b);
    assert!(
        p.z > 0.05,
        "the ridge wall's middle stands above the chord: {p:?}"
    );
    // Counterclockwise seen from the apex, at `−x` of the base.
    let base = [
        [p.x + 0.15, p.y - 0.06, p.z + 0.15],
        [p.x + 0.15, p.y + 0.06, p.z + 0.15],
        [p.x + 0.15, p.y + 0.06, p.z - 0.05],
        [p.x + 0.15, p.y - 0.06, p.z - 0.05],
    ];
    let pose = topo::test_support::meeting::Pose::rest();
    let pyr =
        topo::test_support::meeting::posed_pyramid_at::<f64>(&base, [p.x, p.y, p.z], &pose, tol);
    let volume = |what: &str, run: Result<topo::BooleanResult<f64>, topo::BooleanError>| {
        let run = run.unwrap_or_else(|e| panic!("{what} builds: {e:?}"));
        let body = &run.body().expect("a body").body;
        assert_eq!(
            topo::validate_geometric(body, tol),
            Ok(()),
            "{what}: tier 3"
        );
        let got = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
            .expect("the body measures")
            .met()
            .expect("the measure settles");
        (got.volume, got.volume_pad)
    };
    let joined = volume("pyr ∪ blade", topo::union(&pyr, &b, tol));
    let swapped = volume("blade ∪ pyr", topo::union(&b, &pyr, tol));
    let common = volume("blade ∩ pyr", topo::intersect(&b, &pyr, tol));
    let less = volume("blade ∖ pyr", topo::subtract(&b, &pyr, tol));
    let blade = segment(0.4, 0.1) + segment(0.4, 0.08);
    let pyramid = 0.12 * 0.2 * 0.15 / 3.0;
    // Each sum against its closed form, within the half-widths stated.
    let holds = |parts: [(f64, f64); 2], want: f64| {
        let [(x, dx), (y, dy)] = parts;
        (x + y - want).abs() <= dx + dy + 1e-14
    };
    assert!(
        common.0 > 1e-5
            && holds([joined, common], blade + pyramid)
            && holds([swapped, common], blade + pyramid)
            && holds([less, common], blade),
        "∪ {joined:?} and {swapped:?}, ∩ {common:?}, ∖ {less:?} against {blade} and {pyramid}"
    );
    eprintln!(
        "∪ {joined:?} and {swapped:?}, ∩ {common:?}, ∖ {less:?} against {blade} and {pyramid}"
    );
}
