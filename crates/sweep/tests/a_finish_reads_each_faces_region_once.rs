//! **A finish reads each face's region once** (DESIGN `[operations.local]`):
//! the session box, check 12's scan and its trial merge take the covers
//! that the finish makes for its body's boxes (`topo`'s `face_boxes`).
//!
//! - Over the certification corpus and a ball's and a cone's cap, whose
//!   covers decide something, at `f64` and at `Interval`, tier 3
//!   finds with them what it finds of the body alone, and logs what it logs
//!   alone but for the session box, whose rows are stated at [`moved_rows`].
//! - The session box admits and refuses the same bodies either way, in the
//!   same words, whichever of its readings admits them. Where the covers
//!   admit, what it read before them is off the log ([`stage_rows`]); where
//!   they leave the reach undecided, it reads as it does alone.
//! - What a cover left undecided is on the log of whoever decides by it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/face_reach.rs",
    "crates/topo/src/face_regions.rs",
    "crates/topo/src/face_boxes.rs",
    "crates/topo/src/session_box.rs",
    "crates/topo/src/merge_faces.rs",
    "crates/topo/src/validate.rs",
    "crates/topo/src/cover.rs",
    "crates/geom/src/cover.rs",
    "crates/geom-core/src/k_stats.rs",
    "crates/sweep/tests/common/",
];

use geom_core::k_stats::Recorded;
use geom_core::{Band, Interval, RigidMotion, Sign, Tol, Vec3};
use sweep::test_support::{at_rest, ball_poled_z_at, brick};
use topo::test_support::{covers_log, moved_unfinished, session_box_both_ways, tier_3_both_ways};
use topo::{AtRestPolicy, Body, BooleanResult};

use crate::common::cert_corpus;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The session box's decision on a cover's reach.
fn reach() -> geom_core::Predicate {
    use geom_core::decision::Names;
    geom_brep::SessionBoxRead::Reach.predicate()
}

/// **The rows a finish's covers move**: `alone`, the log of the checks of a
/// body alone that its stage-1 reach admits, with what reading each face's
/// cover decides (`covers`) before it. No row leaves, and none changes
/// places with another. The first of `alone`'s, the reach's, is then the
/// covers' reach's.
fn moved_rows(alone: &Recorded, covers: Recorded) -> Recorded {
    let at = covers.verdicts.len();
    assert_eq!(alone.verdicts[0].predicate, reach(), "the premise");
    let mut out = covers;
    out.verdicts.extend(alone.verdicts.iter().cloned());
    out.escalations.extend(alone.escalations.iter().cloned());
    out.marks.extend(alone.marks.iter().map(|mark| {
        let mut mark = *mark;
        mark.before += at;
        mark
    }));
    out
}

/// **The rows that leave where a finish's covers admit a body that stage 1
/// does not**: the reach decisions of `alone` before the carriers' `stored`
/// extents, which end the log either way. They are stage 1's one, which is
/// negative, and stage 2's: toward each wall, each face's and then the whole
/// body's.
fn stage_rows(alone: &Recorded, stored: usize) -> Vec<Sign> {
    let gone = &alone.verdicts[..alone.verdicts.len() - stored];
    let reaches = gone.iter().filter(|v| v.predicate == reach());
    reaches.map(|v| v.sign).collect()
}

fn by_text(log: &Recorded) -> String {
    format!("{log:?}")
}

fn tier_3<T>()
where
    T: AtRestPolicy + topo::CertifiedPolicy + geom_core::CertifiedBounds,
    T: geom_core::CertifiedEnclosure,
    T::Finished: core::ops::Deref<Target = Body<T>>,
{
    let (mut decided, mut spared) = (0, 0);
    let (cone, _) = topo::test_support::cone_cap_in::<T>(0.5, 1.0, tol());
    let mut bodies = cert_corpus::corpus::<T>();
    bodies.push(("a ball's cap".into(), cap()));
    bodies.push(("a cone's cap".into(), cone));
    for (what, body) in bodies {
        let [alone, finishing] = tier_3_both_ways(&body, tol());
        assert_eq!(finishing.found, alone.found, "{what}");
        let covers = covers_log(&body, band());
        decided += usize::from(!covers.verdicts.is_empty());
        let moved = moved_rows(&alone.log, covers);
        assert_eq!(by_text(&finishing.log), by_text(&moved), "{what}");
        assert!(finishing.covers <= alone.covers, "{what}");
        spared += alone.covers - finishing.covers;
    }
    assert!(decided > 0, "the premise: some cover decides something");
    assert!(spared > 0, "the premise: check 12 asks for some ball");
}

/// Tier 3 of the corpus at `f64`.
#[test]
fn a_finish_finds_and_logs_what_its_checks_do_alone() {
    tier_3::<f64>();
}

/// Tier 3 of the corpus at `Interval`.
#[test]
fn a_finish_finds_and_logs_what_its_checks_do_alone_at_interval() {
    tier_3::<Interval>();
}

/// The unit ball's cap above `z = ½`.
fn cap<T>() -> Body<T>
where
    T: AtRestPolicy + geom_core::Bounds + geom_core::CertifiedEnclosure,
    T::Finished: core::ops::Deref<Target = Body<T>>,
{
    let zero = Vec3::new(T::zero(), T::zero(), T::zero());
    let ball = at_rest::<T>(&ball_poled_z_at(T::one(), zero, tol()), tol());
    let above = at_rest::<T>(&brick((-2.0, 2.0), (-2.0, 2.0), (0.5, 2.0), tol()), tol());
    match topo::intersect(&ball, &above, tol()).unwrap() {
        BooleanResult::Body(cap) => (*cap.body).clone(),
        other => panic!("a cap: {other:?}"),
    }
}

/// **The session box of a finish admits what the body alone is admitted
/// by, and refuses the rest in the same words**: a ball's cap well inside;
/// one inside whose ball stands 0.8 m past the box, which its carrier and
/// boundary do not show and its own cover does; and one half a metre past.
/// *Breaks if* a finish's box admits on less than every face's cover.
fn boxed<T>()
where
    T: AtRestPolicy + geom_core::Bounds + geom_core::CertifiedEnclosure,
    T::Finished: core::ops::Deref<Target = Body<T>>,
{
    let cap = cap::<T>();
    for (dz, stage_1, inside) in [
        (0.0, Sign::Positive, true),
        (-999.8, Sign::Negative, true),
        (-1001.0, Sign::Negative, false),
    ] {
        let by = Vec3::new(T::zero(), T::zero(), T::from_f64(dz));
        let motion = RigidMotion::translation(by).unwrap();
        let image = moved_unfinished(&cap, &motion).unwrap();
        let [alone, finishing] = session_box_both_ways(&image, band());
        assert_eq!(alone.found.is_ok(), inside, "{dz}: {:?}", alone.found);
        assert_eq!(finishing.found, alone.found, "{dz}");
        assert_eq!(alone.log.verdicts[0].predicate, reach(), "{dz}");
        assert_eq!(alone.log.verdicts[0].sign, stage_1, "{dz}, the premise");
        // The covers decide one reach; where it does not admit, the body is
        // read as it is alone.
        let covers = covers_log(&image, band()).verdicts;
        let (of_covers, rest) = finishing.log.verdicts.split_at(covers.len());
        assert_eq!(of_covers, covers, "{dz}");
        assert_eq!(rest[0].predicate, reach(), "{dz}");
        assert_eq!(rest[0].sign == Sign::Positive, inside, "{dz}");
        if inside {
            // What is left is each carrier's stored extent, asked either way.
            assert!(alone.log.verdicts.ends_with(&rest[1..]), "{dz}");
            assert_eq!(finishing.covers, 0, "{dz}");
            let gone = stage_rows(&alone.log, rest[1..].len());
            assert_eq!(gone[0], stage_1, "{dz}");
            let toward_walls = if stage_1 == Sign::Negative {
                6 * (image.faces().count() + 1)
            } else {
                0
            };
            assert_eq!(gone.len(), 1 + toward_walls, "{dz}");
        } else {
            assert_eq!(rest[1..], alone.log.verdicts[..], "{dz}");
        }
    }
}

/// The session box at `f64`.
#[test]
fn a_finishs_session_box_admits_what_the_body_alone_is_admitted_by() {
    boxed::<f64>();
}

/// The session box at `Interval`.
#[test]
fn a_finishs_session_box_admits_what_the_body_alone_is_admitted_by_at_interval() {
    boxed::<Interval>();
}

/// **A finish's session box reads every face's cover**: a cone's cap whose
/// wall alone reaches past the box, at an apex that is no vertex, is
/// refused as the body alone is. *Breaks if* the box holding the covers
/// leaves a face out: the check of the held box derives it by the same
/// fold, and does not see it.
fn apex_past<T>()
where
    T: AtRestPolicy + geom_core::Bounds,
{
    let (cap, _) = topo::test_support::cone_cap_in::<T>(0.5, 1.0, tol());
    for (dz, inside) in [(-999.5, true), (-1000.5, false)] {
        let by = Vec3::new(T::zero(), T::zero(), T::from_f64(dz));
        let image = moved_unfinished(&cap, &RigidMotion::translation(by).unwrap()).unwrap();
        let [alone, finishing] = session_box_both_ways(&image, band());
        assert_eq!(alone.found.is_ok(), inside, "{dz}: {:?}", alone.found);
        assert_eq!(finishing.found, alone.found, "{dz}");
    }
}

/// [`apex_past`] at `f64`.
#[test]
fn a_finishs_session_box_refuses_a_cap_whose_apex_alone_is_past_it() {
    apex_past::<f64>();
}

/// [`apex_past`] at `Interval`.
#[test]
fn a_finishs_session_box_refuses_a_cap_whose_apex_alone_is_past_it_at_interval() {
    apex_past::<Interval>();
}

/// **A reach the covers leave undecided admits nothing**: a face on a cone
/// that is not its own, whose cover's bound is finite and proves nothing.
/// The box is then read as of the body alone, after the covers and their
/// one undecided reach. *Breaks if* a finish's box admits on what it could
/// not decide.
#[test]
fn a_finishs_session_box_falls_back_where_the_covers_decide_nothing() {
    use topo::construction::{Construct, FaceSurface};
    let (cone, wall) = topo::test_support::cone_cap_in::<Interval>(0.5, 1.0, tol());
    let cone = cone.face_surface(wall).unwrap().clone();
    // The two bodies with a face that takes the cone and leaves its reach open.
    let bodies = ["cut_cylinder_above", "quarter_washer"];
    let corpus = cert_corpus::corpus::<Interval>().into_iter();
    for (what, body) in corpus.filter(|(what, _)| bodies.contains(&what.as_str())) {
        let mut undecided = 0;
        for (face, _) in body.faces() {
            let mut image = body.clone();
            let surface = FaceSurface::New {
                surface: cone.clone(),
                sense: geom_brep::FaceSense::ALONG,
            };
            if image
                .set_face_surface_unvouched_for_tests(face, surface)
                .is_err()
            {
                continue;
            }
            let [alone, finishing] = session_box_both_ways(&image, band());
            assert_eq!(finishing.found, alone.found, "{what}");
            let covers = covers_log(&image, band());
            let left = finishing.log.escalations.len() - covers.escalations.len();
            if left == alone.log.escalations.len() {
                continue;
            }
            undecided += 1;
            assert_eq!(left, alone.log.escalations.len() + 1, "{what}");
            let mut verdicts = covers.verdicts;
            verdicts.extend(alone.log.verdicts);
            assert_eq!(finishing.log.verdicts, verdicts, "{what}");
        }
        assert!(
            undecided > 0,
            "the premise: some cover of {what} proves nothing"
        );
    }
}

/// **What a cover leaves undecided is on the log of whoever decides by it**,
/// the session box and check 12 at each ball, as where each reads the cover
/// itself: a bowl whose place is known to a tenth of the tolerance.
#[test]
fn what_a_cover_leaves_undecided_is_logged_wherever_a_finish_reads_it() {
    let w = 0.1 * tol().eps();
    let at = |x: f64| Interval::from_bounds(x - w, x + w);
    let motion = RigidMotion::translation(Vec3::new(at(1.0), at(2.0), at(3.0))).unwrap();
    let body = moved_unfinished(&sweep::test_support::bowl_at::<Interval>(tol()), &motion).unwrap();
    let covers = covers_log(&body, band());
    let left = covers.escalations.len();
    assert!(left > 0, "the premise: a cover leaves something undecided");
    let [alone, finishing] = session_box_both_ways(&body, band());
    assert_eq!(finishing.found, alone.found);
    assert_eq!(finishing.covers, 0);
    let moved = moved_rows(&alone.log, covers.clone());
    assert_eq!(by_text(&finishing.log), by_text(&moved));
    let [alone, finishing] = topo::test_support::check_12_both_ways(&body, band(), tol());
    assert_eq!(finishing.found, alone.found);
    assert_eq!(finishing.covers, 0);
    let of_covers = |log: &Recorded| {
        let ours = |e: &&_| covers.escalations.contains(e);
        log.escalations.iter().filter(ours).count()
    };
    assert!(
        of_covers(&alone.log) > 0,
        "the premise: check 12 asks that ball"
    );
    assert_eq!(by_text(&finishing.log), by_text(&alone.log));
}
