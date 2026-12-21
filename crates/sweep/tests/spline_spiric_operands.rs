//! **Spline and spiric operand edges reach the Boolean, and none builds
//! wrong.** No gate refuses an operand for its edge carriers: each lane
//! that reads one refuses a kind it has no row for at its own site,
//! naming the edge and the face. This census runs every population
//! carrying such edges through every op, against bricks in several
//! placements, in both operand orders, and holds each outcome to an
//! oracle:
//!
//! - an `Ok` carries the volume the oracle gives: the closed form in
//!   `V(O)` and `V(B)` where the placement has one, and otherwise
//!   inclusion–exclusion, every op that builds implying one shared
//!   `V(O ∩ B)`. `V(O)` is the operand's closed form where it has one
//!   (its measure holds it), and otherwise its measure. Every body is
//!   measured at `op_census::resolution`, its bracket held within the band, and
//!   each reading is held to its oracle within the band beyond the
//!   brackets on both sides;
//! - a placement marked to build builds every op;
//! - an `Err` is a typed refusal, never a kernel invariant, and a
//!   refusal naming a face names one of the operand its site says owns
//!   it, of the kind it states. The bricks are
//!   [`topo::test_support::brick_with_fresh_keys`], whose face keys no
//!   population shares (checked), so a face key read in the wrong body
//!   resolves nowhere.
//!
//! The populations:
//!
//! - the loft prism (`sweep::test_support::loft_prism`): four NURBS
//!   walls, two planar caps, NURBS seams, `V = 9 m³` exactly;
//! - the lofted cylinder (`lofted_cylinder`): rational NURBS walls and
//!   seams, `V = π·h`.
//!
//!   The loft prism builds every op against a brick far off and a brick
//!   around it; the lofted cylinder builds them but for the far brick's
//!   union and the brick around it less the cylinder, which refuse at its
//!   own rims (`the_lofted_cylinders_unions_refuse_at_its_own_rims`).
//!   Its spline edges are boxed by their control nets and cross no face
//!   of the brick, its NURBS faces' boxes meet none of the brick's, and
//!   each vertex of the brick stands past every face of it, so the
//!   containment fallback reads each side. A brick inside it, or cutting
//!   it, refuses typed at a later site;
//! - the vessel's cavity (`common::torus_walls::vessel_cavity`), a
//!   quarter of the revolved vessel about `ŷ`: a neck cylinder under a
//!   mouth plane, a torus band whose two rims on the quarter's cut
//!   planes are spirics, a lower cylinder and a base. Its volume is an
//!   elliptic integral, so it has no closed form to hold its measure to;
//!   inclusion–exclusion holds every cut: a poke through the neck
//!   wall, a peg through the mouth, a brick inside, each away from the
//!   spirics, all build; a poke into the torus band refuses typed
//!   (`a_poke_into_the_cavitys_torus_band_refuses_typed`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use topo::AtRestBody;

use crate::common::op_census::{
    COARSE, ONE_OP, PARTS, Rows, Run, Stops, Unmeasured, assert_one_meet, at_1e_12, band,
    kernel_invariant, measure, names_its_own_face, result_volume, runs,
};
use crate::common::torus_walls::vessel_cavity;
use sweep::test_support::{finished, loft_prism, lofted_cylinder};
use topo::test_support::brick_with_fresh_keys;

type Box3 = ((f64, f64), (f64, f64), (f64, f64));

/// What an `Ok` is held to.
#[derive(Clone, Copy)]
enum Oracle {
    /// `V(O ∪ B)`, `V(O ∩ B)`, `V(O ∖ B)`, `V(B ∖ O)` from `V(O)` and
    /// `V(B)`.
    Known(fn(f64, f64) -> [f64; 4]),
    /// Inclusion–exclusion: each op that builds implies `V(O ∩ B)`, and
    /// they agree, inside `[0, min(V(O), V(B))]`.
    Cut,
}

/// A brick's placement, its oracle, and whether every op must build.
struct Placement {
    name: &'static str,
    brick: Box3,
    oracle: Oracle,
    builds: bool,
}

fn volume_of_box(((x0, x1), (y0, y1), (z0, z1)): Box3) -> f64 {
    (x1 - x0) * (y1 - y0) * (z1 - z0)
}

/// `brick` disjoint from the operand.
fn far(brick: Box3, builds: bool) -> Placement {
    let of: fn(f64, f64) -> [f64; 4] = |v, b| [v + b, 0.0, v, b];
    Placement {
        name: "far",
        brick,
        oracle: Oracle::Known(of),
        builds,
    }
}

/// `brick` enclosing it.
fn around(brick: Box3, builds: bool) -> Placement {
    let of: fn(f64, f64) -> [f64; 4] = |v, b| [b, v, 0.0, b - v];
    Placement {
        name: "around",
        brick,
        oracle: Oracle::Known(of),
        builds,
    }
}

/// `brick` within it.
fn inside(brick: Box3, builds: bool) -> Placement {
    let of: fn(f64, f64) -> [f64; 4] = |v, b| [v, b, v - b, 0.0];
    Placement {
        name: "inside",
        brick,
        oracle: Oracle::Known(of),
        builds,
    }
}

fn cut(name: &'static str, brick: Box3, builds: bool) -> Placement {
    Placement {
        name,
        brick,
        oracle: Oracle::Cut,
        builds,
    }
}

/// Runs the four ops in both orders against each placement `rows` runs
/// ([`Rows::ops_of`] of `"{name} / {placement}"`) and holds each outcome
/// to its oracle; returns the census lines. `V(O)` is the operand's
/// closed form where it has one, which its measure holds, and otherwise
/// its measure. `operand` builds the operand, and runs only where the
/// row runs a placement.
fn census(
    name: &str,
    operand: impl FnOnce() -> AtRestBody<f64>,
    closed_form: Option<f64>,
    placements: &[Placement],
    (pins, rows): (&Unmeasured, &Rows),
) -> Vec<String> {
    let case = |p: &Placement| format!("{name} / {}", p.name);
    if placements.iter().all(|p| rows.ops_of(&case(p)).is_empty()) {
        return Vec::new();
    }
    // Built here, after the row is known to run one of its placements.
    let operand = &operand();
    let tol = Tol::witness();
    let (measured, measured_pad) = measure(&format!("{name}: the operand"), operand);
    // `V(O)` and its bracket's half-width.
    let (v, v_pad) = match closed_form {
        Some(want) => {
            topo::test_support::assert_volume_near(
                &format!("{name}: the operand against its closed form"),
                measured,
                measured_pad,
                want,
                band(want),
            );
            (want, 0.0)
        }
        None => (measured, measured_pad),
    };
    let mut lines = Vec::new();
    for p in placements {
        let ops = rows.ops_of(&case(p));
        if ops.is_empty() {
            continue;
        }
        let (x, y, z) = p.brick;
        let brick = finished("the brick", brick_with_fresh_keys::<f64>(x, y, z, tol), tol);
        assert!(
            brick.faces().all(|(f, _)| operand.get_face(f).is_none()),
            "{name} / {}: the brick's face keys are disjoint from the operand's",
            p.name
        );
        let vb = volume_of_box(p.brick);
        let mut implied = Vec::new();
        for Run {
            op,
            pair,
            keep,
            got,
        } in runs(operand, &brick, ops)
        {
            let line = format!("{name} / {} / {op}: ", p.name);
            match got {
                Err(e) => {
                    assert!(
                        !kernel_invariant(&e),
                        "{line}a kernel invariant, not a refusal: {e:?}"
                    );
                    assert!(!p.builds, "{line}must build, refuses {e:?}");
                    if let Err(why) = names_its_own_face(&e, pair) {
                        panic!("{line}the refusal misnames its subject ({why}): {e:?}");
                    }
                    lines.push(format!("{line}refuses {e:?}"));
                }
                Ok(result) => {
                    let Some((got, got_pad)) =
                        result_volume(&format!("{line}the result"), &result, pins)
                    else {
                        lines.push(format!("{line}builds, not measured to its band at this ε"));
                        continue;
                    };
                    match p.oracle {
                        Oracle::Known(of) => {
                            let want = of(v, vb)[keep.slot()];
                            topo::test_support::assert_volume_near(
                                &format!("{line}against the closed form"),
                                got,
                                got_pad + v_pad,
                                want,
                                band(want),
                            );
                        }
                        // `V(O)` enters every op's implied `V(O ∩ B)` alike,
                        // so their agreement reads only the results' brackets.
                        Oracle::Cut => implied.push((op, keep.meet(v, vb, got), got_pad)),
                    }
                    lines.push(format!("{line}builds V = {got}"));
                }
            }
        }
        assert_one_meet(&format!("{name} / {}", p.name), &implied, v, v_pad, vb);
    }
    lines
}

fn loft_prism_census(pins: (&Unmeasured, &Rows)) -> Vec<String> {
    // The prism's box is `[−1.375, 1.375] × [−1, 1] × [0, 2]`; its
    // section at `z ∈ [0.5, 1.5]` holds `[−1, 1]²`.
    let tol = Tol::witness();
    census(
        "loft prism",
        || finished("the loft prism", loft_prism(tol), tol),
        Some(9.0),
        &[
            far(((5.0, 6.0), (5.0, 6.0), (5.0, 6.0)), true),
            around(((-3.0, 3.0), (-3.0, 3.0), (-1.0, 3.0)), true),
            inside(((-0.5, 0.5), (-0.5, 0.5), (0.5, 1.5)), false),
            cut(
                "slab through the walls",
                ((-3.0, 3.0), (-0.25, 0.25), (0.75, 1.25)),
                false,
            ),
            cut(
                "peg through the top cap",
                ((-0.25, 0.25), (-0.25, 0.25), (1.75, 2.5)),
                false,
            ),
        ],
        pins,
    )
}

fn lofted_cylinder_census(pins: (&Unmeasured, &Rows)) -> Vec<String> {
    // The unit-radius lofted cylinder, `z ∈ [0, 2]`.
    let tol = Tol::witness();
    let v = core::f64::consts::PI * 2.0;
    census(
        "lofted cylinder",
        || finished("the lofted cylinder", lofted_cylinder(2.0, tol), tol),
        Some(v),
        &[
            far(((5.0, 6.0), (5.0, 6.0), (5.0, 6.0)), true),
            around(((-2.0, 2.0), (-2.0, 2.0), (-1.0, 3.0)), true),
            inside(((-0.5, 0.5), (-0.5, 0.5), (0.5, 1.5)), false),
            cut(
                "slab through the wall",
                ((-2.0, 2.0), (-0.25, 0.25), (0.75, 1.25)),
                false,
            ),
        ],
        pins,
    )
}

/// The cavity, at rest.
fn cavity() -> AtRestBody<f64> {
    let (_, cavity) = vessel_cavity(1.0 / 128.0);
    topo::finish(topo::Built::of(cavity), Tol::witness())
        .expect("the cavity passes the at-rest gate")
}

/// The cavity's placements, in its own frame: the quarter `x ≥ 1/128`,
/// `z ≤ −1/128` of the vessel about `ŷ`, `y ∈ [1/128, 0.3672]`; the neck
/// cylinder of radius 0.1016 over `y ∈ [0.1797, 0.3672]` under the mouth
/// plane `y = 0.3672`; the torus band (centre `y = 0.125`, radii 0.0938
/// and 0.0703) over `y ∈ [0.0703, 0.1797]`, whose rims on the cut planes
/// are the two spirics. Every cut stands clear of the band.
fn cavity_census(pins: (&Unmeasured, &Rows)) -> Vec<String> {
    census(
        "vessel cavity",
        cavity,
        None,
        &[
            far(((5.0, 6.0), (5.0, 6.0), (5.0, 6.0)), true),
            around(((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0)), true),
            inside(((0.03, 0.05), (0.25, 0.30), (-0.05, -0.03)), true),
            cut(
                "poke through the neck wall",
                ((0.08, 0.2), (0.25, 0.30), (-0.05, -0.03)),
                true,
            ),
            cut(
                "peg through the mouth",
                ((0.03, 0.05), (0.33, 0.40), (-0.05, -0.03)),
                true,
            ),
        ],
        pins,
    )
}

/// **The results this census builds and cannot measure to its band**
/// ([`Unmeasured`]): the slab through the lofted cylinder's wall, less the
/// cylinder (`B∖O`), at the 1e-6 row, where ε is the finest resolution
/// the row measures to. It reads within its own bracket of its oracle
/// (± 1.6e-6 against a band of 1e-6). The other five results of the case
/// measure within their band there (± 2.8e-6 against 6.8e-6 for the
/// union, ± 9.8e-7 against 1e-6 for the meet), and are held to it
/// ([`Stops::InBand`]).
const UNMEASURED: &[(&str, &[f64], Stops)] = &[
    (
        "lofted cylinder / slab through the wall / O∪B",
        COARSE,
        Stops::InBand,
    ),
    (
        "lofted cylinder / slab through the wall / B∪O",
        COARSE,
        Stops::InBand,
    ),
    (
        "lofted cylinder / slab through the wall / O∖B",
        COARSE,
        Stops::InBand,
    ),
    (
        "lofted cylinder / slab through the wall / O∩B",
        COARSE,
        Stops::InBand,
    ),
    (
        "lofted cylinder / slab through the wall / B∩O",
        COARSE,
        Stops::InBand,
    ),
    (
        "lofted cylinder / slab through the wall / B∖O",
        COARSE,
        Stops::Wide,
    ),
];

/// The census's dearest case, run as [`PARTS`] in rows of its own: the
/// lofted cylinder's results that keep its trimmed spline wall, measured
/// to the resolution, cost minutes each.
const DEAREST: &str = "lofted cylinder / slab through the wall";

/// The census's cases and ops that `rows` runs ([`Rows`]), with the pins
/// of those cases all read.
fn all_three(rows: &Rows) {
    let pins = Unmeasured::new(UNMEASURED);
    let mut lines = loft_prism_census((&pins, rows));
    lines.extend(lofted_cylinder_census((&pins, rows)));
    lines.extend(cavity_census((&pins, rows)));
    pins.all_read_of(rows);
    for line in &lines {
        println!("{line}");
    }
}

/// The cases that run one op per row at ε 1e-12 ([`at_1e_12`]), where
/// one op of theirs alone takes many minutes: [`DEAREST`], and the loft
/// prism's slab, whose ops build or refuse in seconds at the default ε
/// and take five to eight minutes each at 1e-12
/// (`work/sectarms/the-lofted-cylinders-cut-booleans-take-minutes-each-at-eps-1e-12.md`).
const DEAR_AT_1E_12: [&str; 2] = [DEAREST, "loft prism / slab through the walls"];

/// Every op of every placement of the three operands but [`DEAREST`] (at
/// ε 1e-12, but [`DEAR_AT_1E_12`]).
#[test]
fn no_spline_or_spiric_operand_builds_wrong() {
    let except: &'static [&'static str] = if at_1e_12() {
        &DEAR_AT_1E_12
    } else {
        &[DEAREST]
    };
    all_three(&Rows::Cases { whole: &[], except });
}

/// [`DEAREST`], one row per part ([`PARTS`]), but at ε 1e-12, where
/// [`a_slab_through_the_lofted_cylinders_wall_at_1e_12`] runs it.
mod a_slab_through_the_lofted_cylinders_wall {
    use super::{DEAREST, PARTS, Rows, all_three, at_1e_12};
    fn part(ops: &'static [&'static str]) {
        if !at_1e_12() {
            all_three(&Rows::Part { case: DEAREST, ops });
        }
    }
    #[test]
    fn o_union_b() {
        part(PARTS[0]);
    }
    #[test]
    fn b_union_o() {
        part(PARTS[1]);
    }
    #[test]
    fn o_less_b() {
        part(PARTS[2]);
    }
    #[test]
    fn b_meet_o_and_b_less_o() {
        part(PARTS[3]);
    }
}

/// At ε 1e-12 only, one row per op ([`ONE_OP`]) of each of
/// [`DEAR_AT_1E_12`]: each builds its op's two operands and that op.
macro_rules! one_op_rows {
    ($($module:ident => $case:expr;)*) => {$(
        mod $module {
            use super::{ONE_OP, Rows, all_three, at_1e_12};
            fn one(ops: &'static [&'static str]) {
                if at_1e_12() {
                    all_three(&Rows::Part { case: $case, ops });
                }
            }
            #[test]
            fn o_meet_b() {
                one(ONE_OP[0]);
            }
            #[test]
            fn b_meet_o() {
                one(ONE_OP[1]);
            }
            #[test]
            fn o_union_b() {
                one(ONE_OP[2]);
            }
            #[test]
            fn b_union_o() {
                one(ONE_OP[3]);
            }
            #[test]
            fn o_less_b() {
                one(ONE_OP[4]);
            }
            #[test]
            fn b_less_o() {
                one(ONE_OP[5]);
            }
        }
    )*};
}

one_op_rows! {
    a_slab_through_the_lofted_cylinders_wall_at_1e_12 => super::DEAR_AT_1E_12[0];
    a_slab_through_the_loft_prisms_walls_at_1e_12 => super::DEAR_AT_1E_12[1];
}

/// **A poke into the cavity's torus band builds**: the brick's wall
/// crosses the band between the two spiric rims, a torus face against a
/// plane, whose section the section value marches. Every op in both
/// orders builds a body valid to tier 3, and the volumes close on the
/// operands': `∪ + ∩` is their sum, each difference its minuend less
/// `∩`, which holds the brick's part inside the cavity, positive and
/// under the brick's.
#[test]
fn a_poke_into_the_cavitys_torus_band_builds() {
    let tol = Tol::witness();
    let cavity = cavity();
    let brick = finished(
        "the brick",
        brick_with_fresh_keys::<f64>((0.12, 0.25), (0.11, 0.14), (-0.06, -0.04), tol),
        tol,
    );
    let volume = |op: &str, got: Result<topo::BooleanResult<f64>, topo::BooleanError>| {
        let r = got.unwrap_or_else(|e| panic!("{op}: the band poke builds, got {e:?}"));
        let body = r
            .body()
            .unwrap_or_else(|| panic!("{op}: the brick crosses the band"));
        assert_eq!(
            topo::validate_geometric(&body.body, tol),
            Ok(()),
            "{op}: tier 3"
        );
        topo::test_support::pinned_volume(op, &body.body, tol).volume
    };
    let o = topo::test_support::pinned_volume("the cavity", &cavity, tol).volume;
    let b = 0.13 * 0.03 * 0.02;
    let [ob_u, bo_u, ob_i, bo_i, ob_s, bo_s] = [
        ("O ∪ B", topo::union(&cavity, &brick, tol)),
        ("B ∪ O", topo::union(&brick, &cavity, tol)),
        ("O ∩ B", topo::intersect(&cavity, &brick, tol)),
        ("B ∩ O", topo::intersect(&brick, &cavity, tol)),
        ("O ∖ B", topo::subtract(&cavity, &brick, tol)),
        ("B ∖ O", topo::subtract(&brick, &cavity, tol)),
    ]
    .map(|(op, got)| volume(op, got));
    let close = |got: f64, want: f64, what: &str| {
        assert!(
            (got - want).abs() < 1e3 * tol.eps() * b,
            "{what}: {got} against {want}"
        );
    };
    assert!(
        ob_i > 0.0 && ob_i < b,
        "∩ holds part of the brick: {ob_i} of {b}"
    );
    close(bo_u, ob_u, "B ∪ O against O ∪ B");
    close(bo_i, ob_i, "B ∩ O against O ∩ B");
    close(ob_u + ob_i, o + b, "∪ + ∩");
    close(ob_s, o - ob_i, "O ∖ B");
    close(bo_s, b - ob_i, "B ∖ O");
}
