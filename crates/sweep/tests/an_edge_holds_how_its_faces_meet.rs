//! **An edge holds how its faces meet** (`geom_brep`'s
//! `contact_certificate`): its certificate keeps the contact read along it
//! with what that was read from, and the next certification of the edge
//! reads it there.
//!
//! - A finish of the certification corpus and a cut read held contacts, at
//!   `f64`, at `Interval` and at a dual. Every one that is read is read again
//!   beside it in a test build, and must give one answer and one record
//!   (`locus_certificate::read_or_derive`).
//! - A cut far from an edge reads its contact off it: how many contacts a
//!   cut reads afresh does not grow with the holes the plate has.
//! - Check 4 asks with the face of `he_plus` first, and an edge holds its
//!   contact in the order of its surfaces' keys: what check 4 reads off it is
//!   what a reading in its own order gives.
//! - An edge that moved holds nothing that is read there, and holds its own
//!   again once a cut has read it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/certify.rs",
    "crates/geom-brep/src/contact.rs",
    "crates/geom-brep/src/contact/",
    "crates/geom-brep/src/contact_certificate.rs",
    "crates/geom-brep/src/dihedral.rs",
    "crates/geom-brep/src/edge_wedge.rs",
    "crates/geom-brep/src/locus_certificate.rs",
    "crates/geom-brep/src/reach.rs",
    "crates/geom-core/src/k_stats.rs",
    "crates/topo/src/boolean/ops.rs",
    "crates/topo/src/validate.rs",
    "crates/topo/src/wedge_reach.rs",
    "crates/topo/src/wedge_reach/",
    "crates/sweep/tests/common/",
];

use geom_brep::locus_certificate::counts;
use geom_brep::{Certified, SideFace, WedgeVerdict, WedgeWalk};
use geom_core::{
    Band, CertifiedEnclosure, Dual64, Interval, Point2, RigidMotion, Tol, UnitVec3, Vec3,
};
use profile::test_support::bulge_loop;
use sweep::test_support::{at_rest, ball_poled_z_at, brick, extruded, sketch_at};
use topo::{AtRestPolicy, Body, BooleanResult, FinishedBody};

use crate::common::cert_corpus;

fn tol() -> Tol {
    Tol::witness()
}

fn disc<T: AtRestPolicy>(x: f64, y: f64, r: f64) -> profile::ProfileLoop<T> {
    let v = |x: f64| (Point2::new(x, y).map(T::from_f64), T::one());
    bulge_loop(vec![v(x - r), v(x + r)])
}

/// A plate with a row of `n` holes and room for two more, at `n` and at
/// `n + 1` ([`tool`]).
fn plate<T>(n: u32) -> T::Finished
where
    T: AtRestPolicy,
    T::Finished: core::ops::Deref<Target = Body<T>>,
{
    let v = |x: f64, y: f64| (Point2::new(x, y).map(T::from_f64), T::zero());
    let w = f64::from(n) + 1.5;
    let mut loops = vec![bulge_loop(vec![
        v(-0.5, -0.5),
        v(w, -0.5),
        v(w, 0.5),
        v(-0.5, 0.5),
    ])];
    loops.extend((0..n).map(|i| disc(f64::from(i), 0.0, 0.2)));
    let body = extruded(sketch_at(T::zero()), loops, T::from_f64(0.3), tol());
    at_rest(&body, tol())
}

#[derive(Clone, Copy, Debug)]
enum Tool {
    /// One more hole.
    Hole,
    /// A dimple.
    Ball,
    /// The plate's near corner, across two walls and both its floors.
    Corner,
}

/// The tool that cuts `kind` at the place `n`.
fn tool<T>(kind: Tool, n: u32) -> T::Finished
where
    T: AtRestPolicy,
    T::Finished: core::ops::Deref<Target = Body<T>>,
{
    let (f, x) = (T::from_f64, f64::from(n));
    let body = match kind {
        Tool::Hole => extruded(sketch_at(f(-0.1)), vec![disc(x, 0.0, 0.2)], f(0.5), tol()),
        Tool::Ball => {
            let at = Vec3::new(f(x), T::zero(), f(0.4));
            return at_rest(&ball_poled_z_at(f(0.3), at, tol()), tol());
        }
        Tool::Corner => brick((-0.7, -0.4), (-0.7, -0.4), (-0.1, 0.5), tol()),
    };
    at_rest(&body, tol())
}

fn cut<T>(a: &T::Finished, b: &T::Finished) -> T::Finished
where
    T: AtRestPolicy + geom_core::Bounds,
{
    match topo::subtract(a, b, tol()).unwrap() {
        BooleanResult::Body(cut) => cut.body,
        other => panic!("one body: {other:?}"),
    }
}

/// The contacts `op` read off an edge and read afresh.
fn contacts<R>(op: impl FnOnce() -> R) -> ((u64, u64), R) {
    let then = counts::of(Certified::Contact);
    let out = op();
    let now = counts::of(Certified::Contact);
    ((now.0 - then.0, now.1 - then.1), out)
}

/// Two rods of one radius through the origin, along `z` and along `y`, each
/// turned about its own axis so that no seam runs into a node of the two.
fn crossed_rods<T>() -> [T::Finished; 2]
where
    T: AtRestPolicy,
    T::Finished: core::ops::Deref<Target = Body<T>> + FinishedBody<T>,
{
    let turn = |axis, angle: f64| RigidMotion::rotation(axis, T::from_f64(angle)).unwrap();
    let f = T::from_f64;
    let rod = extruded(sketch_at(f(-2.0)), vec![disc(0.0, 0.0, 0.5)], f(4.0), tol());
    let rod = at_rest(&rod, tol());
    let rod = rod.moved(&turn(UnitVec3::exact_z(), 0.4), tol()).unwrap();
    let across = turn(UnitVec3::exact_x(), core::f64::consts::FRAC_PI_2);
    [rod.moved(&across, tol()).unwrap(), rod]
}

/// A finish of each body of the certification corpus, and that it reads held
/// contacts.
fn finishes_read_held_contacts<T>()
where
    T: AtRestPolicy + geom_core::Bounds + CertifiedEnclosure,
{
    let mut read = 0;
    for (_, body) in cert_corpus::corpus::<T>() {
        let ((held, _), _) = contacts(|| topo::finish(topo::Built::of(body), tol()));
        read += held;
    }
    assert!(read > 0, "a finish reads a held contact");
}

/// A cut of a plate of one hole by each of `kinds`, a first and then one
/// more, and that each reads held contacts.
fn cuts_read_held_contacts<T>(kinds: [Tool; 2])
where
    T: AtRestPolicy + geom_core::Bounds,
    T::Finished: core::ops::Deref<Target = Body<T>>,
{
    let plate = plate::<T>(1);
    for kind in kinds {
        let (first, once) = contacts(|| cut::<T>(&plate, &tool::<T>(Tool::Hole, 1)));
        let (next, _) = contacts(|| cut::<T>(&once, &tool::<T>(kind, 2)));
        assert!(first.0 > 0 && next.0 > 0, "{kind:?}: {first:?} {next:?}");
    }
}

/// The corpus at `f64`, whose cuts are the rows on counts below.
#[test]
fn a_finish_reads_held_contacts() {
    finishes_read_held_contacts::<f64>();
}

/// The corpus and the cuts at `Interval`.
#[test]
fn a_finish_and_a_cut_read_held_contacts_at_interval() {
    finishes_read_held_contacts::<Interval>();
    cuts_read_held_contacts::<Interval>([Tool::Hole, Tool::Corner]);
}

/// The cuts at a dual, whose finish runs at its base values.
#[test]
fn a_cut_reads_held_contacts_at_a_dual() {
    cuts_read_held_contacts::<Dual64>([Tool::Hole, Tool::Corner]);
}

/// The contacts `kind` reads off an edge and afresh, cut out of a plate of
/// three holes and out of one of twelve that have each been cut before.
fn few_and_many(kind: Tool) -> [(u64, u64); 2] {
    [3, 12].map(|n| {
        let once = cut::<f64>(&plate::<f64>(n), &tool::<f64>(Tool::Hole, n));
        let next = tool::<f64>(kind, n + 1);
        contacts(|| cut::<f64>(&once, &next)).0
    })
}

/// **A cut reads afresh the contacts it makes, and of the plate's its
/// seams' alone**: as many at twelve holes as at three, but for the two
/// seams of each hole. A seam lies between two halves of one cylinder and is
/// described by its chart, so no certificate of it states how they meet, and
/// the pass that describes a boolean's edges reads it at every cut
/// (`work/perf/a-holes-seams-are-asked-at-every-cut-how-they-meet.md`).
/// *Breaks if* no edge holds its contact, or a door on the way drops it.
#[test]
fn a_cut_reads_no_standing_rims_contact_again() {
    for kind in [Tool::Hole, Tool::Ball] {
        let [few, many] = few_and_many(kind);
        assert_eq!(many.1, few.1 + 2 * 9, "{kind:?} reads afresh");
        assert!(many.0 > few.0, "{kind:?} reads off the edges");
    }
}

/// **A cut that moves the plate's reach reads the rims it moved again**: a
/// corner off the plate takes the vertex that was farthest from some of its
/// rims, whose edges did not change. *Breaks if* a held contact is read
/// under another reach.
#[test]
fn a_rim_whose_faces_reach_moved_reads_its_contact_again() {
    let [few, many] = few_and_many(Tool::Corner);
    assert!(many.1 > few.1 + 2 * 9, "{few:?} {many:?}");
    assert!(many.0 > few.0, "{few:?} {many:?}");
}

/// **A moved plate's edges read theirs again, and the result of the cut that
/// did holds them**: the next cut of it reads afresh as many at twelve holes
/// as at three, but for the seams ([`a_cut_reads_no_standing_rims_contact_again`]).
/// The support is the edge's own numbers, which a move changes and a
/// certificate carried over the move does not. *Breaks if* an edge whose
/// contact was read afresh keeps the certificate it came with.
#[test]
fn a_moved_plates_result_holds_its_contacts() {
    let motion = RigidMotion::translation(Vec3::new(0.25, 0.5, 0.75)).unwrap();
    let [few, many] = [3, 12].map(|n| {
        let bodies = [
            plate::<f64>(n),
            tool::<f64>(Tool::Hole, n),
            tool::<f64>(Tool::Hole, n + 1),
        ];
        let [still, bit, next] = bodies.map(|body| body.moved(&motion, tol()).unwrap());
        let (first, once) = contacts(|| cut::<f64>(&still, &bit));
        (first, contacts(|| cut::<f64>(&once, &next)).0)
    });
    assert!(many.0.1 > few.0.1 + 2 * 9, "the first: {few:?} {many:?}");
    assert_eq!(many.1.1, few.1.1 + 2 * 9, "the next: {few:?} {many:?}");
}

/// **Check 4 reads an edge in its own order, whichever way round the edge
/// holds the contact.** Two rods of one radius crossing at right angles, each
/// taken from the other and the two united: bodies at rest, whose creases
/// run into the nodes. Every edge between two surfaces reads off its
/// certificate the wedge that a walk with no certificate reads: its sign, its
/// margin, and the ends it closes at. Creases held in either order are among
/// them, and one held against the edge's own that closes at one end alone.
/// *Breaks if* the held contact is handed on as it was asked: such a crease
/// contradicts its own stations, and no such body is at rest.
fn creases_read_in_the_edges_own_order<T>()
where
    T: AtRestPolicy + geom_core::Bounds,
    T::Finished: core::ops::Deref<Target = Body<T>> + FinishedBody<T>,
{
    let band = Band::linear(tol()).unwrap();
    let [a, b] = crossed_rods::<T>();
    let whole = |result| match result {
        Ok(BooleanResult::Body(out)) => out.body,
        other => panic!("one body: {other:?}"),
    };
    // Creases whose keys stand with the edge and against it, and of each
    // those that close at one end alone.
    let mut seen = [[0; 2]; 2];
    for body in [
        cut::<T>(&a, &b),
        cut::<T>(&b, &a),
        whole(topo::union(&a, &b, tol())),
    ] {
        for (key, _) in body.edges() {
            let sides = topo::readback::edge_sides(&body, key).unwrap();
            let (plus, minus) = sides.surfaces();
            if plus == minus {
                continue;
            }
            let side = |side: topo::readback::EdgeSide| SideFace {
                surface: body.get_surface(side.surface).unwrap(),
                sense: body.get_face(side.face).unwrap().sense,
            };
            let curve = body.edge(key).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            let faces = [side(sides.plus), side(sides.minus)];
            let walk = WedgeWalk::along_edge(faces[0], faces[1], curve.carrier(), t0, t1);
            let reach = topo::edge_wedge_reach(&body, key, band).unwrap();
            let afresh = geom_brep::edge_wedge_over(&walk, reach.bounds(), band);
            let ((held, _), read) = contacts(|| topo::edge_wedge(&body, key, band).unwrap());
            assert_eq!(read, afresh, "{key:?}");
            if let WedgeVerdict::Crease { closes, .. } = read
                && held > 0
            {
                let [all, one_end] = &mut seen[usize::from(plus > minus)];
                *all += 1;
                *one_end += usize::from(closes.is_some_and(|c| c.start != c.end));
            }
        }
    }
    let [with, against] = seen;
    assert!(with[0] > 0 && against[0] > 0, "held each way: {seen:?}");
    assert!(against[1] > 0, "closing at one end alone: {seen:?}");
}

#[test]
fn check_4_reads_a_held_contact_in_the_edges_own_order() {
    creases_read_in_the_edges_own_order::<f64>();
}

#[test]
fn check_4_reads_a_held_contact_in_the_edges_own_order_at_interval() {
    creases_read_in_the_edges_own_order::<Interval>();
}
