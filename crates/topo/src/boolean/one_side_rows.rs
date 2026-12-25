//! REVIEW ROWS (PR 11155, never merged): randomized hunts over
//! [`super::complex_side`] alone, and over whole booleans, a box against its
//! members. `ONE_SIDE_SEED` and `ONE_SIDE_N` set the draw.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Against, complex_side};
use crate::body::Body;
use crate::boolean::{BooleanResult, Operand};
use crate::stands::Strict;
use crate::entity::FaceKey;
use crate::face_boxes::Indexed;
use crate::test_support_fixtures::{FaceGeometry, prism_ops};
use geom_core::k_stats::Bracket;
use geom_core::test_support::members::{Draw, Off, Tally, off, trial};
use geom_core::{Band, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, Tol};

/// The parameter's symbol.
pub(super) const SYMBOL: u64 = 0x0115_5115;

/// How often the record leaves something open: its escalations, and the
/// candidates left unread.
fn open_in(log: &geom_core::k_stats::Recorded) -> usize {
    use geom_core::k_stats::{CandidateRead, MarkItem};
    let unread = |m: &&geom_core::k_stats::Mark| {
        matches!(m.item, MarkItem::Named(CandidateRead::Unread, _))
    };
    log.escalations.len() + log.marks.iter().filter(unread).count()
}

/// Whether `complex_side`'s ladder says an open search that left no
/// escalation: `(offers a point on the boundary, a later side)`.
pub fn an_open_search_on_no_margin() {
    let body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
    let face = body.faces().next().unwrap().0;
    let mut got = Vec::new();
    for (offers, then) in [(false, false), (true, false), (false, true), (true, true)] {
        let read = |()| crate::stands::open_on_no_margin(&body, face, offers, then);
        let log = Bracket::open();
        let side = read(());
        let log = log.finish();
        got.push((offers, then, side, open_in(&log)));
        eprintln!("NO MARGIN offers {offers} later side {then}: side {side} open {}", open_in(&log));
    }
    assert!(got.iter().all(|&(_, then, side, open)| side == then && (open > 0) == !then), "{got:?}");
}

/// Boxes that refuse: with something open, with nothing open where the middle
/// member refuses too, and with nothing open where it answers.
fn refusals<R>(n: &mut [usize; 3], half: f64, over_box: impl FnOnce() -> Option<R>, member: impl FnOnce() -> Option<R>, what: impl FnOnce() -> String) {
    let log = Bracket::open();
    let got = over_box();
    let log = log.finish();
    if got.is_none() {
        let quiet = Bracket::open();
        let at = if open_in(&log) > 0 { 0 } else if member().is_none() { 1 } else { 2 };
        drop(quiet);
        n[at] += 1;
        if at == 2 {
            eprintln!("REFUSED WITH NOTHING OPEN ±{half:e}: {}", what());
        }
    }
}

fn env(name: &str, or: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
}
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn over<R>(half: f64, read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget { max_terms: 64, max_degree: 8 };
    geom_core::sym::with_session(budget, || {
        read(Sym::param_over(
            ParamSymbol::new(SYMBOL),
            Interval::from_bounds(-half, half),
            -half,
            half,
        ))
    })
    .0
}

type Pose = (Vec<(Off, Off)>, (Off, Off));

/// A prism whose every coordinate may move with the parameter.
fn posed<T: crate::props::AtRestPolicy + Decide>(p: T, pose: &Pose) -> Body<T> {
    let (outline, (z0, z1)) = pose;
    let plain: Vec<(f64, f64)> = outline.iter().map(|&(x, y)| (x.0 + x.1, y.0 + y.1)).collect();
    let mut body = Body::<T>::new();
    prism_ops(
        &mut body,
        &plain,
        (0.0, 1.0),
        |x, y, z| {
            let i = plain.iter().position(|q| *q == (x, y)).unwrap();
            let (px, py) = outline[i];
            Point3::new(off(p, px), off(p, py), off(p, if z == 0.0 { *z0 } else { *z1 }))
        },
        FaceGeometry::Certified,
        Tol::witness(),
    );
    body
}

const STILL: fn(f64) -> Off = |x| (x, 0.0, 0.0);
/// A square with a slot let in from its top.
const SLOTTED: [(f64, f64); 8] = [
    (0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (2.5, 3.0), (2.5, 1.0), (2.0, 1.0), (2.0, 3.0), (0.0, 3.0),
];

/// `x` moved a little, or still.
fn place(d: &mut Draw, x: f64, tol: Tol) -> Off {
    let (at, c, k) = d.held_or_moved(x, tol);
    (at, c.clamp(-1e-3, 1e-3), k * d.pick(&[1.0, 1.0, 0.3]))
}

fn rect(x: (Off, Off), y: (Off, Off)) -> Vec<(Off, Off)> {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// Every side read of the complex's points at a member: `(in, out)` seen.
fn seen(body: &Body<f64>, faces: &[FaceKey], other: &Body<f64>) -> (bool, bool) {
    let quiet = Bracket::open();
    let mut got = (false, false);
    for (_, q) in crate::stands::every_point(body, faces, band()) {
        match crate::solid_contain::point_in_solid(other, q, band(), Tol::witness()) {
            Ok(crate::solid_contain::SolidContainment::In) => got.0 = true,
            Ok(crate::solid_contain::SolidContainment::Out) => got.1 = true,
            _ => {}
        }
    }
    drop(quiet);
    got
}

macro_rules! side {
    ($p:expr, $a:expr, $b:expr, $rot:expr, $one:expr) => {{
        let building = Bracket::open();
        let (body, other) = (posed($p, $a), posed($p, $b));
        let mut faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
        let n = faces.len();
        faces.rotate_left($rot % n);
        if $one {
            faces.truncate(1);
        }
        drop(building);
        let other = Indexed::fresh(&other, band());
        match complex_side(&body, &faces, (&other, Operand::B), band(), Tol::witness()) {
            Ok(Against::Off(side)) => Some(Some(side)),
            Ok(Against::NoSide) => Some(None),
            _ => None,
        }
    }};
}

/// The question alone. The premise is read at each pose's members: a pose
/// that breaks it is set aside and counted.
pub fn hunt_alone() {
    let tol = Tol::witness();
    let seed = env("ONE_SIDE_SEED", 1);
    let mut d = Draw(0xA11E_0000 + seed);
    let (mut kept, mut broken) = (Tally::default(), Tally::default());
    let (mut on_but_off, mut aside) = (Vec::new(), 0);
    let mut shut = [0_usize; 3];
    let mut said = [0_usize; 3];
    // Of the poses that cross: refused, certified, certified wrongly.
    let mut leaf = [0_usize; 3];
    for _ in 0..env("ONE_SIDE_N", 300) {
        let half = d.half(tol).min(1e-3);
        let lattice = [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0];
        let span = |d: &mut Draw| {
            let i = d.pick(&[0_usize, 1, 2, 3, 4, 5]);
            let j = d.pick(&[1_usize, 1, 2, 3]);
            (place(d, lattice[i], tol), place(d, lattice[(i + j).min(6)], tol))
        };
        let (x, y) = (span(&mut d), span(&mut d));
        let z = (place(&mut d, d_z(0), tol), place(&mut d, d_z(1), tol));
        let piece: Pose = (rect(x, y), z);
        let slot = place(&mut d, 0.0, tol);
        let mut around: Vec<(Off, Off)> = SLOTTED
            .iter()
            .map(|&(x, y)| {
                let x = if x == 2.0 || x == 2.5 { (x, slot.1, slot.2) } else { STILL(x) };
                (x, STILL(y))
            })
            .collect();
        around.rotate_left(d.pick(&[0, 1, 2, 3, 4, 5, 6, 7]));
        let around: Pose = (around, d.pick(&[
            (STILL(0.0), STILL(1.0)), (STILL(-1.0), STILL(2.0)), (STILL(0.0), STILL(2.0)),
        ]));
        let (rot, one) = (d.pick(&[0_usize, 1, 2, 3, 4, 5]), d.pick(&[true, false]));
        let what = || format!("piece {piece:?} in {around:?} rot {rot} one {one} ±{half:e}");
        // The premise, at members.
        let mut got = (false, false);
        for k in -6..=6 {
            let p = half * f64::from(k) / 6.0;
            let quiet = Bracket::open();
            let (body, other) = (posed(p, &piece), posed(p, &around));
            drop(quiet);
            let mut faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
            let n = faces.len();
            faces.rotate_left(rot % n);
            if one {
                faces.truncate(1);
            }
            let at = seen(&body, &faces, &other);
            got = (got.0 || at.0, got.1 || at.1);
        }
        let holds = got != (true, true);
        aside += usize::from(!holds);
        let tally = if holds { &mut kept } else { &mut broken };
        let quiet = Bracket::open();
        let boxed = over(half, |p| side!(p, &piece, &around, rot, one));
        let open = !quiet.finish().escalations.is_empty();
        if let (Some(s), false) = (boxed, open) {
            said[match s { Some(Strict::In) => 0, None => 1, Some(Strict::Out) => 2 }] += 1;
            if s.is_none() && got != (false, false) {
                on_but_off.push(what());
            }
        }
        if !holds {
            // What a leaf would certify wrongly: the box answers clean with
            // the middle member's record, and some member reads otherwise.
            let of = |p: f64| {
                let log = Bracket::open();
                let got = side!(p, &piece, &around, rot, one);
                (got, log.finish().verdicts)
            };
            let log = Bracket::open();
            let got = over(half, |p| side!(p, &piece, &around, rot, one));
            let log = log.finish();
            let certifies = got.is_some() && log.escalations.is_empty() && of(0.0) == (got, log.verdicts);
            let wrong = (-6..=6).any(|k| {
                let member = of(half * f64::from(k) / 6.0).0;
                member.is_some() && member != got
            });
            leaf[usize::from(certifies)] += 1;
            leaf[2] += usize::from(certifies && wrong);
        }
        refusals(&mut shut, half, || over(half, |p| side!(p, &piece, &around, rot, one)), || side!(0.0, &piece, &around, rot, one), what);
        trial(
            tally,
            (half, tol),
            |_| over(half, |p| side!(p, &piece, &around, rot, one)),
            |p| side!(p, &piece, &around, rot, one),
            what,
        );
    }
    eprintln!("REFUSED: open, as the member, alone: {shut:?}");
    eprintln!("CROSSING POSES: leaves refused, certified, certified wrongly: {leaf:?}");
    eprintln!("ALONE seed {seed}: premise holds {kept:?}\n  premise broken ({aside}) {broken:?}\n  said {said:?} on-but-off {on_but_off:?}");
    assert_eq!((kept.wrong, kept.refused, kept.parted, on_but_off.len()), (0, 0, 0, 0), "seed {seed}: {:?}", kept.shown);
}
const fn d_z(i: usize) -> f64 {
    [0.0, 1.0][i]
}

fn finished<T: Decide + crate::props::AtRestPolicy>(body: Body<T>) -> T::Finished {
    let mut body = body;
    crate::test_support_fixtures::describe_as_intersections(&mut body, Tol::witness());
    crate::test_support::finished("posed", body, Tol::witness())
}

type Shape = (usize, usize, usize, usize);
fn shape<T: Decide + crate::props::AtRestPolicy>(b: &Body<T>) -> Shape {
    (b.shells().count(), b.faces().count(), b.edges().count(), b.vertices().count())
}

macro_rules! op {
    ($p:expr, $op:expr, $a:expr, $b:expr, $peg:expr) => {{
        let tol = Tol::witness();
        let building = Bracket::open();
        let p = $p;
        let (a, b) = (finished(posed(p, $a)), finished(posed(p, $b)));
        let a = match $peg {
            None => Some(a),
            Some(peg) => match crate::subtract(&a, &finished(posed(p, peg)), tol) {
                Ok(BooleanResult::Body(cut)) => Some(cut.body),
                _ => None,
            },
        };
        drop(building);
        a.and_then(|a| {
            let read = match $op {
                0 => crate::union(&a, &b, tol),
                1 => crate::intersect(&a, &b, tol),
                _ => crate::subtract(&a, &b, tol),
            };
            match read {
                Ok(BooleanResult::Body(r)) => Some(shape(&r.body)),
                Ok(_) => Some((0, 0, 0, 0)),
                Err(_) => None,
            }
        })
    }};
}

fn drive(name: &str, mut draw: impl FnMut(&mut Draw) -> (Pose, Pose, Option<Pose>)) {
    let tol = Tol::witness();
    let seed = env("ONE_SIDE_SEED", 1);
    let mut d = Draw(0xB001_0000 + seed);
    let mut tally = Tally::default();
    let mut shut = [0_usize; 3];
    for _ in 0..env("ONE_SIDE_N", 60) {
        let half = d.pick(&[1e-9, 1e-8, 1e-6, 1e-4, 1e-3]);
        let (a, b, peg) = draw(&mut d);
        let op = d.pick(&[0, 1, 2]);
        refusals(&mut shut, half, || over(half, |p| op!(p, op, &a, &b, peg.as_ref())), || op!(0.0, op, &a, &b, peg.as_ref()), || format!("op {op} {a:?} {b:?}"));
        trial(
            &mut tally,
            (half, tol),
            |_| over(half, |p| op!(p, op, &a, &b, peg.as_ref())),
            |p| op!(p, op, &a, &b, peg.as_ref()),
            || format!("op {op} {a:?} {b:?} peg {peg:?} ±{half:e}"),
        );
    }
    eprintln!("REFUSED: open, as the member, alone: {shut:?}");
    eprintln!("{name} seed {seed}: {tally:?}");
    assert_eq!((tally.wrong, tally.refused, tally.parted), (0, 0, 0), "{name} {seed}: {:?}", tally.shown);
}

/// A plate with a square hole, or a slot, cut across: the section's roles.
pub fn hunt_cut_plates() {
    let tol = Tol::witness();
    drive("PLATES", |d| {
        let plate: Pose = (
            rect((STILL(0.0), STILL(3.0)), (STILL(0.0), STILL(3.0))),
            (STILL(0.0), STILL(1.0)),
        );
        let (at_x, at_y) = (d.pick(&[1.0, 0.5, 1.5]), d.pick(&[1.0, 0.5, 1.5]));
        let (x, y) = (place(d, at_x, tol), place(d, at_y, tol));
        let side = d.pick(&[0.5, 1.0]);
        let peg: Pose = (
            rect((x, (x.0 + side, x.1, x.2)), (y, (y.0 + side, y.1, y.2))),
            (STILL(-1.0), STILL(2.0)),
        );
        let slab: Pose = (
            rect((STILL(-10.0), STILL(10.0)), (STILL(-10.0), STILL(10.0))),
            (STILL(-5.0), place(d, 0.5, tol)),
        );
        (plate, slab, Some(peg))
    });
}

/// Two prisms, one beside, in or flush in the other: the uncut shells.
pub fn hunt_uncut_shells() {
    let tol = Tol::witness();
    drive("SHELLS", |d| {
        let around: Pose = (
            SLOTTED.iter().map(|&(x, y)| (STILL(x), STILL(y))).collect(),
            (STILL(0.0), STILL(1.0)),
        );
        let (x, y, z) = match d.pick(&[0, 1, 2, 3]) {
            // In the slot, flush on a wall or its floor.
            0 => ((2.0, 2.5), (1.0, 2.0), (0.25, 0.75)),
            1 => ((2.1, 2.5), (1.5, 2.0), (0.25, 0.75)),
            // In the material, off or flush.
            2 => ((0.5, 1.5), (0.5, 1.5), (0.0, 1.0)),
            _ => ((0.0, 2.0), (0.0, 1.0), (0.25, 0.75)),
        };
        let piece: Pose = (
            rect((place(d, x.0, tol), place(d, x.1, tol)), (place(d, y.0, tol), place(d, y.1, tol))),
            (place(d, z.0, tol), place(d, z.1, tol)),
        );
        (around, piece, None)
    });
}

/// `stands::witness_insides`, the ladder's other reader, over two shells of
/// one body flush on every wall: a candidate it passes undecided over the
/// box is superseded, and its verdicts at a member are on the member's
/// record. Counts the boxes that answer clean and part.
pub fn hunt_result_sort() {
    use crate::stands::{Insides, ShellRead, witness_insides};
    let tol = Tol::witness();
    let mut d = Draw(0x5017_0000 + env("ONE_SIDE_SEED", 1));
    let mut tally = Tally::default();
    fn read<T: Decide + crate::props::AtRestPolicy>(p: T, slot: Off, rot: usize) -> Option<Vec<bool>> {
        let building = Bracket::open();
        let mut around: Vec<(Off, Off)> = SLOTTED
            .iter()
            .map(|&(x, y)| {
                let x = if x == 2.0 || x == 2.5 { (x, slot.1, slot.2) } else { STILL(x) };
                (x, STILL(y))
            })
            .collect();
        around.rotate_left(rot);
        let mut body = Body::<T>::new();
        for (z0, z1) in [(-1.0, 1.0), (0.0, 0.5)] {
            let plain: Vec<(f64, f64)> = around.iter().map(|&(x, y)| (x.0 + x.1, y.0)).collect();
            prism_ops(
                &mut body,
                &plain,
                (z0, z1),
                |x, y, z| {
                    let i = plain.iter().position(|q| *q == (x, y)).unwrap();
                    Point3::new(off(p, around[i].0), off(p, around[i].1), T::from_f64(z))
                },
                FaceGeometry::Certified,
                Tol::witness(),
            );
        }
        let reads: Vec<ShellRead<'_, T>> = body
            .shells()
            .map(|(s, _)| ShellRead::of(&body, s, band(), Tol::witness(), None).unwrap())
            .collect();
        drop(building);
        match witness_insides(1, &reads, &|_| true, band(), Tol::witness()) {
            Insides::Read(inside) => Some(inside),
            _ => None,
        }
    }
    for _ in 0..env("ONE_SIDE_N", 100) {
        let half = d.half(tol).min(1e-3);
        let slot = (0.0, d.near(tol).clamp(-1e-3, 1e-3), d.pick(&[0.0, 1.0, -1.0]));
        let rot = d.pick(&[0, 1, 2, 3, 4, 5, 6, 7]);
        trial(
            &mut tally,
            (half, tol),
            |_| over(half, |p| read(p, slot, rot)),
            |p| read(p, slot, rot),
            || format!("{slot:?} rot {rot} ±{half:e}"),
        );
    }
    eprintln!("RESULT SORT: {tally:?}");
}

/// Where a tooth of the comb touches the plate: under each corner and each
/// edge's middle of its top face, and under the centroid of its second corner
/// triple. The first triple's centroid, `x = 2`, is over a valley.
const RIDGES: [f64; 10] = [0.0, 0.875, 1.5, 1.75, 2.125, 2.5, 2.75, 8.5 / 3.0, 2.9, 3.0];

/// A plate whose slot's floor stands at `y = 1 + p`, its top face, and a comb
/// resting on that face along [`RIDGES`]. The comb crosses the plate nowhere:
/// every point of the face off it is outside it.
fn resting<T: Decide + crate::props::AtRestPolicy>(p: T, rot: usize) -> (Body<T>, FaceKey, Body<T>) {
    let tol = Tol::witness();
    let k = T::from_f64;
    let mut plate = [
        (0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (2.5, 3.0), (2.5, 1.0), (1.75, 1.0), (1.75, 3.0), (0.0, 3.0),
    ];
    plate.rotate_left(rot);
    let mut body = Body::<T>::new();
    let ops = prism_ops(
        &mut body,
        &plate,
        (-1.0, 0.0),
        |x, y, z| Point3::new(k(x), if y == 1.0 { k(y) + p } else { k(y) }, k(z)),
        FaceGeometry::Certified,
        tol,
    );
    let mut comb: Vec<(f64, f64)> = Vec::new();
    for (i, &x) in RIDGES.iter().enumerate() {
        comb.push((x, 0.0));
        if let Some(&next) = RIDGES.get(i + 1) {
            comb.push(((x + next) / 2.0, 0.3));
        }
    }
    comb.extend([(4.0, 0.5), (4.0, 1.0), (-1.0, 1.0), (-1.0, 0.5)]);
    let mut other = Body::<T>::new();
    prism_ops(
        &mut other,
        &comb,
        (-4.0, 1.0),
        |x, z, w| Point3::new(k(x), k(-w), k(z)),
        FaceGeometry::Certified,
        tol,
    );
    (body, ops.seed.face, other)
}

/// **`On` rests on the point a face was read at.** Prints what the box and
/// its members read of the plate's top face against the comb, and what
/// booleans of the two come to at members.
pub fn on_rests_on_the_point_read() {
    fn read<T: Decide + geom_core::Bounds + crate::props::AtRestPolicy>(p: T, rot: usize) -> (Option<Option<Strict>>, usize, usize) {
        let building = Bracket::open();
        let (body, top, other) = resting(p, rot);
        drop(building);
        let other = Indexed::fresh(&other, band());
        let log = Bracket::open();
        let got = match complex_side(&body, &[top], (&other, Operand::B), band(), Tol::witness()) {
            Ok(Against::Off(side)) => Some(Some(side)),
            Ok(Against::NoSide) => Some(None),
            _ => None,
        };
        let log = log.finish();
        (got, log.verdicts.len(), open_in(&log))
    }
    for half in [1e-6, 1e-3] {
        for rot in 0..8 {
            let boxed = over(half, |p| read(p, rot));
            let members = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|f| read(f * half, rot).0);
            let ((said, _, open), wrong) = (boxed, members.iter().any(|m| *m != boxed.0));
            assert!(open > 0 || said.is_none() || !wrong, "±{half:e} rot {rot}: closed over another answer");
            eprintln!("RIDGES ±{half:e} rot {rot}: box (side, verdicts, open) {boxed:?} members {members:?}");
        }
    }
    let tol = Tol::witness();
    for p in [-1e-3, 0.0, 1e-3] {
        let (a, _, b) = resting(p, 0);
        let (a, b) = (finished(a), finished(b));
        for (name, r) in [
            ("union", crate::union(&a, &b, tol)),
            ("subtract", crate::subtract(&a, &b, tol)),
            ("intersect", crate::intersect(&a, &b, tol)),
        ] {
            let r = match r {
                Ok(BooleanResult::Body(r)) => format!("{:?}", shape(&r.body)),
                Ok(_) => "empty".to_owned(),
                Err(e) => format!("{e:?}").chars().take(160).collect(),
            };
            eprintln!("RIDGES {name} at {p:e}: {r}");
        }
    }
}
