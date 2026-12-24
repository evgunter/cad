//! **Review rows of PR 10306** (never merge this file as it stands): what
//! a selection's kept side reading leaves on the channels that are not a
//! frame, and what it answers once its body has changed under it.
//!
//! Rows marked RED fail at the PR's head `a256ad007` (measured there: 441
//! numeric decisions counted against 513, 915 recorded against 987, 858
//! samples against 930); the others hold.

#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use geom_core::k_stats::{Bracket, Recorded, checking};
use geom_core::{Interval, Sym};

type Box3 = Sym<Interval>;

fn keys() -> (Band, Tol) {
    let tol = Tol::witness();
    (Band::linear(tol).unwrap(), tol)
}

fn brick<T: Decide + crate::props::AtRestPolicy>() -> Body<T> {
    crate::test_support_fixtures::brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), keys().1)
}

/// Points outside the brick whose schedule rays miss it.
const OUTSIDE: [(f64, f64, f64); 3] = [(2.0, 0.5, 0.5), (0.5, 0.5, 9.0), (-3.0, 2.0, 5.0)];

fn ask<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    sel: &SolidFaces,
    q: (f64, f64, f64),
) -> String {
    let (band, tol) = keys();
    let q = Point3::new(T::from_f64(q.0), T::from_f64(q.1), T::from_f64(q.2));
    format!("{:?}", point_in_solid_faces(body, sel, q, band, tol))
}

fn in_session<R>(work: impl FnOnce() -> R) -> (R, geom_core::sym::SymCounts) {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    geom_core::sym::with_session(budget, work)
}

fn recorded<R>(work: impl FnOnce() -> R) -> (R, Recorded) {
    let bracket = Bracket::open();
    let out = work();
    (out, bracket.finish())
}

/// Every point of [`OUTSIDE`] asked of one selection (`share`) or each of
/// one of its own; both selections are made either way, so the two runs
/// differ in the selection asked alone.
fn each_outside<T: Decide + crate::props::AtRestPolicy>(share: bool) -> Vec<String> {
    let body = brick::<T>();
    let shared = SolidFaces::of_body(&body).unwrap();
    OUTSIDE
        .iter()
        .map(|&q| {
            let fresh = SolidFaces::of_body(&body).unwrap();
            let got = ask(&body, if share { &shared } else { &fresh }, q);
            assert!(fresh.side.0.get().is_some() != share, "the premise");
            got
        })
        .collect()
}

/// **RED.** A box leaf's symbolic receipt (`SymCounts`) counts the
/// decisions of a reading that is replayed as no decision at all: three
/// queries of one selection count fewer than three of a selection each.
#[test]
fn a_shared_selection_counts_as_a_fresh_one_over_a_box() {
    let (a, shared) = in_session(|| each_outside::<Box3>(true));
    let (b, fresh) = in_session(|| each_outside::<Box3>(false));
    assert_eq!(a, b, "the answers");
    assert_eq!(shared, fresh, "the session's counts");
}

/// **RED.** The symbolic lane's per-decision recorder
/// (`sym::revalue::record`) holds no decision of a replayed reading.
#[test]
fn a_shared_selection_is_recorded_decision_for_decision_over_a_box() {
    let run = |share| {
        in_session(|| {
            geom_core::sym::revalue::record(|| each_outside::<Box3>(share))
                .1
                .len()
        })
        .0
    };
    assert_eq!(run(true), run(false));
}

/// **RED.** How often a selection is read depends on which query comes
/// first: a check that reads first leaves every later choice to read
/// afresh and keep nothing, a choice that reads first serves them all.
/// No frame tells (each replay is a fresh reading's record), and every
/// channel a replay skips does: a leaf's counts, the per-decision
/// recorder, the K samples. The ray walk reads as a check
/// (`ray_walk::walk`), and the pre-pass in its caller's role.
#[test]
fn the_order_of_a_selections_queries_shows_in_no_count_of_readings() {
    let (band, tol) = keys();
    let readings = |order: [bool; 3]| {
        let r = SideRead::default();
        let read = core::cell::Cell::new(0);
        for check in order {
            let get = || {
                r.get((band, tol), || {
                    read.set(read.get() + 1);
                    Ok(Ok(Strict::Out))
                })
            };
            let _ = if check { checking(get) } else { get() };
        }
        read.get()
    };
    assert_eq!(
        readings([true, false, false]),
        readings([false, true, false])
    );
}

/// **RED under `--features probe`.** The recording scalar reaches this
/// reading (`AtRestPolicy for Probe`), so a replayed reading stands for
/// one that would have sampled, which `k_stats::relog`'s doc rules out.
#[cfg(feature = "probe")]
#[test]
fn a_shared_selection_samples_as_a_fresh_one() {
    let run = |share| {
        geom_core::k_stats::start_recording();
        let _ = each_outside::<geom_core::Probe>(share);
        geom_core::k_stats::take_samples().len()
    };
    assert_eq!(run(true), run(false));
}

/// **RED.** A selection asked of its body, then of that body reverted
/// (key for key, `Body::reverted`), answers for the first: nothing ties
/// the kept reading to the body it was read off. On main a query cast its
/// aimed rays at the body it was handed, and only the volume fallback
/// was kept.
#[test]
fn a_selection_asked_of_its_body_reverted_reads_that_body() {
    let body = brick::<f64>();
    let turned = body.reverted();
    let q = OUTSIDE[0];
    let sel = SolidFaces::of_body(&body).unwrap();
    assert_eq!(ask(&body, &sel, q), "Ok(Out)");
    let fresh = ask(&turned, &SolidFaces::of_body(&turned).unwrap(), q);
    assert_eq!(
        fresh, "Ok(In)",
        "the premise: the complement holds infinity"
    );
    assert_eq!(ask(&turned, &sel, q), fresh);
}

/// A clone, a role and a reading as given taken after the reading answer
/// as ones taken before it. Holds.
#[test]
fn a_selection_changed_after_its_reading_answers_as_one_changed_before() {
    let body = brick::<f64>().reverted();
    let q = OUTSIDE[0];
    let of = || SolidFaces::of_body(&body).unwrap();
    let read = of();
    assert_eq!(ask(&body, &read, q), "Ok(In)");
    assert!(read.side.0.get().is_some(), "the premise");
    for change in [
        |s: SolidFaces| s,
        |s: SolidFaces| s.read_as_given(),
        |s: SolidFaces| s.with_role(crate::props::ShellRole::Outer),
        |s: SolidFaces| s.with_role(crate::props::ShellRole::Void),
    ] {
        let (after, late) = recorded(|| ask(&body, &change(read.clone()), q));
        let (before, early) = recorded(|| ask(&body, &change(of()), q));
        assert_eq!((after, late), (before, early));
    }
}

geom_core::decisions! {
    /// What these rows' readings decide.
    enum ReviewRead {
        /// A margin the row names.
        Side,
        /// The question an attempt answers.
        Asked,
    }
}

/// **RED.** A reading's record is a function of more than the role: an
/// unlogged check hands its escalation to the frame only inside an
/// attempt of the reader door, so a reading taken outside one and
/// replayed inside one leaves no escalation where reading afresh would.
/// The pre-pass reads the side outside an attempt and the ray walk
/// inside one.
#[test]
fn a_reading_taken_outside_an_attempt_is_read_again_inside_one() {
    let tol = keys().1;
    let band = Band::new(1e-9, 1e-6).unwrap();
    let read = || -> SideReading {
        let _ = geom_core::k_stats::check_unlogged(ReviewRead::Side, 1e-7, band, "review");
        Ok(Ok(Strict::Out))
    };
    let in_attempt = |r: &SideRead| {
        recorded(|| {
            geom_core::k_stats::read_in_turn(ReviewRead::Asked, [()], |()| {
                let _ = r.get((band, tol), read);
                Ok::<_, ()>(Ok::<_, geom_core::k_stats::Ended<()>>(
                    geom_core::Sign::Positive,
                ))
            })
            .map(|_| ())
        })
        .1
    };
    let kept = SideRead::default();
    let (_, outside) = recorded(|| kept.get((band, tol), read));
    assert!(outside.escalations.is_empty(), "the premise");
    let afresh = in_attempt(&SideRead::default());
    assert_eq!(afresh.escalations.len(), 1, "the premise");
    assert_eq!(in_attempt(&kept), afresh);
}
