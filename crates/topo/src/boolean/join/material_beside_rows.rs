//! **What a solid holds beside a line of its boundary, all round it**
//! ([`super::material_beside`]): upright prisms, read about their upright
//! edges and walls, against the material that their plans say.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/boolean/join.rs",
    "crates/topo/src/link.rs",
    "crates/topo/src/link/shared_run.rs",
];

use super::super::Operand;
use super::{LineAt, cutting_solid, material_beside};
use crate::Body;
use crate::entity::FaceKey;
use crate::stands::Strict;
use crate::test_support_fixtures::{FaceGeometry, prism_ops};
use geom_core::ladder::Rung;
use geom_core::{
    Band, Bounds, Decide, Interval, ParamSymbol, Point3, Sign, Sym, SymBudget, Tol, Vec3,
};

type Plan = Vec<(f64, f64)>;

/// A scene's name, its solids, its voids, and the line.
type Scene = (&'static str, Vec<Plan>, Vec<Plan>, (f64, f64));

/// The upright line through `(x, y)` at half the height, read as far out as `len`.
fn upright<T: Decide>((x, y): (f64, f64), len: f64) -> LineAt<T> {
    let at = |z| Point3::new(x, y, z).map(T::from_f64);
    LineAt {
        at: at(0.5),
        along: Vec3::new(0.0, 0.0, 1.0).map(T::from_f64),
        extent: geom_core::test_support::fixture_lever(T::from_f64(len)),
        ends: [at(0.0), at(1.0)],
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn add(body: &mut Body<f64>, plan: &[(f64, f64)], z: (f64, f64)) {
    let faces = FaceGeometry::Certified;
    prism_ops(body, plan, z, Point3::new, faces, Tol::witness());
}

/// `solids` over `z` from 0 to 1, and each of `voids` with its faces turned,
/// in one body, in the order given.
fn scene(solids: &[Plan], voids: &[Plan]) -> Body<f64> {
    let mut body = Body::new();
    for plan in solids {
        add(&mut body, plan, (0.0, 1.0));
    }
    for plan in voids {
        let mut void = Body::new();
        add(&mut void, plan, (0.0, 1.0));
        crate::graft_disjoint_all_keyed(&mut body, &void.revert().unwrap()).unwrap();
    }
    body
}

/// Whether `(x, y)` lies in the convex or concave `plan`, by the crossings of
/// a ray.
fn within(plan: &[(f64, f64)], (x, y): (f64, f64)) -> bool {
    let next = plan.iter().cycle().skip(1);
    let crossed = plan.iter().zip(next).filter(|&(&(ax, ay), &(bx, by))| {
        (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * (bx - ax)
    });
    crossed.count() % 2 == 1
}

/// What is read in the direction `into` from `(x, y)` about the upright line
/// there, read as far out as `len`: a side, along the boundary, or `None`
/// where it is left open. The faces are read in arena order and in its
/// reverse, which must answer alike.
fn read(body: &Body<f64>, (x, y): (f64, f64), into: Vec3<f64>, len: f64) -> Option<Option<Strict>> {
    let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
    let mut turned = faces.clone();
    turned.reverse();
    let line = upright((x, y), len);
    let [first, second] = [faces, turned].map(|near| {
        match material_beside((body, Operand::A), &near, &line, into, band()) {
            Ok(Rung::Answers(side)) => Some(Some(side.unwrap())),
            Ok(Rung::Passes) => Some(None),
            Ok(Rung::InBand(()) | Rung::Unsettled(())) | Err(_) => None,
            Ok(other) => panic!("{other:?}"),
        }
    });
    assert_eq!(first, second, "whichever face comes first");
    first
}

fn at(t: f64) -> Vec3<f64> {
    Vec3::new(t.cos(), t.sin(), 0.0)
}

fn ell() -> Plan {
    vec![
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ]
}

fn block(x: (f64, f64), y: (f64, f64)) -> Plan {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// **All round a line, each direction reads the material that lies there**,
/// whatever holds the line: an edge that turns either way, two solids that
/// touch along it by their edges or by an edge and a face, two that lie on
/// each other along a wall that ends there, a void whose edge lies in the
/// outer wall from within, and one whose edge lies in the outer edge. The
/// solids are met in both orders. Red where a sheet that the direction goes
/// into is taken for the material, or one that it goes out of for none.
#[test]
fn each_direction_round_a_line_reads_the_material_there() {
    let square = block((0.0, 1.0), (0.0, 1.0));
    let diamond = vec![(1.0, 0.5), (2.0, -0.5), (3.0, 0.5), (2.0, 1.5)];
    // An apex at `(1, 1)`, opening down.
    let vee = |half: f64| vec![(1.0, 1.0), (1.0 - half, 0.5), (1.0 + half, 0.5)];
    let wide = block((0.0, 2.0), (0.0, 1.0));
    let rows: [Scene; 8] = [
        ("a convex edge", vec![ell()], vec![], (2.0, 0.0)),
        ("a concave edge", vec![ell()], vec![], (1.0, 1.0)),
        (
            "two edges",
            vec![square.clone(), block((1.0, 2.0), (1.0, 2.0))],
            vec![],
            (1.0, 1.0),
        ),
        (
            "an edge and a face",
            vec![square.clone(), diamond],
            vec![],
            (1.0, 0.5),
        ),
        (
            "two solids along a wall that ends",
            vec![square.clone(), block((1.0, 2.0), (0.0, 1.0))],
            vec![],
            (1.0, 0.0),
        ),
        (
            "two along a wall that ends in one of them",
            vec![square.clone(), block((1.0, 2.0), (0.5, 2.0))],
            vec![],
            (1.0, 0.5),
        ),
        (
            "a void under a face",
            vec![wide],
            vec![vee(0.5)],
            (1.0, 1.0),
        ),
        (
            "a void in an edge",
            vec![vec![(1.0, 1.0), (0.0, 0.0), (2.0, 0.0)]],
            vec![vee(0.2)],
            (1.0, 1.0),
        ),
    ];
    for (what, solids, voids, line) in rows {
        let mut turned = solids.clone();
        turned.reverse();
        for solids in [solids, turned] {
            let body = scene(&solids, &voids);
            // Off every wall of the rows, whose directions are multiples of
            // an eighth turn and of `atan 2` and `atan 2.5`.
            for k in 0..32 {
                let t = (f64::from(k) + 0.3) * core::f64::consts::PI / 16.0;
                let to = (line.0 + 0.01 * t.cos(), line.1 + 0.01 * t.sin());
                let inside =
                    solids.iter().any(|p| within(p, to)) && !voids.iter().any(|p| within(p, to));
                assert_eq!(
                    read(&body, line, at(t), 1.0),
                    Some(Some(Strict::of_inside(inside))),
                    "{what}, at {t}"
                );
            }
        }
    }
}

/// A direction along one face's plane past the edge reads the side that the
/// other face says, and one along a face itself runs along the boundary.
#[test]
fn a_direction_along_a_face_passes_and_past_its_edge_reads() {
    use Strict::{In, Out};
    let body = scene(&[ell()], &[]);
    let (convex, concave) = ((2.0, 0.0), (1.0, 1.0));
    for (line, into, want) in [
        (convex, (1.0, 0.0), Some(Out)),
        (convex, (0.0, -1.0), Some(Out)),
        (concave, (-1.0, 0.0), Some(In)),
        (concave, (0.0, -1.0), Some(In)),
        (convex, (-1.0, 0.0), None),
        (convex, (0.0, 1.0), None),
        (concave, (1.0, 0.0), None),
        (concave, (0.0, 1.0), None),
    ] {
        let into_ = Vec3::new(into.0, into.1, 0.0);
        assert_eq!(
            read(&body, line, into_, 1.0),
            Some(want),
            "{line:?} along {into:?}"
        );
    }
    // Nothing of the solid holds the line.
    assert_eq!(read(&body, (5.0, 5.0), at(0.0), 1.0), Some(None));
}

/// A point within ε of the edge is on it; past ε, while the edge is in band,
/// the line is open; past the band it is inside the one face. A corner is
/// open, whatever else holds the point.
#[test]
fn a_line_beside_an_edge_is_on_it_only_within_the_zero_band() {
    let body = scene(&[ell()], &[]);
    let zero = band().zero();
    // Along the face, and out of or into the material past its edge.
    for (x, y, d, past) in [(2.0, 0.0, -1.0, Strict::Out), (1.0, 1.0, 1.0, Strict::In)] {
        // Under the face's plane at the convex edge, over it at the concave.
        let along = Vec3::new(-d, 0.0, 0.0);
        for k in [0.0, 0.3, 0.9] {
            let q = (x + d * k * zero, y);
            assert_eq!(read(&body, q, along, 1.0), Some(Some(past)), "{k} ε");
        }
        for k in [1.1, 3.0] {
            assert_eq!(
                read(&body, (x + d * k * zero, y), along, 1.0),
                None,
                "{k} ε"
            );
        }
        let q = (x + d * 30.0 * zero, y);
        assert_eq!(read(&body, q, along, 1.0), Some(None), "30 ε");
    }
    // A second block stands on `z = 0.5`, its corner at the block's wall and
    // at its edge.
    for y in [0.5, 1.0] {
        let mut body = scene(&[block((0.0, 1.0), (0.0, 1.0))], &[]);
        let diamond = [(1.0, y), (2.0, y - 1.0), (3.0, y), (2.0, y + 1.0)];
        add(&mut body, &diamond, (0.5, 1.5));
        assert_eq!(read(&body, (1.0, y), at(-0.3), 1.0), None, "at (1, {y})");
    }
}

/// **A side is read as far out as the line runs**, so one tilt off a wall
/// reads on a long line and is open on a short one, and square to nothing.
#[test]
fn a_tilt_reads_as_far_out_as_the_line_runs() {
    let body = scene(&[block((0.0, 1.0), (0.0, 1.0))], &[]);
    let wall = (0.5, 1.0);
    let tilted = |tilt: f64| Vec3::new(1.0, tilt, 0.0);
    assert_eq!(
        read(&body, wall, tilted(1e-3), 2.0),
        Some(Some(Strict::Out))
    );
    assert_eq!(
        read(&body, wall, tilted(-1e-3), 2.0),
        Some(Some(Strict::In))
    );
    let tilt = band().escalate();
    assert_eq!(
        read(&body, wall, tilted(tilt), 2.0),
        Some(Some(Strict::Out))
    );
    assert_eq!(read(&body, wall, tilted(tilt), 0.5), None, "in band");
    assert_eq!(read(&body, wall, tilted(tilt), 1e-3), Some(None), "along");
}

/// **A curved line is read as far out as it reaches, and not as far as it is
/// long**: from a whole circle's middle no point of it is farther than its
/// diameter, a third of its length. Red where the arm is the arc's length, at
/// which the last tilt is past the band.
#[test]
fn a_circle_is_read_at_its_diameter_and_not_its_length() {
    // The cap's rim is the circle of radius `tan ½` about the axis at `z = 1`,
    // in the block's top.
    let (cap, _) = crate::test_support_fixtures::cone_cap(0.5, 1.0, Tol::witness());
    let rims: Vec<_> = cap.edges().map(|(e, _)| cap.edge(e).unwrap()).collect();
    let rim = rims
        .iter()
        .filter_map(|e| e.certified())
        .find(|curve| matches!(curve.carrier(), geom::Curve3::Circle(_)))
        .unwrap();
    let line = LineAt::middle_of(rim);
    let (diameter, length) = (2.0 * 0.5_f64.tan(), core::f64::consts::TAU * 0.5_f64.tan());
    assert!((line.extent.length() - diameter).abs() < 1e-12);

    let block = crate::test_support_fixtures::brick::<f64>(
        (-2.0, 2.0),
        (-2.0, 2.0),
        (0.0, 1.0),
        Tol::witness(),
    );
    let faces: Vec<FaceKey> = block.faces().map(|(f, _)| f).collect();
    let out = Vec3::new(line.at.x, line.at.y, 0.0).normalize();
    let read = |rise: f64| {
        // Off the top by `rise` over the diameter.
        let into = out + Vec3::new(0.0, 0.0, rise / diameter);
        material_beside((&block, Operand::A), &faces, &line, into, band()).unwrap()
    };
    let past = 2.0 * band().escalate();
    assert!(matches!(read(past), Rung::Answers(Ok(Strict::Out))));
    assert!(matches!(read(-past), Rung::Answers(Ok(Strict::In))));
    let in_band = 0.5 * band().escalate();
    assert!(in_band * length / diameter > band().escalate());
    assert!(matches!(read(in_band), Rung::InBand(())));
}

/// **Two sheets that lie on each other as far as they run order nothing**, and
/// a direction that no third sheet settles is left open: an edge that turns by
/// less than its faces' own extent decides, and a wall at which two solids lie
/// on each other. A longer lever would read the first, past the faces' ends.
#[test]
fn sheets_that_lie_on_each_other_alone_leave_the_line_open() {
    let (small, turn) = (0.01, 30.0 * band().zero());
    let mut body = Body::new();
    let bent = [
        (0.0, 0.0),
        (small, 0.0),
        (2.0 * small, small * turn),
        (2.0 * small, 2.0 * small),
        (0.0, 2.0 * small),
    ];
    let faces = FaceGeometry::Certified;
    let tol = Tol::witness();
    prism_ops(&mut body, &bent, (0.0, 1.0), Point3::new, faces, tol);
    assert_eq!(read(&body, (small, 0.0), at(0.0), 1.0), None);

    let walls = [block((0.0, 1.0), (0.0, 1.0)), block((1.0, 2.0), (0.0, 1.0))];
    let body = scene(&walls, &[]);
    for into in [at(0.3), at(2.5)] {
        assert_eq!(read(&body, (1.0, 0.5), into, 1.0), None, "{into:?}");
    }
}

/// What is read a quarter turn apart round `(1, 1)`, where two blocks touch by
/// their edges and a slope of the second moves by `t`: each reading's record,
/// and how many readings it left open.
// bounds: driver — a row that reads a box's own ends, which carry the bound
fn round_two_edges<T: Decide + Bounds + crate::props::AtRestPolicy>(
    t: T,
) -> Vec<(Option<Strict>, Vec<Sign>, usize)> {
    let k = T::from_f64;
    let mut body = Body::<T>::new();
    let faces = FaceGeometry::Certified;
    let sloped = [(1.0, 1.0), (2.0, 1.25), (2.0, 2.0), (1.25, 2.0)];
    for plan in [[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], sloped] {
        let map = |x, y, z| {
            let moved = if y == 1.25 { t } else { T::zero() };
            Point3::new(k(x), k(y) + moved, k(z))
        };
        prism_ops(&mut body, &plan, (0.0, 1.0), map, faces, Tol::witness());
    }
    let near: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
    let line = upright((1.0, 1.0), 1.0);
    let read = |angle: f64| {
        let into = at(angle).map(k);
        let (read, run) = geom_core::k_stats::detached(|| {
            material_beside((&body, Operand::A), &near, &line, into, band()).unwrap()
        });
        let side = match read {
            Rung::Answers(side) => Some(side.unwrap()),
            Rung::Passes => None,
            other => panic!("{angle}: {other:?}"),
        };
        let recorded = run.recorded();
        let signs = recorded.verdicts.iter().map(|v| v.sign).collect();
        (side, signs, recorded.escalations.len())
    };
    // Into the second, beside it, into the first, beside that; and along the
    // second's slope where it does not move.
    [0.8, 2.4, 3.9, 5.5, 0.0, core::f64::consts::PI]
        .map(read)
        .to_vec()
}

/// **The question leaves one answer, and a box's record is each member's
/// whole**, the slope of one sheet moving.
#[test]
fn a_moving_sheet_leaves_one_answer_over_a_box_as_at_its_members() {
    let half = 1e-3;
    let budget = SymBudget {
        max_terms: 1024,
        max_degree: 64,
    };
    let (over, _) = geom_core::sym::with_session(budget, || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("material_beside_rows"));
        let t = Interval::from_bounds(-half, half);
        round_two_edges(Sym::<Interval>::param_over(symbol, t, -half, half))
    });
    use Strict::{In, Out};
    let sides: Vec<_> = over.iter().map(|read| read.0).collect();
    assert_eq!(
        sides,
        [Some(In), Some(Out), Some(In), Some(Out), Some(Out), None]
    );
    for (_, signs, open) in &over {
        assert_eq!((signs.len(), *open), (1, 0), "one answer and nothing open");
    }
    for t in [-half, -0.3 * half, 0.0, half] {
        assert_eq!(round_two_edges::<f64>(t), over, "at {t:e}");
    }
}

/// The faces of the `k`th solid of `body`, in arena order.
fn of_solid<T: Decide>(body: &Body<T>, k: usize) -> Vec<FaceKey> {
    let (solid, _) = body.solids().nth(k).unwrap();
    let of = |f: &FaceKey| {
        let shell = body.get_face(*f).unwrap().shell;
        body.get_shell(shell).unwrap().solid == solid
    };
    body.faces().map(|(f, _)| f).filter(of).collect()
}

/// **A cut asks every shell of the solid whose wall it is, and no other
/// solid's**: a block with a void, and one flush beside it. Whichever of the
/// solid's faces is the cut's, a void's or the outer shell's, the faces are the
/// solid's twelve.
#[test]
fn a_cut_asks_its_own_solid_with_its_voids() {
    let mut body = scene(
        &[block((0.0, 1.0), (0.0, 1.0)), block((1.0, 2.0), (0.0, 1.0))],
        &[],
    );
    let mut void = Body::new();
    add(&mut void, &block((0.25, 0.75), (0.25, 0.75)), (0.25, 0.75));
    let within = crate::VoidContainment::Probed(crate::SolidContainment::In);
    let evidence = crate::VoidEvidence {
        shells: void.shells().map(|(s, _)| (s, within.clone())).collect(),
    };
    let (first, _) = body.solids().next().unwrap();
    crate::insert_void(&mut body, first, void, &evidence).unwrap();
    for (k, count) in [(0, 12), (1, 6)] {
        let faces = of_solid(&body, k);
        assert_eq!(faces.len(), count);
        for &cut in &faces {
            let mut asked = cutting_solid(&body, cut, &body).unwrap();
            asked.sort();
            assert_eq!(asked, faces, "solid {k}, by {cut:?}");
        }
    }
}

/// **What one solid holds beside its wall does not turn on the solid beside
/// it**, which is flush at one member of the box, in band at another, and apart
/// at the rest: a side each way, one answer on the record, the box's as each
/// member's. Both solids asked at once are left open over that box, since the
/// line is on the second at some members and off it at others.
#[test]
fn a_wall_is_read_alike_whether_another_solid_is_flush_on_it_or_apart() {
    let wide = 1e-3;
    // bounds: driver — a row that reads a box's own ends, which carry the bound
    fn beside<T: Decide + Bounds + crate::props::AtRestPolicy>(
        gap: T,
        one: bool,
    ) -> Vec<(Option<Strict>, Vec<Sign>, usize)> {
        let k = T::from_f64;
        let mut body = Body::<T>::new();
        let faces = FaceGeometry::Certified;
        for (x, gap) in [((0.0, 1.0), T::zero()), ((1.0, 2.0), gap)] {
            let map = |x, y, z| Point3::new(k(x) + gap, k(y), k(z));
            let plan = block(x, (0.0, 1.0));
            prism_ops(&mut body, &plan, (0.0, 1.0), map, faces, Tol::witness());
        }
        let near = if one {
            of_solid(&body, 0)
        } else {
            body.faces().map(|(f, _)| f).collect()
        };
        let line = upright((1.0, 0.5), 1.0);
        let read = |angle: f64| {
            let into = at(angle).map(k);
            let (read, run) = geom_core::k_stats::detached(|| {
                material_beside((&body, Operand::A), &near, &line, into, band())
            });
            let side = match read {
                Ok(Rung::Answers(side)) => Some(side.unwrap()),
                _ => None,
            };
            let recorded = run.recorded();
            let signs = recorded.verdicts.iter().map(|v| v.sign).collect();
            (side, signs, recorded.escalations.len())
        };
        [0.3, 2.5].map(read).to_vec()
    }
    let budget = SymBudget {
        max_terms: 1024,
        max_degree: 64,
    };
    let over = |one: bool| {
        geom_core::sym::with_session(budget, || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("material_beside_rows"));
            let gap = Interval::from_bounds(0.0, wide);
            beside(Sym::<Interval>::param_over(symbol, gap, 0.0, wide), one)
        })
        .0
    };
    let sides = over(true);
    assert_eq!(
        sides,
        [
            (Some(Strict::Out), vec![Sign::Positive], 0),
            (Some(Strict::In), vec![Sign::Negative], 0)
        ]
    );
    for gap in [0.0, 5.0 * band().zero(), 0.3 * wide, wide] {
        assert_eq!(beside::<f64>(gap, true), sides, "{gap:e} apart");
    }
    for (side, _, open) in over(false) {
        assert!(side.is_none() && open > 0, "both at once: {side:?}, {open}");
    }
}
