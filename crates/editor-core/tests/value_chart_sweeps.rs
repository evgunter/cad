//! **The value chart over whole sweeps** (D10 `[placement.values]`):
//! a copy hung under a plate the chart reads through every tilt short of
//! the pole, every orientation written backwards against a level plate,
//! a source face on no axis of its own, and the door's count of the
//! slides a rest leaves. Each row prints what it saw; the asserts are
//! the claims.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use editor_core::Dimension;
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::{
    CapEnd, Coord, DocumentId, EvalOptions, Formula, LeverRefusal, MateFault, Node, Operand,
    Orientation, Placed, ProfileDoc, RecipeNodeId, SignedAxis, StableName, TargetAxis,
};
use fixture::{head, head_at, insert, len, on_frame, solve};
use geom_core::Tol;

fn prism(doc: ProfileDoc, pts: Vec<(f64, f64)>, z: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(doc, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], vec![pts]);
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(z),
            slide: editor_core::straight(),
        },
    )
}

fn block(doc: ProfileDoc, x: f64, y: f64, z: f64) -> (ProfileDoc, RecipeNodeId) {
    prism(doc, vec![(0.0, 0.0), (x, 0.0), (x, y), (0.0, y)], z)
}

fn face(doc: &ProfileDoc, body: RecipeNodeId, at: [f64; 3], normal: [f64; 3]) -> StableName {
    let read = editor_core::test_support::plane_on(doc, body, at, normal, Tol::witness()).read;
    let Operand::Pose(def) = read else {
        panic!("a plane read: {read:?}")
    };
    let PoseDef::Plane {
        face: Operand::Select { names, .. },
    } = *def
    else {
        panic!("a plane of one face")
    };
    names[0].clone()
}

type Out = Result<geom_core::RigidMotion<f64>, String>;

/// Write the bundle through the door and solve; any refusal as text.
fn place(doc: ProfileDoc, placement: RecipeNodeId, placed: Placed) -> (Out, ProfileDoc) {
    let (poses, doc) = solved(doc, placement, placed);
    let poses = match poses {
        Ok(poses) => poses,
        Err(e) => return (Err(e), doc),
    };
    let out = match poses.fault(placement) {
        Some(f) => Err(format!("fault: {f} [{f:?}]")),
        None => poses
            .placement(&doc, placement)
            .map_err(|e| format!("unplaced: {e:?}")),
    };
    (out, doc)
}

/// Write the bundle through the door and solve; a door's refusal as text.
fn solved(
    doc: ProfileDoc,
    placement: RecipeNodeId,
    placed: Placed,
) -> (Result<editor_core::SolvedPoses, String>, ProfileDoc) {
    let mut doc = doc;
    for edit in fixture::bundle_edits(&doc, placement, placed.bundle()) {
        match editor_core::apply(&doc, &edit, Tol::witness()) {
            Ok(a) => doc = a.doc,
            Err(e) => return (Err(format!("door: {e}")), doc),
        }
    }
    (
        Ok(solve(&doc, &EvalOptions::default(), Tol::witness())),
        doc,
    )
}

fn ori(x: SignedAxis, z: SignedAxis) -> Orientation {
    Orientation::new(x, z).unwrap()
}

fn lin(f: &geom_core::RigidMotion<f64>, v: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|r| {
        (0..3)
            .map(|c| f.linear().to_cols_array()[c][r] * v[c])
            .sum()
    })
}

fn apply(f: &geom_core::RigidMotion<f64>, p: [f64; 3]) -> [f64; 3] {
    let moved = lin(f, p);
    [0, 1, 2].map(|r| f.origin().to_array()[r] + moved[r])
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn dist(a: &geom_core::RigidMotion<f64>, b: &geom_core::RigidMotion<f64>) -> f64 {
    (0..3)
        .map(|i| (a.origin().to_array()[i] - b.origin().to_array()[i]).abs())
        .chain((0..3).flat_map(|c| {
            (0..3).map(move |r| {
                (a.linear().to_cols_array()[c][r] - b.linear().to_cols_array()[c][r]).abs()
            })
        }))
        .fold(0.0, f64::max)
}

/// A floor turned by `moves`, a unit box resting on it by its bottom.
/// Returns the floor's top normal and a point on it in the world (the
/// floor's own frame is read off a bare copy at the same moves).
fn on_floor(
    moves: Vec<(Coord<editor_core::Operand>, Formula)>,
    values: Vec<(Coord<editor_core::Operand>, Formula)>,
    orient: Orientation,
    direction: bool,
) -> Out {
    let doc = ProfileDoc::empty(DocumentId::derive("r1-floor"), Tol::witness());
    let (doc, body) = block(doc, 1.0, 1.0, 1.0);
    let (doc, floor, _) = fixture::floor(doc, moves);
    let (doc, placement) = insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(body))),
    );
    let bottom = fixture::fname(
        body,
        editor_core::test_support::cap_role(&doc, body, CapEnd::Start, geom_core::Tol::witness()),
    );
    let mut mate = if direction {
        // A direction mate: the bottom's normal (`−z`) opposed to the
        // floor's (`+z`), so the copy stands upright as the plane rest
        // stands it.
        fixture::opposed(
            RoleRead::through(fixture::plane(head(bottom)), PoseRole::Normal),
            RoleRead::through(floor, PoseRole::Normal),
        )
    } else {
        fixture::opposed(fixture::plane(head(bottom)), floor)
    };
    mate.sensed = Some(editor_core::Sensed {
        sense: editor_core::MateSense::Opposed,
        orient,
    });
    place(
        doc,
        placement,
        Placed {
            mates: vec![mate],
            values,
        },
    )
    .0
}

fn rx(t: f64) -> Vec<(Coord<editor_core::Operand>, Formula)> {
    vec![(Coord::Spin(Some(TargetAxis::X)), fixture::ang(t))]
}

/// The floor's up normal at `rx(t)`: R_x(t)·z.
fn up_x(t: f64) -> [f64; 3] {
    [0.0, -t.sin(), t.cos()]
}

/// P1: every bundle pins its copy, so the settle's count dispatch only
/// ever sees as many slides as the mate leaves: fewer refuse at the door.
/// **A rest written with one slide refuses at the door**, level or
/// tilted, mated by a plane or by a direction: a plane leaves two slides
/// and a direction three, and the one unwritten is named.
///
/// *Breaks if* the door admits a bundle short of pinning its copy.
#[test]
fn a_rest_written_with_one_slide_refuses_at_the_door() {
    let x = |v| (Coord::slide(TargetAxis::X), len(v));
    let sp = (Coord::SPIN, Formula::zero(Dimension::Angle));
    for t in [0.0, 0.5] {
        for direction in [false, true] {
            let got = on_floor(
                rx(t),
                vec![x(3.0), sp.clone()],
                Orientation::IDENTITY,
                direction,
            );
            assert!(
                matches!(&got, Err(e) if e.starts_with("door:") && e.contains("unwritten")),
                "t={t} direction={direction}: {got:?}"
            );
        }
    }
}

/// The boss hung under a plate tilted by a chain (as in the PR's row),
/// generalised: any chain, any orientation.
fn hung(
    chain: Vec<(Coord<editor_core::Operand>, Formula)>,
    orient: Orientation,
    values: Vec<(Coord<editor_core::Operand>, Formula)>,
) -> Out {
    let (doc, placement, placed) = hung_bundle(chain, orient, values);
    place(doc, placement, placed).0
}

/// [`hung`]'s document, its placement and the bundle to write on it.
fn hung_bundle(
    chain: Vec<(Coord<editor_core::Operand>, Formula)>,
    orient: Orientation,
    values: Vec<(Coord<editor_core::Operand>, Formula)>,
) -> (ProfileDoc, RecipeNodeId, Placed) {
    let doc = ProfileDoc::empty(DocumentId::derive("value-chart-sweep-hung"), Tol::witness());
    let (doc, plate) = block(doc, 20.0, 10.0, 2.0);
    let (doc, boss) = block(doc, 1.0, 1.0, 1.0);
    let bottom = face(&doc, plate, [10.0, 5.0, 0.0], [0.0, 0.0, -1.0]);
    let (doc, b) = fixture::in_world_by(doc, plate, Placed::unmated(chain).values);
    let (doc, placement) = insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(boss))),
    );
    let top = fixture::fname(
        boss,
        editor_core::test_support::cap_role(&doc, boss, CapEnd::End, geom_core::Tol::witness()),
    );
    let mut mate = fixture::rest(head(top), head_at(b, bottom));
    mate.sensed = Some(editor_core::Sensed {
        sense: editor_core::MateSense::Opposed,
        orient,
    });
    (
        doc,
        placement,
        Placed {
            mates: vec![mate],
            values,
        },
    )
}

fn std_values_for(o: Orientation) -> Vec<(Coord<editor_core::Operand>, Formula)> {
    let j = o.z().index();
    let mut v: Vec<(Coord<editor_core::Operand>, Formula)> = TargetAxis::ALL
        .into_iter()
        .filter(|a| a.index() != j)
        .zip([10.0, 0.0])
        .map(|(a, by)| (Coord::slide(a), len(by)))
        .collect();
    v.push((Coord::SPIN, Formula::zero(Dimension::Angle)));
    v
}

/// **A plate swept through all but the pole moves its hung copy
/// continuously**: the plate's tilt from −(π−δ) to π−δ about `x`, `y`
/// and an oblique chain, under five orientations; between steps the
/// copy's frame moves by at most the lever times the step, and nothing
/// refuses outside the pole band: a station that lands within δ of an
/// orientation's pole refuses `Backwards`, as the band says it must.
///
/// *Breaks if* the chart has a branch short of the pole (a jump), or
/// refuses short of its band.
#[test]
fn a_plate_swept_through_all_but_the_pole_moves_its_hung_copy_continuously() {
    plate_sweep(
        &[
            Orientation::IDENTITY,
            ori(SignedAxis::PlusY, SignedAxis::PlusZ),
            ori(SignedAxis::MinusX, SignedAxis::PlusZ),
            ori(SignedAxis::PlusX, SignedAxis::PlusY),
            ori(SignedAxis::PlusZ, SignedAxis::MinusX),
        ],
        &["x", "y", "oblique"],
        400,
    );
}

/// **The plate sweep, at a few stations**: the fast set's twin of
/// [`a_plate_swept_through_all_but_the_pole_moves_its_hung_copy_continuously`],
/// two orientations about the oblique chain in sixteen steps.
///
/// *Breaks if* as the full sweep, wherever a jump is as wide as a step.
#[test]
fn a_plate_swept_at_a_few_stations_moves_its_hung_copy_continuously() {
    plate_sweep(
        &[
            Orientation::IDENTITY,
            ori(SignedAxis::PlusZ, SignedAxis::MinusX),
        ],
        &["oblique"],
        16,
    );
}

/// **A slid copy's pole verdict moves with its slide**: the boss hung
/// under the plate tilted to a chord `τ` short of its pole, written with
/// a slide of 10 or of 10⁴ along `x`. The bundle's arm sums the written
/// slides (`[placement.values]`, "written slides included"), so the
/// conditioning refuses within `2·arm/R`: `τ` sits between the edge the
/// short slide's arm sets (its pole verdict's or its conditioning's,
/// whichever is wider) and the long slide's conditioning edge, at the
/// run's ε. The short slide places; the long one refuses `Backwards`,
/// or, where its arm passes the run's rounding reach (ε 1e-12), as its
/// lever, since no orientation clears it there.
/// *Breaks if* the arm leaves the written slides out, which levers the
/// long slide's verdict over the copy's reach alone, so it places.
#[test]
fn a_slid_copys_pole_verdict_moves_with_its_slide() {
    let band = geom_core::predicate::Band::linear(Tol::witness()).expect("a band");
    let k_eps = band.escalate();
    let edge = |arm: f64| geom_core::test_support::least_turn_band_edge(Tol::witness(), arm);
    // The copy's arm without its slides is about 23 (the boss at x = 10
    // under a plate whose reach is 20 × 10 × 2).
    let arm = |slide: f64| 23.0 + slide;
    let short = (k_eps / arm(10.0)).max(edge(arm(10.0)));
    let long = edge(arm(1e4)).min(2.0);
    let tau = (short * long).sqrt();
    assert!(short < tau && tau < long, "{short:e} < {tau:e} < {long:e}");
    let chain = vec![(
        Coord::Spin(Some(TargetAxis::X)),
        fixture::ang(std::f64::consts::PI - tau),
    )];
    let values = |slide: f64| {
        vec![
            (Coord::slide(TargetAxis::X), len(slide)),
            (Coord::slide(TargetAxis::Y), len(0.0)),
            (Coord::SPIN, Formula::zero(Dimension::Angle)),
        ]
    };
    let placed = hung(chain.clone(), Orientation::IDENTITY, values(10.0));
    assert!(
        placed.is_ok(),
        "the short slide places at τ = {tau:e}: {placed:?}"
    );
    let (doc, placement, placed) = hung_bundle(chain, Orientation::IDENTITY, values(1e4));
    let poses = solved(doc, placement, placed)
        .0
        .unwrap_or_else(|e| panic!("{e}"));
    let refused = poses.fault(placement);
    // Where the long slide's arm passes the run's rounding reach (at ε
    // 1e-12), no orientation clears its conditioning: the lever's
    // refusal, naming none. Elsewhere it is the pole band's.
    if arm(1e4) > Tol::witness().rounding_reach().get() {
        assert!(
            matches!(refused, Some(MateFault::Unleverable { refusal, .. })
                if matches!(**refusal, LeverRefusal::PastRoundingReach { .. })),
            "the long slide refuses past the rounding reach at τ = {tau:e}: {refused:?}"
        );
    } else {
        assert!(
            matches!(refused, Some(MateFault::Backwards { .. })),
            "the long slide refuses backwards at τ = {tau:e}: {refused:?}"
        );
    }
}

/// **An exactly backwards copy past the rounding reach refuses as its
/// lever, naming no orientation**: the boss hung under the unturned
/// plate, written `x: +x, z: −z`, so its mated direction lies exactly on
/// the least turn's pole, slid `10⁴` along `x`. Its arm, about `10⁴`, is
/// about twice the run's rounding reach at `ε` 1e-12, so even the
/// orientation nearest the target levers the turn past it (a chord of 2):
/// the placement refuses `PastRoundingReach`, and so does writing the
/// orientation nearest. Where the arm is short of the reach (`ε` 1e-9,
/// 1e-6) it is the pole band's, `Backwards`, naming an orientation that
/// places.
/// *Breaks if* a turn refused at its pole is reported as the pole band's
/// without asking whether any orientation clears its conditioning.
#[test]
fn an_exactly_backwards_copy_past_the_rounding_reach_refuses_as_its_lever() {
    let backwards = ori(SignedAxis::PlusX, SignedAxis::MinusZ);
    let values = || {
        vec![
            (Coord::slide(TargetAxis::X), len(1e4)),
            (Coord::slide(TargetAxis::Y), len(0.0)),
            (Coord::SPIN, Formula::zero(Dimension::Angle)),
        ]
    };
    let fault = |orient| {
        let (doc, placement, placed) = hung_bundle(Vec::new(), orient, values());
        let poses = solved(doc, placement, placed)
            .0
            .unwrap_or_else(|e| panic!("{e}"));
        poses.fault(placement).cloned()
    };
    let past = |f: &Option<MateFault>| {
        matches!(f, Some(MateFault::Unleverable { refusal, .. })
            if matches!(**refusal, LeverRefusal::PastRoundingReach { .. }))
    };
    // The boss's own reach, about 23, and the slide.
    let arm = 23.0 + 1e4;
    let refused = fault(backwards);
    if arm > Tol::witness().rounding_reach().get() {
        assert!(
            past(&refused),
            "an exactly backwards copy past the reach refuses as its lever: {refused:?}"
        );
        let nearest = fault(Orientation::IDENTITY);
        assert!(
            past(&nearest),
            "the orientation nearest refuses past the reach too: {nearest:?}"
        );
    } else {
        let Some(MateFault::Backwards { write, .. }) = refused else {
            panic!("short of the reach, the pole band's: {refused:?}")
        };
        let placed = fault(write);
        assert!(
            placed.is_none(),
            "the orientation it names, {write}, places: {placed:?}"
        );
    }
}

/// The plate sweep under `orients`, about each of `axes`, in `steps`
/// steps from −(π−δ) to π−δ: no refusal outside the pole band, and no
/// step moving the copy by more than the lever times the step.
///
/// δ stays outside the pole band at the run's ε. The band refuses where
/// the least turn's lever `2·arm/chord` passes the run's rounding reach
/// (`RigidMotion::least_turn`), so its edge is at a chord of `2·arm/R`:
/// about 1.3e-5 at the default ε, and about 0.013 at ε 1e-12, for this
/// bundle's arm of about 33 (the lever of about 23 below, and its slide
/// of 10). δ is 1e-3, or twice the edge for an arm of 50 where that is
/// wider.
fn plate_sweep(orients: &[Orientation], axes: &[&str], steps: u32) {
    let delta = f64::max(
        1e-3,
        2.0 * geom_core::test_support::least_turn_band_edge(Tol::witness(), 50.0),
    );
    let mut report = Vec::new();
    for &o in orients {
        for &axis in axes {
            let chain = |t: f64| -> Vec<(Coord<editor_core::Operand>, Formula)> {
                match axis {
                    "x" => vec![(Coord::Spin(Some(TargetAxis::X)), fixture::ang(t))],
                    "y" => vec![(Coord::Spin(Some(TargetAxis::Y)), fixture::ang(t))],
                    _ => vec![
                        (Coord::Spin(Some(TargetAxis::Z)), fixture::ang(0.7)),
                        (Coord::Spin(Some(TargetAxis::X)), fixture::ang(t)),
                    ],
                }
            };
            let lo = -(std::f64::consts::PI - delta);
            let h = 2.0 * (std::f64::consts::PI - delta) / f64::from(steps);
            let mut last: Option<geom_core::RigidMotion<f64>> = None;
            let mut worst = 0.0_f64;
            let mut refusals = Vec::new();
            for k in 0..=steps {
                let t = lo + h * f64::from(k);
                match hung(chain(t), o, std_values_for(o)) {
                    Ok(f) => {
                        if let Some(l) = &last {
                            worst = worst.max(dist(&f, l) / h);
                        }
                        last = Some(f);
                    }
                    // A refusal in the pole band is the chart's answer: the
                    // orientation written backwards, within δ of a pole. Each
                    // orientation here puts its pole at a multiple of π/2, and
                    // a coarse grid lands in the band only where the run's
                    // band is wide (ε 1e-12: a station at 1.5666).
                    Err(e)
                        if e.contains("puts the copy's mated direction opposite")
                            && (-2..=2).any(|k| {
                                (t - f64::from(k) * std::f64::consts::FRAC_PI_2).abs() < delta
                            }) =>
                    {
                        last = None;
                    }
                    Err(e) => {
                        refusals.push(format!("{t:.4}: {}", &e[..e.len().min(90)]));
                        last = None;
                    }
                }
            }
            let line = format!(
                "{o} about {axis}: worst rate {worst:.2}/rad, {} refusals {:?}",
                refusals.len(),
                refusals.iter().take(3).collect::<Vec<_>>()
            );
            println!("{line}");
            report.push((worst, refusals.len(), line));
        }
    }
    // The lever is ~ 23 (the boss at x = 10 under a plate whose reach is
    // 20 × 10 × 2); a jump shows as a rate ≫ that.
    let bad: Vec<_> = report
        .iter()
        .filter(|(w, r, _)| *w > 40.0 || *r > 0)
        .map(|(_, _, l)| l.clone())
        .collect();
    assert!(bad.is_empty(), "jumps or refusals:\n{}", bad.join("\n"));
}

/// **Every orientation written backwards refuses, and its `write`
/// places**: under a level plate, of the 24 orientations each one
/// putting the boss's `z` on `−z` refuses `Backwards`, naming the
/// orientation `toward` picks, which then places the boss; every other
/// orientation places.
///
/// *Breaks if* the pole is answered, a refusal names an orientation that
/// still refuses, or an orientation short of the pole refuses.
#[test]
fn every_orientation_written_backwards_refuses_and_its_write_places() {
    let mut bad = Vec::new();
    for o in Orientation::all() {
        // The pole for this orientation is where O·z = −d, d the plate's
        // bottom's normal reversed = R·z. Level plate: pole iff O·z = −z.
        let level = hung(vec![], o, std_values_for(o));
        let backwards = o.z() == SignedAxis::MinusZ;
        match (&level, backwards) {
            (Err(e), true) if e.contains("Backwards") => {
                let w = o.toward(
                    geom_core::linalg::Vec3::new(0.0, 0.0, 1.0),
                    geom_core::linalg::Vec3::new(0.0, 0.0, 1.0),
                );
                println!("{o}: refuses, write {w}: {e}");
                if !e.contains(&format!("write: {w:?}")) {
                    bad.push(format!("{o}: the fault does not name {w:?}: {e}"));
                }
                if let Err(e2) = hung(vec![], w, std_values_for(w)) {
                    bad.push(format!("{o}: writing {w} still refuses: {e2}"));
                }
            }
            (Ok(_), false) => {}
            (Ok(f), true) => bad.push(format!(
                "{o}: backwards but placed at {:?}",
                f.origin().to_array()
            )),
            (Err(e), _) => bad.push(format!("{o}: refused {e}")),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **A wedge resting on its sloped face stays on a tilting floor**: the
/// source face on no axis of its own, under three orientations and each
/// pair of written slides, the floor tilted through 3 rad; where the
/// slides span, the wedge's slope lies on the floor, antiparallel, and
/// moves continuously with the tilt.
///
/// *Breaks if* the span check admits a pair that cannot place the
/// wedge, or the chart jumps on an oblique source.
#[test]
fn a_wedge_resting_on_its_sloped_face_stays_on_a_tilting_floor() {
    wedge_sweep(
        &[
            Orientation::IDENTITY,
            ori(SignedAxis::PlusY, SignedAxis::PlusZ),
            ori(SignedAxis::PlusX, SignedAxis::MinusY),
        ],
        &["x,y", "x,z", "y,z"],
        300,
    );
}

/// **The wedge sweep, at a few stations**: the fast set's twin of
/// [`a_wedge_resting_on_its_sloped_face_stays_on_a_tilting_floor`], one
/// orientation and each pair of slides, the floor tilted through 3 rad
/// in ten steps.
///
/// *Breaks if* as the full sweep, wherever a jump is as wide as a step.
#[test]
fn a_wedge_resting_at_a_few_stations_stays_on_a_tilting_floor() {
    wedge_sweep(
        &[ori(SignedAxis::PlusY, SignedAxis::PlusZ)],
        &["x,y", "x,z", "y,z"],
        10,
    );
}

/// **The wedge of the sweep rested by its slope on the floor tilted
/// `t` about `x`, by `values` under `o`**: where it stands, or the
/// refusal.
fn wedge_on_the_floor(
    t: f64,
    values: Vec<(Coord<editor_core::Operand>, Formula)>,
    o: Orientation,
) -> Out {
    let doc = ProfileDoc::empty(
        DocumentId::derive("value-chart-sweep-wedge"),
        Tol::witness(),
    );
    let (doc, wedge) = prism(doc, vec![(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)], 1.0);
    let slope = face(&doc, wedge, [2.0, 1.5, 0.5], [0.6, 0.8, 0.0]);
    let (doc, floor, _) = fixture::floor(doc, rx(t));
    let (doc, placement) = insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(wedge))),
    );
    let mut mate = fixture::opposed(fixture::plane(head(slope)), floor);
    mate.sensed = Some(editor_core::Sensed {
        sense: editor_core::MateSense::Opposed,
        orient: o,
    });
    place(
        doc,
        placement,
        Placed {
            mates: vec![mate],
            values,
        },
    )
    .0
}

/// **Where an oblique rest stands** (A11, `[placement.values]`: a
/// carried slide beside a mate oblique in the source's coordinates runs
/// along its part in what the mate leaves). The wedge's slope, whose
/// normal `(0.6, 0.8, 0)` is no axis of the wedge, rests on the floor
/// tilted `t`:
/// - with its slides `0` its origin stands where the mate seats it, the
///   plane's point nearest the target's origin: on the floor's normal
///   through the origin, the slope's 2.4 off the wedge's origin away;
/// - each slide moves it exactly its value, in the floor's plane: 0.5
///   more along `x` moves it 0.5. (The slides along `x` and `z` span
///   the plane: the slope's normal has a part along `y`.)
///
/// *Breaks if* a carried slide off the plane is read as the copy's
/// origin measured along it, which seats the zero off the normal and
/// steps a slide by more than its value.
#[test]
fn an_oblique_rest_stands_at_its_seat_and_steps_its_values() {
    let x = |v| (Coord::slide(TargetAxis::X), len(v));
    let z = |v| (Coord::slide(TargetAxis::Z), len(v));
    let sp = (Coord::SPIN, fixture::ang(0.3));
    let o = Orientation::IDENTITY;
    for t in [0.0, 0.7] {
        let up = up_x(t);
        let at = |vx: f64, vz: f64| -> [f64; 3] {
            wedge_on_the_floor(t, vec![x(vx), z(vz), sp.clone()], o)
                .unwrap_or_else(|e| panic!("t={t}: the rest places: {e}"))
                .origin()
                .to_array()
        };
        let zero = at(0.0, 0.0);
        let along = dot(zero, up);
        let off: f64 = (0..3)
            .map(|k| (zero[k] - up[k] * along).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(
            off < 1e-12 && (along.abs() - 2.4).abs() < 1e-12,
            "t={t}: the zero stands at {zero:?}, {off:e} off the floor's normal, {along} along it"
        );
        let (a, b) = (at(3.0, 4.0), at(3.5, 4.0));
        let step: Vec<f64> = (0..3).map(|k| b[k] - a[k]).collect();
        let norm = step.iter().map(|c| c * c).sum::<f64>().sqrt();
        let across = dot([step[0], step[1], step[2]], up);
        assert!(
            (norm - 0.5).abs() < 1e-12 && across.abs() < 1e-12,
            "t={t}: 0.5 more along x moves the copy {norm}, {across:e} off the plane"
        );
    }
}

/// The wedge sweep under `orients`, for each pair of written slides
/// named in `pairs`, the floor tilted from −1.5 to 1.5 rad in `steps`
/// steps: where the slides span, the slope lies on the floor,
/// antiparallel, and no step moves the wedge by more than the lever
/// times the step.
fn wedge_sweep(orients: &[Orientation], pairs: &[&str], steps: u32) {
    let mut bad = Vec::new();
    let run = wedge_on_the_floor;
    let x = |v| (Coord::slide(TargetAxis::X), len(v));
    let y = |v| (Coord::slide(TargetAxis::Y), len(v));
    let z = |v| (Coord::slide(TargetAxis::Z), len(v));
    let sp = (Coord::SPIN, fixture::ang(0.3));
    let h = 3.0 / f64::from(steps);
    for &o in orients {
        for (label, vals) in [
            ("x,y", vec![x(3.0), y(4.0), sp.clone()]),
            ("x,z", vec![x(3.0), z(4.0), sp.clone()]),
            ("y,z", vec![y(3.0), z(4.0), sp.clone()]),
        ]
        .into_iter()
        .filter(|(label, _)| pairs.contains(label))
        {
            // The pair spans what the plane leaves iff the copy's mated
            // direction, where the orientation puts it, has a component
            // along the axis the pair leaves out.
            let n = o.apply(geom_core::linalg::Vec3::new(0.6, 0.8, 0.0));
            let out = ["y,z", "x,z", "x,y"]
                .iter()
                .position(|p| p == &label)
                .expect("a pair of two slides");
            let admitted = [n.x, n.y, n.z][out] != 0.0;
            let mut last: Option<geom_core::RigidMotion<f64>> = None;
            let mut worst = 0.0_f64;
            let mut first = None;
            let mut placed = 0;
            for k in 0..=steps {
                let t = -1.5 + h * f64::from(k);
                match run(t, vals.clone(), o) {
                    Ok(f) => {
                        placed += 1;
                        // A point of the slope, `(4, 0, 0)`, on the floor's plane.
                        let off = dot(apply(&f, [4.0, 0.0, 0.0]), up_x(t));
                        let nrm = lin(&f, [0.6, 0.8, 0.0]);
                        let anti = dot(nrm, up_x(t)) + 1.0;
                        if off.abs() > 1e-9 || anti.abs() > 1e-9 {
                            bad.push(format!("{o} {label} t={t}: off {off:e} anti {anti:e}"));
                        }
                        if let Some(l) = &last {
                            worst = worst.max(dist(&f, l) / h);
                        }
                        last = Some(f);
                    }
                    Err(e) => {
                        if admitted || !e.contains("SlidesDoNotSpan") {
                            bad.push(format!("{o} {label} t={t}: refused {e}"));
                        }
                        if first.is_none() {
                            first = Some(format!("t={t}: {}", &e[..e.len().min(140)]));
                        }
                        last = None;
                    }
                }
            }
            if admitted && placed == 0 {
                bad.push(format!("{o} {label}: admitted, and placed nowhere"));
            }
            println!("wedge {o} {label}: worst rate {worst:.2}, first refusal {first:?}");
            if worst > 40.0 {
                bad.push(format!("wedge {o} {label}: jump rate {worst}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
