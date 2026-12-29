//! **An arc's leaning wall where its form changes, beside another arc's**:
//! arcs that meet smoothly with no line between them, so that a circular
//! wall joins an elliptic one along a strut, and a lean boxed about zero.
//!
//! `an_arc_extrudes_along_any_lean` holds one arc's wall beside a line's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::sym::with_session;
use geom_core::{Decide, Interval, ParamSymbol, Point2, Sym, SymBudget, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::{Extrusion, extrude};
use topo::test_support::volume_at;
use topo::{AtRestPolicy, ContactRecords};

/// `tan(π/8)`, a quarter turn's bulge.
const QUARTER: f64 = core::f64::consts::SQRT_2 - 1.0;

/// An oval of four quarter turns, of radii 2 and 0.5, each tangent to the
/// next: its vertices with the bulge that leaves each, and its area.
fn oval() -> ([(f64, f64, f64); 4], f64) {
    let (big, small) = (2.0_f64, 0.5_f64);
    let half = 0.5_f64.sqrt();
    // The small arcs' centres stand `off` along x, the big ones' along y.
    let off = (big - small) * half;
    let (x, y) = (off + small * half, small * half);
    let segment = |r: f64| 0.5 * r * r * (core::f64::consts::FRAC_PI_2 - 1.0);
    (
        [
            (x, -y, QUARTER),
            (x, y, QUARTER),
            (-x, y, QUARTER),
            (-x, -y, QUARTER),
        ],
        4.0 * x * y + 2.0 * (segment(big) + segment(small)),
    )
}

/// **A circular wall and an elliptic one meet smoothly**: through the leans
/// where the big arc's wall is elliptic and the small one's circular, the
/// oval builds, holds its base by its height and has a clean census, on
/// either side of the plane.
#[test]
fn an_oval_builds_where_its_two_radii_take_two_forms() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let (corners, area) = oval();
    let outline = bulge_loop(corners.map(|(x, y, b)| (Point2::new(x, y), b)).to_vec());
    let profile = Profile::new(SketchPlane::xy(), vec![outline])
        .validate(tol)
        .unwrap();
    let mut mixed = 0;
    for i in 1..=12_u8 {
        // From half the big arc's switch to one and a half times the small's.
        let lean = 0.125 * eps * f64::from(i);
        let (c, s, rise) =
            [(1.0, 0.0, 1.5), (0.6, 0.8, -1.5), (0.0, -1.0, 0.4)][usize::from(i % 3)];
        let what = format!("leaned {lean:e} toward ({c}, {s}), rise {rise}");
        let v = Vec3::new(lean * c * rise, lean * s * rise, rise);
        let built =
            extrude(&profile, Extrusion::Vector(v), tol).unwrap_or_else(|e| panic!("{what}: {e}"));
        let round = built
            .walls
            .iter()
            .flatten()
            .filter(|w| {
                let wall = built.body.face_surface(w.face).unwrap();
                matches!(wall, geom::Surface::Cylinder { .. })
            })
            .count();
        mixed += usize::from(round == 2);
        let got = volume_at(&what, &built.body, tol, eps);
        let want = area * rise.abs();
        assert!(
            (got.volume - want).abs() <= got.volume_pad + eps * eps + 1e-13 + 1e-3 * eps,
            "{what}: volume {} against {want}",
            got.volume
        );
        topo::validate_pseudomanifold(&built.body, &ContactRecords::default(), tol)
            .unwrap_or_else(|e| panic!("{what}: the census: {e:?}"));
    }
    assert!(mixed > 4, "leans at which the two radii part: {mixed}");
}

/// A round post of radius 1 cm, 6 cm high, along `(slide, 0, 0.06)`.
fn post_builds<T: Decide + AtRestPolicy>(what: &str, slide: T) {
    let lit = T::from_f64;
    let circle = bulge_loop(vec![
        (Point2::new(lit(-0.01), lit(0.0)), lit(1.0)),
        (Point2::new(lit(0.01), lit(0.0)), lit(1.0)),
    ]);
    let tol = Tol::witness();
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![circle])
        .validate(tol)
        .unwrap();
    let v = Vec3::new(slide, lit(0.0), lit(0.06));
    let built =
        extrude(&profile, Extrusion::Vector(v), tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    for wall in built.walls.iter().flatten() {
        let wall = built.body.face_surface(wall.face).unwrap();
        assert!(matches!(wall, geom::Surface::Cylinder { .. }), "{what}");
    }
}

/// **A round post whose slide is boxed about zero builds**, bare and
/// symbolic, where the whole box is inside the circular form.
///
/// Mutant: the lean squared as a product, which over a box about zero reads
/// below zero, so that its root is poison and neither form is read.
#[test]
fn a_round_post_builds_over_a_slide_boxed_about_zero() {
    for part in [1e-6, 1e-4, 1e-2, 0.1] {
        let width = part * Tol::witness().eps();
        let slide = Interval::from_bounds(-width, width);
        post_builds(&format!("a slide of 0 ± {width:e}"), slide);
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        with_session(budget, || {
            let slide = Sym::param(ParamSymbol::new(0x0a5), slide);
            post_builds(&format!("a symbol's slide of 0 ± {width:e}"), slide);
        });
    }
}
