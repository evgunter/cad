//! **A step of an n-ary fold knows that two faces are on one carrier where
//! they never meet** (`topo::boolean::nary`). A peg fills a bore of its own
//! radius, each wall three faces, the seams of one turned from the other's.
//! Every face of the peg then lies on the carrier of every face of the bore,
//! and some of them never meet. The sweep reads an edge as lying on a carrier
//! by the pair of faces, so the step that joins the two needs the pairs that
//! never meet as well, and no verdict or row holds those.
//!
//! Each row folds three members in all six orders, to the volume of the
//! members' sum: no two of them share material.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{extruded, finished, sketch_at};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::test_support::one_carrier_untouched;
use topo::{AtRestBody, Body, NaryMember, NaryOp, NaryRun, SweepStrategy};

use crate::mate2_common::{boolean_body, collar_of, peg_of, volume, walls_at};

const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

fn tol() -> Tol {
    Tol::witness()
}

fn at_rest(name: &str, body: Body<f64>) -> AtRestBody<f64> {
    finished(name, body, tol())
}

/// The rectangle `x × y`.
fn rectangle(x: (f64, f64), y: (f64, f64)) -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(x.0, y.0),
        Point2::new(x.1, y.0),
        Point2::new(x.1, y.1),
        Point2::new(x.0, y.1),
    ])
}

/// A unit cube that touches nothing here.
fn cube() -> AtRestBody<f64> {
    let square = rectangle((3.0, 4.0), (-0.5, 0.5));
    at_rest(
        "the cube",
        extruded(sketch_at(0.0), vec![square], 1.0, tol()),
    )
}

/// The bore of radius `r` through a collar, `z ∈ [1, 2]`, its seams at 0,
/// 120 and 240 degrees.
fn collar(r: f64) -> AtRestBody<f64> {
    at_rest("the collar", collar_of(r, 1.5, 0.0, 1.0, 1.0))
}

/// A peg of radius `r`, its first seam at `deg`, `z ∈ [z0, z0 + h]`.
fn peg(r: f64, deg: f64, z0: f64, h: f64) -> AtRestBody<f64> {
    at_rest("a peg", peg_of(r, deg, z0, h))
}

/// `profile`, `(ρ, z)`, turned about `z` by `turn` from the azimuth `from`.
fn turned(profile: ProfileLoop<f64>, turn: Revolution<f64>, from: f64) -> Body<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![profile])
        .validate(tol())
        .expect("the meridian validates");
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let body = revolve(&profile, axis, turn, tol())
        .expect("the meridian revolves")
        .body
        .into_body();
    [
        (Vec3::new(1.0, 0.0, 0.0), FRAC_PI_2),
        (Vec3::new(0.0, 0.0, 1.0), from),
    ]
    .into_iter()
    .fold(body, |body, (axis, angle)| {
        let m = Affine3::rotation_about_axis(Point3::origin(), axis, angle);
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&m, tol())).expect("rigid")
    })
}

/// `body` cut by a sector of 0.2 radians from each azimuth of `degs`, `ρ` in
/// `rho`: its wall in as many faces.
fn grooved(body: Body<f64>, rho: (f64, f64), degs: [f64; 2]) -> AtRestBody<f64> {
    degs.into_iter()
        .fold(at_rest("the round body", body), |body, deg| {
            let sector = rectangle(rho, (-1.0, 2.0));
            let sector = turned(sector, Revolution::Partial(0.2), deg.to_radians());
            boolean_body(
                topo::subtract(&body, &at_rest("a sector", sector), tol())
                    .expect("the groove cuts"),
            )
            .body
        })
}

fn fold(members: &[AtRestBody<f64>; 3], order: [usize; 3]) -> NaryRun<f64> {
    let members = order.map(|m| NaryMember::<f64> {
        body: &members[m],
        rank: 0,
    });
    topo::nary_boolean(NaryOp::Union, &members, SweepStrategy::Realized, tol())
}

/// The folds that unite `members`, one an order: each at `want`, within
/// `slack`, in `solids` solids.
fn unites_in_every_order(
    label: &str,
    members: &[AtRestBody<f64>; 3],
    (want, slack): (f64, f64),
    solids: usize,
) -> [([usize; 3], NaryRun<f64>); 6] {
    ORDERS.map(|order| {
        let run = fold(members, order);
        let built = run
            .result()
            .unwrap_or_else(|| panic!("{label}, {order:?}: builds, got {:?}", run.end));
        let v = volume(&built.body);
        assert!(
            (v - want).abs() <= slack,
            "{label}, {order:?}: volume {v}, want {want}"
        );
        assert_eq!(built.body.solids().count(), solids, "{label}, {order:?}");
        (order, run)
    })
}

/// **The filed pose**: the peg in the collar, and a cube that touches
/// neither. The premise, that some pair of walls never meets, is asserted of
/// the pair's own union.
#[test]
fn a_peg_in_its_bore_unites_beside_a_third_body() {
    for deg in [20.0, 60.0] {
        let members = [collar(0.5), peg(0.5, deg, 0.5, 2.0), cube()];
        let pair = boolean_body(topo::union(&members[0], &members[1], tol()).expect("the pair"));
        assert!(
            !one_carrier_untouched(&pair).is_empty(),
            "{deg}: two walls never meet"
        );
        let want = volume(&pair.body) + 1.0;
        assert!(
            (want - (2.5 * PI + 1.0)).abs() < 1e-9 * want,
            "{deg}: {want}"
        );
        unites_in_every_order(&format!("peg at {deg}"), &members, (want, 1e-12 * want), 2);
    }
}

/// **A cone plug in its seat**, the wall of each in a short face and a long
/// one: the plug's short face lies within the seat's, in the gap of the
/// seat's long one, which it never meets and whose box holds it.
#[test]
fn a_cone_plug_in_its_seat_unites_beside_a_third_body() {
    let polygon =
        |points: [(f64, f64); 4]| ProfileLoop::polygon(points.map(|(x, y)| Point2::new(x, y)));
    let plug = polygon([(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)]);
    let seat = polygon([(0.875, 0.25), (2.0, 0.25), (2.0, 0.75), (0.625, 0.75)]);
    let seat = grooved(
        turned(seat, Revolution::Full, 0.0),
        (0.4, 1.2),
        [350.0, 60.0],
    );
    let plug = grooved(turned(plug, Revolution::Full, 0.0), (0.3, 1.5), [3.5, 45.0]);
    let want = volume(&seat) + volume(&plug) + 1.0;
    let members = [seat, plug, cube()];
    let pair = boolean_body(topo::union(&members[0], &members[1], tol()).expect("the pair"));
    assert!(
        !one_carrier_untouched(&pair).is_empty(),
        "two walls never meet"
    );
    unites_in_every_order("a cone plug", &members, (want, 1e-12 * want), 2);
}

/// **Two pegs end to end in one bore, no two of the three radii equal**:
/// each within ε of the others, so the class of walls ends on one record,
/// which an accumulation's face and the joining member's did not wear when
/// they were judged. The volume moves by the walls' area times the radii's
/// spread.
#[test]
fn two_pegs_whose_walls_are_moved_onto_one_record_unite() {
    let eps = tol().eps();
    let members = [
        collar(0.5),
        peg(0.5 + 0.3 * eps, 60.0, 0.5, 1.0),
        peg(0.5 - 0.3 * eps, 90.0, 1.5, 1.0),
    ];
    let want = 2.5 * PI;
    unites_in_every_order("two pegs", &members, (want, 10.0 * eps + 1e-12 * want), 1);
}

/// **A peg whose radius is not the bore's, past the band, is on another
/// carrier**: no judgement finds a pair of walls on one, the fold unites the
/// three as the pair does, and each wall that the result holds keeps its own
/// radius.
#[test]
fn a_peg_just_past_the_band_is_not_read_on_the_bores_carrier() {
    let eps = tol().eps();
    for off in [-12.0 * eps, 12.0 * eps] {
        let members = [collar(0.5), peg(0.5 + off, 60.0, 0.5, 2.0), cube()];
        let pair = boolean_body(topo::union(&members[0], &members[1], tol()).expect("the pair"));
        let want = volume(&pair.body) + 1.0;
        let runs = unites_in_every_order(
            &format!("off by {off}"),
            &members,
            (want, 1e-12 * want),
            if off < 0.0 { 3 } else { 2 },
        );
        for (order, run) in runs {
            for judged in &run.judgements {
                let walls = [judged.a, judged.b].map(|m| walls_at(&members[order[m]], 0.5));
                let on_walls = |a, b| walls[0].contains(&a) && walls[1].contains(&b);
                assert!(
                    !one_carrier_untouched(&judged.body)
                        .iter()
                        .any(|&(a, b)| on_walls(a, b))
                        && !judged.body.verdicts.iter().any(|v| on_walls(v.a(), v.b())),
                    "off by {off}, {order:?}: a wall of each on one carrier"
                );
            }
            let result = &run.result().expect("built above").body;
            // The wider peg holds the bore's wall inside itself.
            let radii: &[f64] = if off < 0.0 {
                &[0.5, 0.5 + off]
            } else {
                &[0.5 + off]
            };
            for &want in radii {
                assert!(
                    result.faces().any(|(f, _)| matches!(
                        result.face_surface(f),
                        Ok(geom::Surface::Cylinder { radius, .. })
                            if (radius.get() - want).abs() < eps
                    )),
                    "off by {off}, {order:?}: a wall of radius {want}"
                );
            }
        }
    }
}

/// **A cut folds its tool's solids alike** (`[topo.cut-material]`): the
/// collar, the peg in it and a bar through the wall they share are one tool
/// of three solids, and a plate cut by it loses the disc that they fill.
#[test]
fn a_tool_of_a_peg_in_its_bore_and_a_bar_through_both_cuts_its_material() {
    let block = |x, y, z0, h| {
        at_rest(
            "a block",
            extruded(sketch_at(z0), vec![rectangle(x, y)], h, tol()),
        )
    };
    let bar = block((0.3, 0.7), (-0.1, 0.1), 0.9, 1.3);
    let plate = block((-2.0, 2.0), (-2.0, 2.0), 1.2, 0.6);
    let want = 0.6 * (16.0 - 2.25 * PI);
    for deg in [20.0, 60.0] {
        let mut tool = topo::Assembled::<f64>::new();
        for piece in [&collar(0.5), &peg(0.5, deg, 0.5, 2.0), &bar] {
            tool.graft_finished(piece, None, tol()).expect("grafts");
        }
        let tool = topo::finish_assembled(tool, tol())
            .unwrap_or_else(|e| panic!("{deg}: the tool finishes: {:?}", e.as_slice()))
            .body;
        let cut = topo::subtract(&plate, &tool, tol())
            .unwrap_or_else(|e| panic!("{deg}: the cut builds, got {e:?}"));
        let v = volume(&boolean_body(cut).body);
        assert!((v - want).abs() <= 1e-9 * want, "{deg}: {v}, want {want}");
    }
}

/// **A face of the accumulation made of two members' faces**: two collars
/// stacked, their bores' seams in line, and the peg through both. Where the
/// collars are joined first, each bore face is one of each, and the peg's
/// opposite face never touches either.
#[test]
fn a_peg_through_two_bores_that_merged_unites() {
    let upper = at_rest("the upper collar", collar_of(0.5, 1.5, 0.0, 2.0, 1.0));
    let members = [collar(0.5), upper, peg(0.5, 60.0, 0.5, 3.0)];
    let want = 4.75 * PI;
    unites_in_every_order("two collars", &members, (want, 1e-12 * want), 1);
}
