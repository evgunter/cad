//! **The shell checks its cavity embedded at every scalar that shells**
//! (`topo::shell`'s module docs): at `f64`, `Interval` and `Sym` over it,
//! the moved clone is asked the verdict door's question
//! (`topo::clearance::embedded`) before it is inserted.
//!
//! - a vessel holding a coaxial void whose dilation reaches past the
//!   eroded wall refuses `CavityCrosses` at `f64`, at `Interval` and at
//!   `Sym<Interval>`, the witness on the vessel's wall and the void's
//!   cap, on the same pair of operand faces at each;
//! - the planar dumbbell's curved twin refuses at tier 3 at `f64`, each
//!   cap's boundary crossing itself;
//! - the tube and the vessel shell Ok at `Interval`, and the vessel at
//!   `Sym<Interval>`, with nothing refused, and the build logs none of
//!   the cavity sweep's cell readings: the engine keeps them out of the
//!   caller's log itself;
//! - the tube at `Sym<Interval>`, and the corpus pot, the cone frustum
//!   and the klein elbow at both certifying scalars, shell Ok;
//! - the planar dumbbell still refuses at the planar gate, at both
//!   scalars;
//! - the planar dumbbell's curved twin refuses in the general offset
//!   door at `Interval`, before the cavity is built;
//! - the box whose cylindrical void dilates past the cavity's planar
//!   wall refuses before the gate is reached, at the planar
//!   `moved_walls_cross`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::time::Instant;
use topo::LeafBody as _;

use geom_core::k_stats::Bracket;
use geom_core::{Decide, Interval, Point2, Point3, Sign, Sym, Tol, Vec2};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::test_support::{brick, finished, prism};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::clearance::{
    BoundVerdict, Budgets, ClearanceBound, DEFAULT_MAX_CELL_DEPTH, Side, Sweep, Which,
};
use topo::voids::{VoidContainment, VoidEvidence, insert_void};
use topo::{Body, FaceKey, ShellError, Shelled};

use crate::common::shell_operands::{tube_at, vessel_at};
use crate::self_intersection_proves_injectivity::one_face_torus_cut;
use sweep::test_support::revolved_about_y_at;

fn tol() -> Tol {
    Tol::witness()
}

fn shell<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(
    body: Body<T>,
    t: f64,
) -> Result<Shelled<T>, ShellError<T>> {
    topo::shell(
        &finished("the operand", body, tol()),
        T::from_f64(t),
        tol(),
        geom_core::WorkAllowance::ONE,
    )
}

/// **The planar dumbbell** (`offd2_r1_probes`): two 2×2 blobs joined
/// along `x ∈ [2, 3]` by a neck between `y = 0.8` and `y = 1.2`,
/// extruded 2. With a nonzero `bulge` the two neck walls are arcs, a
/// negative one bowing each into the neck by `|bulge| / 2` at its
/// middle — the curved twin, whose neck is narrowest at `x = 2.5`.
fn dumbbell<T: Decide + topo::AtRestPolicy>(bulge: f64) -> Body<T> {
    let v = |x: f64, y: f64, b: f64| (Point2::new(x, y).map(T::from_f64), T::from_f64(b));
    prism(
        vec![
            v(0.0, 0.0, 0.0),
            v(2.0, 0.0, 0.0),
            v(2.0, 0.8, bulge),
            v(3.0, 0.8, 0.0),
            v(3.0, 0.0, 0.0),
            v(5.0, 0.0, 0.0),
            v(5.0, 2.0, 0.0),
            v(3.0, 2.0, 0.0),
            v(3.0, 1.2, bulge),
            v(2.0, 1.2, 0.0),
            v(2.0, 2.0, 0.0),
            v(0.0, 2.0, 0.0),
        ],
        T::from_f64(2.0),
        tol(),
    )
}

/// **The box with a cylindrical void** (the curved-residue row's
/// measured instance): a 4×4×4 box holding a void of radius 0.65 whose
/// axis is `(x, z) = (3.2, 2)` along `y`, for `y ∈ [1, 3]`. At
/// `t = 0.1` the dilated void reaches `x = 3.95`, past the cavity's
/// planar wall at `x = 3.9`.
fn box_with_void<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    let dst: Body<T> = brick((0.0, 4.0), (0.0, 4.0), (0.0, 4.0), tol());
    let lp = bulge_loop(
        [(3.2, 1.0), (3.85, 1.0), (3.85, 3.0), (3.2, 3.0)]
            .iter()
            .map(|&(x, y)| (Point2::new(x, y).map(T::from_f64), T::zero()))
            .collect(),
    );
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, 2.0).map(T::from_f64));
    let profile = Profile::new(plane, vec![lp])
        .validate(tol())
        .expect("the meridian is a valid profile");
    let axis = RevolveAxis {
        origin: Point2::new(3.2, 0.0).map(T::from_f64),
        dir: Vec2::new(0.0, 1.0).map(T::from_f64),
    };
    let cavity = revolve(&profile, axis, Revolution::Full, tol())
        .expect("the meridian revolves")
        .body;
    with_void(dst, cavity.into_body())
}

/// `cavity` inserted into `dst`'s solid as a void, with the carried
/// evidence the shell verb itself hands the door: the fixture puts it
/// strictly inside.
fn with_void<T: geom_brep::ScalarLanes>(mut dst: Body<T>, cavity: Body<T>) -> Body<T> {
    let (solid, _) = dst.solids().next().expect("one solid");
    let evidence = VoidEvidence {
        shells: cavity
            .shells()
            .map(|(k, _)| {
                (
                    k,
                    VoidContainment::Carried {
                        sign: Sign::Positive,
                    },
                )
            })
            .collect(),
    };
    insert_void(&mut dst, solid, cavity, &evidence).expect("the void is inside the box");
    dst
}

fn surface<T: Decide>(body: &Body<T>, face: FaceKey) -> &geom::Surface<T> {
    body.face_surface(face).expect("its surface")
}

fn is_cylinder<T: Decide>(body: &Body<T>, face: FaceKey) -> bool {
    matches!(surface(body, face), geom::Surface::Cylinder { .. })
}

/// The shell of `body` holding `face`.
fn shell_of<T: Decide>(body: &Body<T>, face: FaceKey) -> topo::ShellKey {
    body.shells()
        .find(|(_, s)| s.faces.contains(&face))
        .expect("a face lies on one shell")
        .0
}

/// The witness of a `CavityCrosses` refusal, or a panic naming what
/// `what` returned instead.
fn crossing<T: topo::AtRestPolicy + Decide>(
    what: &str,
    r: Result<Shelled<T>, ShellError<T>>,
) -> (FaceKey, FaceKey, [(f64, f64); 2], f64) {
    match r {
        Err(ShellError::CavityCrosses {
            face,
            other,
            crossing:
                topo::clearance::Crossing::Coincidence {
                    stations, distance, ..
                },
        }) => (face, other, stations, distance),
        Err(e) => panic!("{what}: expected CavityCrosses at a coincidence, got {e:?}"),
        Ok(_) => panic!("{what}: expected CavityCrosses, the cavity was inserted"),
    }
}

/// **A vessel holding a coaxial void**: the vessel of radius 1 and
/// height 2, and inside it a void of radius 0.95 for `y ∈ [0.5, 1.5]`.
/// At `t = 0.1` the dilated void reaches radius 1.05 and the eroded
/// wall stands at 0.9, so the void's dilated caps run through the
/// cavity's wall. Every planar pair is parallel and far apart, so
/// neither planar gate reads it.
fn vessel_with_void<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    let v = |x: f64, y: f64| (Point2::new(x, y).map(T::from_f64), T::zero());
    with_void(
        vessel_at(1.0, 2.0),
        revolved_about_y_at(
            vec![v(0.0, 0.5), v(0.95, 0.5), v(0.95, 1.5), v(0.0, 1.5)],
            Revolution::Full,
            tol(),
        ),
    )
}

/// The coaxial void's crossing: the witness on the vessel's cylinder
/// wall and one of the void's planar caps.
fn coaxial_crossing<T: topo::AtRestPolicy + Decide>(
    what: &str,
    operand: &Body<T>,
    r: Result<Shelled<T>, ShellError<T>>,
) -> (FaceKey, FaceKey) {
    let (face, other, _, distance) = crossing(what, r);
    let plane = |f: FaceKey| matches!(surface(operand, f), geom::Surface::Plane { .. });
    assert!(
        (is_cylinder(operand, face) && plane(other))
            || (is_cylinder(operand, other) && plane(face)),
        "{what}: the witness is on a wall and a cap: {face:?} {other:?}"
    );
    assert_ne!(
        shell_of(operand, face),
        shell_of(operand, other),
        "{what}: one witness face is on the vessel and one on the void: {face:?} {other:?}"
    );
    assert!(
        distance <= 1e-6,
        "{what}: the witness pair coincides: {distance}"
    );
    (face, other)
}

/// **A void dilated through a curved cavity wall refuses with a
/// witness** at `Interval`, and the certifying `Sym` rebuild and the
/// `f64` build refuse on the same pair of operand faces. Red at `f64` if
/// the shell skips its cavity there: the cavity is then inserted.
#[test]
fn a_void_dilated_through_the_curved_wall_refuses_with_a_witness() {
    let operand: Body<Interval> = vessel_with_void();
    let at_interval = coaxial_crossing("at Interval", &operand, shell(operand.clone(), 0.1));
    let sym: Body<Sym<Interval>> = vessel_with_void();
    let at_sym = coaxial_crossing("at Sym<Interval>", &sym, shell(sym.clone(), 0.1));
    assert_eq!(
        at_sym, at_interval,
        "the Sym rebuild's witness is on the Interval rebuild's faces"
    );
    let float: Body<f64> = vessel_with_void();
    let at_f64 = coaxial_crossing("at f64", &float, shell(float.clone(), 0.1));
    assert_eq!(
        at_f64, at_interval,
        "the f64 build's witness is on the Interval rebuild's faces"
    );
}

/// **A piece of an assembly whose cavity crosses its OWN wall refuses
/// on its own faces, whichever piece is grafted first.** The
/// vessel-with-void beside a brick, assembled in both orders: the brick
/// through the vessel's wall (the two interiors overlap), and the brick
/// far off (disjoint). The shell of the `⊔` is each piece's, so the
/// brick's cavity is clear and the vessel's crosses itself as it does
/// alone. Every case's witness is the vessel-alone witness carried
/// through the graft. Red on a gate that refuses on a pair straddling
/// the pieces (main's whole-body read did, brick first), and on one
/// that reads only the first or only the last solid (no refusal in one
/// of the orders).
#[test]
fn a_cavity_crossing_its_own_piece_refuses_whichever_piece_is_grafted_first() {
    let vessel: Body<Interval> = vessel_with_void();
    let alone = coaxial_crossing("the vessel alone", &vessel, shell(vessel.clone(), 0.1));
    let vessel = finished("the vessel", vessel, tol());
    for (place, x) in [("through the wall", (0.5, 1.5)), ("far off", (5.0, 6.0))] {
        let brick = finished(
            "the brick",
            brick::<Interval>(x, (0.7, 1.3), (-0.3, 0.3), tol()),
            tol(),
        );
        for vessel_first in [false, true] {
            let what = format!("the brick {place}, vessel first: {vessel_first}");
            let mut join = topo::Assembled::<Interval>::new();
            let mut graft = |piece| {
                join.graft_finished(piece, None, tol())
                    .unwrap_or_else(|e| panic!("{what}: the graft: {e:?}"))
            };
            let keys = if vessel_first {
                let keys = graft(&vessel);
                graft(&brick);
                keys
            } else {
                graft(&brick);
                graft(&vessel)
            };
            let joined = topo::finish_assembled(join, tol())
                .unwrap_or_else(|e| panic!("{what}: the ⊔ finishes: {e:?}"));
            let (face, other, _, _) = crossing(
                &what,
                topo::shell(
                    &joined.body,
                    <Interval as geom_core::Real>::from_f64(0.1),
                    tol(),
                    geom_core::WorkAllowance::ONE,
                ),
            );
            let carried = |f: FaceKey| keys.face(f).expect("a vessel face is grafted");
            let (mut got, mut want) = ([face, other], [carried(alone.0), carried(alone.1)]);
            got.sort();
            want.sort();
            assert_eq!(got, want, "{what}: the witness is the vessel's own pair");
        }
    }
}

/// **The planar dumbbell's curved twin** — bulge −0.2 narrows the neck
/// to 0.2 at `x = 2.5`, and two walls of 0.15 need 0.3 — refuses at
/// `Interval` in the general offset door before the cavity is built, an
/// escalation at `topo::OffsetDeriveRead::CornerOnSurface`. It waits on
/// `work/shell/offset-corner-on-surface-escalates-at-interval-on-an-arc-necked-extrude.md`,
/// whose fix turns this row into one on the neck. At ε = 1e-6 it is that
/// row already: every corner is placed, and the door refuses the neck's
/// two arcs, eroded toward each other, since they cross.
#[test]
fn the_curved_dumbbell_waits_on_the_offset_door_at_interval() {
    let at_1e6 = Tol::witness().eps() == 1e-6;
    let operand: Body<Interval> = dumbbell(-0.2);
    match shell(operand.clone(), 0.15) {
        Err(ShellError::Face { error, .. })
            if at_1e6 && matches!(&*error, topo::ReplaceFaceError::MovedEdgesMeet { .. }) => {}
        Err(ShellError::Face { error, .. })
            if matches!(
                &*error,
                topo::ReplaceFaceError::Escalated { source }
                    if source.predicate == topo::OffsetDeriveRead::CornerOnSurface.erased()
            ) => {}
        other => panic!(
            "the general offset door refuses the curved twin at Interval, typed; got {other:?}"
        ),
    }
}

/// **The planar dumbbell's curved twin refuses at `f64`**: the neck (0.2
/// at `x = 2.5`, two walls of 0.15) erodes its two arc walls into each
/// other, so each cap's boundary crosses itself, and tier 3 refuses the
/// cavity before its gate reads the neck. Red if the shell skips its cavity
/// at `f64`: the cavity is then inserted.
#[test]
fn the_curved_dumbbell_refuses_its_neck_at_f64() {
    let got = shell(dumbbell::<f64>(-0.2), 0.15).map(|_| ());
    assert!(
        crosses_on_both_caps(&got),
        "the two caps' boundaries cross themselves: {got:?}"
    );
}

/// Whether `got` is the shell refused at tier 3 by two of its cavity's
/// boundaries crossing themselves, and by nothing else.
fn crosses_on_both_caps<T: topo::AtRestPolicy>(got: &Result<(), ShellError<T>>) -> bool {
    let Err(ShellError::NotValid { findings }) = got else {
        return false;
    };
    findings.as_slice().len() == 2
        && findings
            .as_slice()
            .iter()
            .all(|f| matches!(f, topo::ValidationError::LoopCrossesItself { .. }))
}

/// **The box with a cylindrical void refuses at both scalars before
/// the cavity gate**: its dilated void crosses the cavity's planar
/// `x = 3.9` wall at an angle the planar `moved_walls_cross` reads, so
/// both scalars refuse `OffsetsCross`. At `Interval` the walls'
/// crossings along the cut line are ordered first
/// (`ShellRead::MovedWallOrder`). The void's wall is one face, so no
/// crossing straddles a band's edge: the order decides, and the overlap
/// refuses as at `f64`.
#[test]
fn the_box_with_a_cylindrical_void_refuses_at_the_moved_walls_read() {
    let Err(ShellError::OffsetsCross { overlap, .. }) = shell(box_with_void::<f64>(), 0.1) else {
        panic!("at f64: the walls cross")
    };
    // The void's end, a disc of radius 0.75 about x = 3.2, on x = 3.9.
    let chord = 2.0 * (0.75_f64.powi(2) - 0.7_f64.powi(2)).sqrt();
    assert!(
        (overlap - chord).abs() < 1e-9,
        "the overlap is the disc's chord {chord}, got {overlap}"
    );
    let at_interval = shell(box_with_void::<Interval>(), 0.1);
    assert!(
        matches!(at_interval, Err(ShellError::OffsetsCross { .. })),
        "at Interval: {:?}",
        at_interval.map(|_| ())
    );
}

/// **The planar dumbbell still refuses at the planar gate**, which
/// runs first at every scalar: its neck walls face each other across
/// 0.4 and two walls of 0.3 need 0.6.
#[test]
fn the_planar_dumbbell_refuses_at_the_planar_gate() {
    let interval = shell(dumbbell::<Interval>(0.0), 0.3);
    assert!(
        matches!(interval, Err(ShellError::WallClearance { .. })),
        "at Interval: {:?}",
        interval.err()
    );
    let float = shell(dumbbell::<f64>(0.0), 0.3);
    assert!(
        matches!(float, Err(ShellError::WallClearance { .. })),
        "at f64: {:?}",
        float.err()
    );
}

/// How many of `recorded`'s verdicts and escalations are the clearance
/// engine's cell readings: its five distance compares and its cells'
/// region readings.
fn cell_readings(recorded: &geom_core::k_stats::Recorded) -> usize {
    let engine = |p: geom_core::Predicate| {
        [
            topo::ClearanceRead::SelfGap.erased(),
            topo::ClearanceRead::SupportGap.erased(),
            topo::ClearanceRead::DepthGap.erased(),
            topo::ClearanceRead::RadialGap.erased(),
            topo::ClearanceRead::Margin.erased(),
        ]
        .contains(&p)
            || <topo::CellRegionRead as geom_core::decision::Decision>::of(p).is_some()
    };
    let verdicts = recorded.verdicts.iter().filter(|v| engine(v.predicate));
    let escalations = recorded
        .escalations
        .iter()
        .filter(|e| engine(e.predicate()));
    verdicts.count() + escalations.count()
}

/// `operand` shells Ok at `Interval`, and its cavity — the result's
/// inner wall, the moved clone grafted verbatim — certifies embedded,
/// its receipt and time printed.
///
/// **A shell at `Interval` logs no cell reading**: the cavity sweep
/// decides cells at every level, and the engine takes them out of the
/// caller's log itself (audit row F41), so the build's log holds none.
/// Measured with that scope dropped, the tube's shell logs 1,027 of
/// them and the vessel's 588.
fn holds(what: &str, operand: Body<Interval>, t: f64) {
    let bracket = Bracket::open();
    let start = Instant::now();
    let shelled = shell(operand, t).unwrap_or_else(|e| panic!("{what} shells: {e:?}"));
    let built = start.elapsed();
    let logged = cell_readings(&bracket.finish());
    assert_eq!(
        logged, 0,
        "{what}: the shell's log holds the cavity sweep's cell readings"
    );

    let faces: Vec<FaceKey> = shelled.naming.inner.iter().map(|&(twin, _)| twin).collect();
    let geometric = topo::geometric(&shelled.body, tol())
        .expect("tier 3's local battery passes the body the question is asked of");
    let windows =
        Side::windows_of(&geometric, faces, Which::First).expect("every cavity face has a window");
    let sweep = Sweep {
        bound: ClearanceBound::StrictlyPositive,
        band: geom_core::Band::linear(tol()).unwrap(),
        budgets: Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    };
    let start = Instant::now();
    let report = sweep.run(&windows, &windows, true, |_| {
        Err::<(), _>("no witness is sought".to_owned())
    });
    let swept = start.elapsed();
    assert!(
        matches!(report.verdict, BoundVerdict::Holds),
        "{what}: the cavity certifies embedded: {:?}",
        report.verdict
    );
    assert!(report.receipt.holds(), "{what}: the receipt adds up");
    assert_eq!(report.receipt.refused, 0, "{what}: nothing refused");
    println!(
        "[shell4] {what}: shell {built:?}, cavity sweep {swept:?}, {:?}",
        report.receipt
    );
}

#[test]
fn the_tube_holds() {
    holds("the tube", tube_at(0.4, 0.8, 0.6), 0.1);
}

#[test]
fn the_vessel_holds() {
    holds("the vessel", vessel_at(1.0, 2.0), 0.1);
    let at_sym = shell(vessel_at::<Sym<Interval>>(1.0, 2.0), 0.1);
    assert!(
        at_sym.is_ok(),
        "the Sym rebuild shells the vessel: {:?}",
        at_sym.err()
    );
}

/// Whether `operand` shells by `t` at `T`, and what the shell alone records: the
/// operand is finished before the record opens.
fn recorded<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(
    operand: Body<T>,
    t: f64,
) -> (bool, geom_core::k_stats::Recorded) {
    let operand = finished("the operand", operand, tol());
    let bracket = Bracket::open();
    let one = geom_core::WorkAllowance::ONE;
    let shelled = topo::shell(&operand, T::from_f64(t), tol(), one).is_ok();
    (shelled, bracket.finish())
}

/// **A cavity that passes the gate leaves nothing on the record, and one
/// that is refused leaves the battery it was asked through.** A tube's record
/// and a block's are the same at `f64` and at `Interval`, though the gate reads
/// each cavity at both; that a pass leaves nothing at either is
/// `topo::shell::passing_rows`'. The vessel whose void's cavity crosses its wall is
/// refused at both, before the shelled body's own finish. Its record holds tier 3's
/// battery, whose first reading is the session box's reach, and is the same at both.
/// Red where the two scalars' records of one shell differ. That a pass drops its
/// readings and a refusal keeps them is held by `passing_rows`, and not here.
#[test]
fn a_cavity_that_passes_leaves_nothing_and_a_refused_one_its_battery() {
    let side = (0.0, 1.0);
    let reach = geom_brep::SessionBoxRead::Reach.erased();
    let reaches = |record: &geom_core::k_stats::Recorded| {
        record
            .verdicts
            .iter()
            .filter(|v| v.predicate == reach)
            .count()
    };
    for (what, shells, at_f64, at_interval) in [
        (
            "the tube",
            true,
            recorded(tube_at::<f64>(0.4, 0.8, 0.6), 0.1),
            recorded(tube_at::<Interval>(0.4, 0.8, 0.6), 0.1),
        ),
        (
            "the block",
            true,
            recorded(brick::<f64>(side, side, side, tol()), 0.05),
            recorded(brick::<Interval>(side, side, side, tol()), 0.05),
        ),
        (
            "the vessel",
            false,
            recorded(vessel_with_void::<f64>(), 0.1),
            recorded(vessel_with_void::<Interval>(), 0.1),
        ),
    ] {
        assert_eq!([at_f64.0, at_interval.0], [shells; 2], "{what}");
        println!(
            "{what}: {} {} reaches, {} {} verdicts, {} {} escalations",
            reaches(&at_f64.1),
            reaches(&at_interval.1),
            at_f64.1.verdicts.len(),
            at_interval.1.verdicts.len(),
            at_f64.1.escalations.len(),
            at_interval.1.escalations.len()
        );
        assert_eq!(at_interval.1.verdicts, at_f64.1.verdicts, "{what}");
        assert!(at_interval.1.escalations.is_empty(), "{what}");
        assert!(shells || reaches(&at_f64.1) > 0, "{what}: the battery");
    }
}

/// **The corpus pot**: a revolved meridian of a foot, a spherical belly
/// and a mouth (`editor-core`'s `corpus/vessel.rs`, sealed here).
fn corpus_pot<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    let p = |x: f64, y: f64| Point2::new(x, y).map(T::from_f64);
    let (foot, mouth) = (p(4.0 / 64.0, 1.0 / 64.0), p(3.0 / 64.0, 8.0 / 64.0));
    let belly = profile::bulge_from_center(foot, mouth, p(0.0, 4.0 / 64.0), profile::ArcSweep::Ccw);
    revolved_about_y_at(
        vec![
            (p(0.0, 0.0), T::zero()),
            (p(4.0 / 64.0, 0.0), T::zero()),
            (foot, belly),
            (mouth, T::zero()),
            (p(0.0, 8.0 / 64.0), T::zero()),
        ],
        Revolution::Full,
        tol(),
    )
}

/// **The cone frustum** (`sf2b_interval_probe`'s): base radius `4/64`,
/// top `2/64`, height `8/64`.
fn cone_frustum<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    let v = |x: f64, y: f64| (Point2::new(x / 64.0, y / 64.0).map(T::from_f64), T::zero());
    revolved_about_y_at(
        vec![v(0.0, 0.0), v(4.0, 0.0), v(2.0, 8.0), v(0.0, 8.0)],
        Revolution::Full,
        tol(),
    )
}

/// **The klein elbow** (`torax_interval`'s): a disc of radius 0.275
/// revolved a quarter turn about an axis 1.2 off its centre.
fn klein_elbow<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    let p = |x: f64, y: f64| Point2::new(x, y).map(T::from_f64);
    let profile = Profile::new(
        SketchPlane::<T>::xy(),
        vec![bulge_loop(vec![
            (p(-0.275, 0.0), T::one()),
            (p(0.275, 0.0), T::one()),
        ])],
    )
    .validate(tol())
    .expect("the cross-section validates");
    let axis = RevolveAxis {
        origin: p(1.2, 0.0),
        dir: Vec2::new(0.0, -1.0).map(T::from_f64),
    };
    let quarter = Revolution::Partial(T::from_f64(-core::f64::consts::FRAC_PI_2));
    revolve(&profile, axis, quarter, tol())
        .expect("the elbow revolves")
        .body
        .into_body()
}

/// `what` shells Ok at `T`, the time printed.
fn shells<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(
    what: &str,
    body: Body<T>,
    t: f64,
) {
    let start = Instant::now();
    let r = shell(body, t);
    let elapsed = start.elapsed();
    let scalar = core::any::type_name::<T>();
    assert!(r.is_ok(), "{what} shells at {scalar}: {:?}", r.err());
    println!("[shell4] {what} at {scalar}: {elapsed:?}");
}

/// **Valid bodies shell at both certifying scalars**: the tube, and the
/// three whose cavities the engine once could not certify — the corpus
/// pot's sphere meeting its cylinder at a vertex, the cone frustum's
/// window, the klein elbow's spiric caps — at `Interval` and at the
/// `Sym` rebuild.
#[test]
fn valid_bodies_shell_at_both_certifying_scalars() {
    shells("the tube", tube_at::<Sym<Interval>>(0.4, 0.8, 0.6), 0.1);
    shells("the corpus pot", corpus_pot::<Interval>(), 1.0 / 128.0);
    shells("the corpus pot", corpus_pot::<Sym<Interval>>(), 1.0 / 128.0);
    shells("the cone frustum", cone_frustum::<Interval>(), 1.0 / 128.0);
    shells(
        "the cone frustum",
        cone_frustum::<Sym<Interval>>(),
        1.0 / 128.0,
    );
    shells("the klein elbow", klein_elbow::<Interval>(), 0.05);
    shells("the klein elbow", klein_elbow::<Sym<Interval>>(), 0.05);
}

/// **A one-face torus cut's cavity holds at `Interval`**
/// ([`one_face_torus_cut`]): its two torus faces meet along the whole
/// meridian, each closed on itself round the tube. Red if a face whose
/// loop goes round the tube has an unknown sheet; it holds with the ring
/// left free, so it does not say that the loop bounds it.
#[test]
fn a_one_face_torus_cuts_cavity_holds_across_its_meridian() {
    topo::shell(
        &one_face_torus_cut::<Interval>(),
        Interval::from_bounds(0.1, 0.1),
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the cavity shells at Interval");
}

/// **A cavity the engine cannot certify refuses `CavityUncertified`**,
/// never Ok and never with a witness: a cube of side 2 holding a ball of
/// radius 0.3 whose centre is 0.6 off the middle, dilated until the ball
/// stands off the eroded wall, at one point, by the middle of the run's
/// band. The gap is in the band whatever the certificate learns to read.
/// The two faces share nothing. The cavity's question walks on where their
/// bracket stalls in the band, and names that gap once its walk has come to
/// nothing on the pair. Red if a cavity left undecided is inserted, or if the
/// walk's own bound is named.
#[test]
fn a_cavity_the_engine_cannot_certify_refuses_uncertified() {
    let band = geom_core::Band::linear(tol()).expect("the run's band");
    let gap = 0.5 * (band.zero() + band.escalate());
    let at = |x: f64| Interval::from_bounds(x, x);
    let centre = geom_core::Vec3::new(at(0.1), at(0.07), at(0.6));
    let ball = sweep::test_support::ball_poled_y(at(0.3), centre, tol());
    let side = (-1.0, 1.0);
    let got = shell(
        with_void(brick(side, side, side, tol()), ball),
        0.5 * (0.1 - gap),
    );
    assert!(
        matches!(
            got,
            Err(ShellError::CavityUncertified {
                refusal: topo::clearance::EngineRefusal::BandGap { near: None, .. },
            })
        ),
        "a gap of {gap:e} m, in the band: {:?}",
        got.map(|_| ())
    );
}
