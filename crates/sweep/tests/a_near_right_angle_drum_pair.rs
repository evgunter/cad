//! **A drum pair a hair short of square reads its pierces' sector side
//! by the bound's departure.** The drum `cyl(0.5, 1.0)` against itself,
//! B turned about `x` by `π/2 − δ` and moved by `(0.3, 0.2, 0.1)`. A's
//! seam pierces B's wall twice, and at each pierce the section leaves
//! along A's sector bisector to within the miss: the bisector departs
//! B's tangent plane at a slope of about `0.92·δ`, while its curvature
//! charge `s²·R/4` is decided Zero. A bound with a curve behind it reads
//! its side where that curve goes past the pierce, by its departure
//! (`boolean::sectors::side_read`); a bound that reaches the charged
//! reading instead (`charged_read`) is refused on the charge's Zero.
//! Where the departure decides, both member orders of the union build at
//! the crossed cylinders' sliced volume (`common::crossed_cylinders`).
//!
//! - `δ = 1e-6`: the departure decides, and both orders build SOUND at
//!   every ε.
//! - `δ ≈ 2.68e-8`, the turn `1.5707963` the pose was filed at: its
//!   first-order rise (8.4e-9) is in the default band, and the departure
//!   decides, so both orders build SOUND there too, and at 1e-6 as well.
//!
//! Each union is read at the pinned resolution's ceiling on the two
//! drums' area, at a width that tells it from the bodies a sector side
//! read wrong would build (`differential::off_from_wrong`): one that
//! keeps or drops the wrong part of a drum, each a part of the pair
//! ([`drums`]). The nearest is the union less `A ∩ B`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::crossed_cylinders::{self as crossed, Cylinder, Op};
use crate::common::differential::off_from_wrong;
use crate::common::germ_pair::{cyl, spin};
use core::f64::consts::FRAC_PI_2;
use geom_core::{Affine3, Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The turn the pose was filed at: `π/2` cut to eight places, the miss
/// being the pose.
#[allow(clippy::approx_constant)]
const FILED_TURN: f64 = 1.5707963;

/// The two drums, B turned `turn` about `x` and moved.
struct Drums {
    a: AtRestBody<f64>,
    b: AtRestBody<f64>,
    /// The closed form of their union.
    union: f64,
    /// The volumes of the unions that a part kept or dropped wrongly
    /// makes: less `A ∩ B`, with it twice, less `A ∖ B`, and less `B ∖ A`.
    wrong: [f64; 4],
    /// The drums' surface area.
    area: f64,
}

fn drums(turn: f64) -> Drums {
    let tol = Tol::witness();
    let shift = Vec3::new(0.3, 0.2, 0.1);
    let b = spin(&cyl(0.5, 1.0), Vec3::unit_x(), turn);
    let b = topo::transform_rigid(
        &b,
        &geom_core::test_support::rigid(&Affine3::translation(shift), tol),
    )
    .unwrap();
    let a_form = Cylinder::upright(0.0, 0.0, 0.5, (-1.0, 1.0));
    let b_form = a_form
        .under(Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::unit_x(),
            turn,
        ))
        .under(Affine3::translation(shift));
    let of = |op| crossed::volume(a_form, b_form, op);
    let (union, common) = (of(Op::Union), of(Op::Intersect));
    Drums {
        a: finished("A", cyl(0.5, 1.0), tol),
        b: finished("B", b, tol),
        union,
        wrong: [
            union - common,
            union + common,
            union - of(Op::Subtract),
            of(Op::Subtract) + common,
        ],
        area: a_form.area() + b_form.area(),
    }
}

/// `A ∪ B` and `B ∪ A`, labelled.
type Unions = [(&'static str, Result<BooleanResult<f64>, BooleanError>); 2];

fn unions(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Unions {
    let tol = Tol::witness();
    [
        ("A ∪ B", topo::union(a, b, tol)),
        ("B ∪ A", topo::union(b, a, tol)),
    ]
}

/// Both orders build SOUND at the closed form.
fn sound(turn: f64) {
    let tol = Tol::witness();
    let pair = drums(turn);
    for (label, r) in unions(&pair.a, &pair.b) {
        let off = off_from_wrong(r, pair.union, tol, pair.area, &pair.wrong);
        assert!(off.is_none(), "turn {turn}, {label}: {off:?}");
    }
}

/// **A microradian short of square, the departure decides the bound's
/// side**, and both orders build SOUND at every ε.
#[test]
fn a_turn_a_microradian_short_of_square_builds_at_its_sliced_volume() {
    sound(FRAC_PI_2 - 1e-6);
}

/// **At the filed turn both orders build SOUND**: the bound's
/// first-order rise is in band, and its departure past the pierce
/// decides its side. At 1e-6 the rise is in the zero band, and the union
/// builds SOUND there too.
#[test]
fn the_filed_turn_builds_at_its_sliced_volume_at_the_default_band() {
    let eps = Tol::witness().eps();
    if test_utils::kernel_limit::at_row(eps, &[test_utils::least_eps()]) {
        println!(
            "SKIPPED at ε {eps:e} for its cost alone (878 s, probe 48283270613): both orders \
             build SOUND at the closed form there, and no other row stands in for it"
        );
        return;
    }
    sound(FILED_TURN);
}

/// **The union's one solid is embedded, in both orders**, asked of the
/// verdict door at the gate's budget. A's seam pierces B's wall in the
/// middle of the section, so the wall's part at the pierce is bounded by
/// two section splines at a straight angle, one shared with its partner
/// and one not, which it reads as one run on through the vertex
/// (`injective`'s `Reading::Run`). Red, `Uncertified` at the section
/// edge, where that corner is read by no run: the two faces are then
/// stuck together there. Not asked at the least ε, for its cost.
#[test]
fn the_unions_solid_is_embedded_where_a_seam_pierces_its_wall() {
    let tol = Tol::witness();
    if test_utils::kernel_limit::at_row(tol.eps(), &[test_utils::least_eps()]) {
        println!(
            "SKIPPED at ε {:e} for its cost alone (1,390 s for one order, on a loaded machine): \
             A ∪ B reads embedded there, and no other row stands in for it",
            tol.eps()
        );
        return;
    }
    let band = geom_core::Band::linear(tol).unwrap();
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let pair = drums(FRAC_PI_2 - 1e-6);
    for (label, r) in unions(&pair.a, &pair.b) {
        let r = r.unwrap_or_else(|e| panic!("{label}: builds, got {e:?}"));
        let body = &r.body().expect("a body").body;
        let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
        assert_eq!(solids.len(), 1, "{label}: one solid");
        let faces = body.faces_of_solid(solids[0]).expect("its faces");
        let report = topo::clearance::embedded(&body.geometric(), faces, band, budgets);
        assert!(
            matches!(report.verdict, topo::clearance::Embedding::Embedded),
            "{label}: embedded, got {:?} after {:?}",
            report.verdict,
            report.receipt
        );
    }
}
