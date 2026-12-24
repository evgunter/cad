//! **Each verdict's role is the scope its caller opened**
//! (`geom_core::scope::Role`): these rows go red if a check is recorded
//! as a choice, or a choice as a check, through any door that hands a
//! recording on. The first-turn reading (`editor_core::resolve::vdiff`)
//! reads only choices, and the certifying vector hashes each row's role,
//! so a mistagged row is a flip the resolver cannot see or a key that
//! moves with the schedule.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::k_stats::decide;
use geom_core::scope::{
    Bracket, Mark, MarkItem, Recorded, Role, Verdict, answered, checking, map_detached,
    mark_candidates, splice,
};
use geom_core::{Band, Margin, Sign, Tol};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
    T,
    TIn,
    TAfterInner,
    TOut,
    TJob,
    TChoice,
    TOuterBefore,
    TOuterAfter,
        TAnswer,
        TInner,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn one(name: Asked) {
    let _ = decide(name, Margin::of(1.0), band());
}

fn roles(r: &Recorded) -> Vec<(geom_core::Predicate, Role)> {
    r.verdicts.iter().map(|v| (v.predicate, v.role)).collect()
}

/// A check scope is not reopened by a nested one, and a panic inside it
/// restores the outer role on unwind.
#[test]
fn a_check_scope_is_not_reopened_and_unwinds() {
    let b = Bracket::open();
    checking(|| {
        checking(one_in);
        one(Asked::TAfterInner);
    });
    let _ = std::panic::catch_unwind(|| checking(|| panic!("inside a check")));
    one(Asked::TOut);
    let r = b.finish();
    assert_eq!(
        roles(&r),
        [
            (Asked::TIn.erased(), Role::Check),
            (Asked::TAfterInner.erased(), Role::Check),
            (Asked::TOut.erased(), Role::Choice),
        ]
    );
}

fn one_in() {
    one(Asked::TIn);
}

/// `map_detached` hands its caller's role to every job, and a job
/// spliced back keeps it.
#[test]
fn map_detached_hands_the_check_role() {
    let b = Bracket::open();
    for (_, rec) in checking(|| map_detached(&[0, 1, 2, 3], |_| one(Asked::TJob))) {
        splice(rec);
    }
    for (_, rec) in map_detached(&[0, 1], |_| one(Asked::TChoice)) {
        splice(rec);
    }
    let r = b.finish();
    assert_eq!(
        roles(&r),
        [
            (Asked::TJob.erased(), Role::Check),
            (Asked::TJob.erased(), Role::Check),
            (Asked::TJob.erased(), Role::Check),
            (Asked::TJob.erased(), Role::Check),
            (Asked::TChoice.erased(), Role::Choice),
            (Asked::TChoice.erased(), Role::Choice),
        ]
    );
}

/// **A job runs in its spawner's role, whatever thread runs it**: a
/// worker blocked inside a check-scoped inner map steals work from the
/// pool, and an outer job it runs there was spawned as a choice. Each
/// outer job records a choice before and after a check-scoped inner map;
/// none of those may read as a check. Under a role taken as the max of
/// the job's and the running thread's, a stolen outer job's choices read
/// as checks, so this row goes red with the schedule.
#[test]
fn a_stolen_job_runs_in_its_spawners_role() {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .unwrap();
    let outer: Vec<usize> = (0..256).collect();
    let inner: Vec<usize> = (0..16).collect();
    let mismarked = pool.install(|| {
        map_detached(&outer, |_| {
            one(Asked::TOuterBefore);
            for (_, rec) in checking(|| {
                map_detached(&inner, |_| {
                    // Enough work that the inner collect waits, and its
                    // thread steals.
                    let mut x = 0.0_f64;
                    for k in 0..2_000 {
                        x += f64::from(k).sqrt();
                    }
                    let _ = decide(Asked::TInner, Margin::of(1.0 + x * 0.0), band());
                })
            }) {
                splice(rec);
            }
            one(Asked::TOuterAfter);
        })
        .into_iter()
        .flat_map(|(_, rec)| rec.recorded().verdicts.clone())
        .filter(|v| (v.predicate == Asked::TInner.erased()) != (v.role == Role::Check))
        .count()
    });
    assert_eq!(
        mismarked, 0,
        "a job ran in the role of the thread that stole it"
    );
}

const T_SITE: geom_core::scope::QuerySite =
    geom_core::scope::QuerySite::new("t_site", "the test's query");

/// `answered` and `mark_candidates` take this thread's role.
#[test]
fn an_answer_and_a_mark_take_the_scopes_role() {
    let b = Bracket::open();
    answered(Asked::TAnswer, Sign::Positive);
    mark_candidates(T_SITE, [3]);
    checking(|| {
        answered(Asked::TAnswer, Sign::Negative);
        mark_candidates(T_SITE, [4]);
    });
    let r = b.finish();
    assert_eq!(
        roles(&r),
        [
            (Asked::TAnswer.erased(), Role::Choice),
            (Asked::TAnswer.erased(), Role::Check)
        ]
    );
    assert_eq!(
        r.marks.iter().map(|m| (m.item, m.role)).collect::<Vec<_>>(),
        [
            (MarkItem::Candidate(3), Role::Choice),
            (MarkItem::End, Role::Choice),
            (MarkItem::Candidate(4), Role::Check),
            (MarkItem::End, Role::Check),
        ]
    );
}

/// A record appended after another places its marks after the other's
/// verdicts.
#[test]
fn extend_places_marks_after_the_prefix() {
    let v = Verdict {
        predicate: Asked::T.erased(),
        sign: Sign::Positive,
        role: Role::Choice,
    };
    let mut a = Recorded {
        verdicts: vec![v; 3],
        ..Recorded::default()
    };
    a.extend(&Recorded {
        verdicts: vec![v],
        marks: vec![Mark {
            before: 1,
            site: T_SITE.site(),
            item: MarkItem::Candidate(0),
            role: Role::Choice,
        }],
        ..Recorded::default()
    });
    assert_eq!(a.marks[0].before, 4);
    assert_eq!(a.verdicts.len(), 4);
}
