//! **An edge holds how its faces meet** (`geom_brep`'s
//! `contact_certificate`): its certificate keeps the contact read along it
//! with what that was read from, and the next certification of the edge
//! reads it there.
//!
//! - A finish logs what it logs where every contact is read again, over the
//!   certification corpus and over cuts, at `f64` and at `Interval`.
//! - A cut far from an edge reads its contact off it: how many contacts a
//!   cut reads afresh does not grow with the holes the plate has.
//! - An edge that moved holds nothing that is read there.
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

use geom_brep::Certified;
use geom_brep::locus_certificate::counts;
use geom_core::k_stats::Bracket;
use geom_core::{CertifiedEnclosure, Dual64, Interval, Point2, RigidMotion, Tol, Vec3};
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

/// `op`'s answer and log, as text, with the contacts edges hold and with
/// every contact read again.
fn both_ways(what: &str, op: impl Fn() -> String) -> u64 {
    let logged = || {
        let scope = Bracket::open();
        let found = op();
        (found, format!("{:?}", scope.finish()))
    };
    let ((read, _), held) = contacts(&logged);
    let ((none, _), derived) = contacts(|| counts::reading_every_contact(&logged));
    assert_eq!(none, 0, "{what}: the reference reads a held contact");
    assert!(held == derived, "{what}: the two logs differ");
    read
}

/// [`both_ways`] over the finish of every body of the certification corpus.
fn finishes<T>()
where
    T: AtRestPolicy + geom_core::Bounds + CertifiedEnclosure,
{
    let mut read = 0;
    for (what, body) in cert_corpus::corpus::<T>() {
        read += both_ways(&what, || {
            let found = topo::finish(topo::Built::of(body.clone()), tol());
            format!("{:?}", found.map(drop))
        });
    }
    assert!(read > 0, "the premise: a finish reads a held contact");
}

/// [`both_ways`] over a first cut of each plate and a second beside it, and
/// how many contacts they read off an edge.
fn cuts<T>(cuts: &[(Tool, u32)]) -> u64
where
    T: AtRestPolicy + geom_core::Bounds,
    T::Finished: core::ops::Deref<Target = Body<T>>,
{
    let mut read = 0;
    for &(kind, n) in cuts {
        let (plate, first) = (plate::<T>(n), tool::<T>(Tool::Hole, n));
        let once = cut::<T>(&plate, &first);
        for (what, on, at) in [("first", &plate, n), ("next", &once, n + 1)] {
            let tool = tool::<T>(kind, at);
            read += both_ways(&format!("{kind:?} {n} {what}"), || {
                format!("{:?}", cut::<T>(on, &tool).edges().count())
            });
        }
    }
    read
}

/// The logs at `f64`.
#[test]
fn a_held_contact_logs_what_reading_it_again_does() {
    finishes::<f64>();
    assert!(cuts::<f64>(&[(Tool::Hole, 3), (Tool::Ball, 2), (Tool::Corner, 2)]) > 0);
}

/// The logs at `Interval`.
#[test]
fn a_held_contact_logs_what_reading_it_again_does_at_interval() {
    finishes::<Interval>();
    assert!(cuts::<Interval>(&[(Tool::Hole, 1), (Tool::Corner, 1)]) > 0);
}

/// The logs at a dual, whose finish runs at its base values.
#[test]
fn a_held_contact_logs_what_reading_it_again_does_at_a_dual() {
    assert!(cuts::<Dual64>(&[(Tool::Hole, 1), (Tool::Corner, 1)]) > 0);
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

/// **A moved plate's edges read theirs again**, and once a cut has, its
/// result's hold them: the support is the edge's own numbers, which a move
/// changes and a certificate carried over the move does not.
#[test]
fn a_moved_edge_reads_its_contact_again() {
    let shift = Vec3::new(0.25, 0.5, 0.75);
    let motion = RigidMotion::translation(shift).unwrap();
    let (still, bit) = (plate::<f64>(3), tool::<f64>(Tool::Hole, 3));
    let moved = [&still, &bit].map(|body| body.moved(&motion, tol()).unwrap());
    let (at_rest, once) = contacts(|| cut::<f64>(&still, &bit));
    let (after, moved_once) = contacts(|| cut::<f64>(&moved[0], &moved[1]));
    assert!(after.1 > at_rest.1, "{after:?} against {at_rest:?}");
    assert_eq!(once.edges().count(), moved_once.edges().count());
}
