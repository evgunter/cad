//! **The comparison's two parts, at their boundaries**
//! ([`editor_core::resolve::compare`]): hand-written pairs of records,
//! one per edge of "the checks, over the stretch before the branch's
//! first difference, read to their first difference".

use editor_core::resolve::{
    Comparison, FirstDifference, FirstTurn, PairTurn, Parting, Path, RecordStep, VerdictFlip,
    compare,
};
use geom_core::Sign;
use geom_core::k_stats::CandidateRead::{self, Clear, Stands, Unread};
use geom_core::k_stats::{Mark, MarkItem, QuerySite, Role, SearchSite, Verdict};

const QUERY: QuerySite = QuerySite::new("hand_query", "the faces whose boxes meet a face's");

geom_core::decisions! {
    /// The decisions these records hold.
    enum Asked { A, B, J, K }
}

/// One run's record of a node: its verdicts and its marks.
type Record = (Vec<Verdict>, Vec<Mark>);

/// `predicate` decided `sign` in `role`.
fn decided(predicate: geom_core::Predicate, sign: Sign, role: Role) -> Verdict {
    Verdict {
        predicate,
        sign,
        role,
    }
}

/// A choice of `predicate`, positive where `plus`.
fn choice(predicate: Asked, plus: bool) -> Verdict {
    decided(predicate.erased(), sign(plus), Role::Choice)
}

/// A check of `predicate`, positive where `plus`.
fn check(predicate: Asked, plus: bool) -> Verdict {
    decided(predicate.erased(), sign(plus), Role::Check)
}

/// Positive where `plus`, negative otherwise.
fn sign(plus: bool) -> Sign {
    if plus { Sign::Positive } else { Sign::Negative }
}

/// A mark of the one query before verdict `before`, feeding `role`.
fn candidate(before: usize, item: MarkItem, role: Role) -> Mark {
    Mark {
        before,
        site: QUERY.site(),
        item,
        role,
    }
}

/// The comparison of two records, the old run's first.
fn compared(old: &Record, new: &Record) -> Comparison {
    compare(
        Path {
            verdicts: &old.0,
            marks: &old.1,
        },
        Path {
            verdicts: &new.0,
            marks: &new.1,
        },
    )
}

/// `predicate` answered plus, then minus.
fn turned(predicate: Asked) -> FirstTurn {
    FirstTurn::Turned(VerdictFlip {
        predicate: predicate.erased(),
        from: Sign::Positive,
        to: Sign::Negative,
    })
}

/// **A check that turned past the branch's first difference is not
/// read, and one that turned before it is**, wherever the difference
/// sits: after a turned choice, after a choice of another predicate,
/// and after the end of the shorter run's choices.
///
/// Red with the checks read over the whole record, and with the stretch
/// taken one choice longer or one choice shorter.
#[test]
fn a_check_is_read_only_before_the_branch_parts() {
    let after_a_turn = compared(
        &(vec![choice(Asked::A, true), check(Asked::K, true)], vec![]),
        &(
            vec![choice(Asked::A, false), check(Asked::K, false)],
            vec![],
        ),
    );
    assert_eq!(after_a_turn.branch, turned(Asked::A));
    assert_eq!(
        after_a_turn.checks,
        FirstTurn::Agree,
        "the stretch is empty"
    );

    let before_a_turn = compared(
        &(
            vec![
                check(Asked::K, true),
                choice(Asked::A, true),
                check(Asked::J, true),
            ],
            vec![],
        ),
        &(
            vec![
                check(Asked::K, false),
                choice(Asked::A, false),
                check(Asked::J, false),
            ],
            vec![],
        ),
    );
    assert_eq!(before_a_turn.branch, turned(Asked::A));
    assert_eq!(
        before_a_turn.checks,
        turned(Asked::K),
        "the check before, not the one after"
    );

    let after_a_parting = compared(
        &(vec![choice(Asked::A, true), check(Asked::K, true)], vec![]),
        &(vec![choice(Asked::B, true), check(Asked::K, false)], vec![]),
    );
    assert_eq!(
        after_a_parting.branch,
        FirstTurn::Parted(Parting::Step { step: 0 })
    );
    assert_eq!(after_a_parting.checks, FirstTurn::Agree);

    // The longer run's stretch ends at the choice the shorter never
    // took; the shorter's is its whole record.
    let ended = compared(
        &(
            vec![
                choice(Asked::A, true),
                check(Asked::K, true),
                choice(Asked::B, true),
                check(Asked::J, true),
            ],
            vec![],
        ),
        &(vec![choice(Asked::A, true), check(Asked::K, false)], vec![]),
    );
    assert_eq!(ended.branch, FirstTurn::Parted(Parting::Ended { step: 1 }));
    assert_eq!(ended.checks, turned(Asked::K));
}

/// **Nothing past the checks' first difference is named**: of two
/// checks that turned the first is the turn, and where the first
/// difference is a candidate handed to a check, a check that turned
/// after it is not read.
///
/// Red with the checks read on past their first difference to the next
/// decision answered otherwise.
#[test]
fn the_checks_are_read_to_their_first_difference() {
    let two = compared(
        &(vec![check(Asked::K, true), check(Asked::J, true)], vec![]),
        &(vec![check(Asked::K, false), check(Asked::J, false)], vec![]),
    );
    assert_eq!(two.branch, FirstTurn::Agree);
    assert_eq!(two.checks, turned(Asked::K));

    let a_candidate_first = compared(
        &(
            vec![check(Asked::K, true)],
            vec![candidate(0, MarkItem::Candidate(0), Role::Check)],
        ),
        &(
            vec![check(Asked::K, false)],
            vec![candidate(0, MarkItem::End, Role::Check)],
        ),
    );
    assert_eq!(
        a_candidate_first.checks,
        FirstTurn::Parted(Parting::Mark {
            site: QUERY.site(),
            step: 0
        })
    );
    assert_eq!(a_candidate_first.checks.flip(), None);
}

/// **Each part reads its own role's candidates and no other's**: a
/// candidate handed to a check parts the checks and leaves the branch
/// agreeing, and one handed to a choice parts the branch and leaves the
/// checks agreeing.
///
/// Red with a check's candidates read into the branch, and with a
/// choice's candidates left out of it.
#[test]
fn a_candidate_parts_the_part_its_role_feeds() {
    let record = |item, role| -> Record {
        (
            vec![choice(Asked::A, true), check(Asked::K, true)],
            vec![candidate(0, item, role)],
        )
    };
    for (role, branch_parts) in [(Role::Check, false), (Role::Choice, true)] {
        let c = compared(
            &record(MarkItem::Candidate(0), role),
            &record(MarkItem::End, role),
        );
        let parted = FirstTurn::Parted(Parting::Mark {
            site: QUERY.site(),
            step: 0,
        });
        let (branch, checks) = if branch_parts {
            (parted, FirstTurn::Agree)
        } else {
            (FirstTurn::Agree, parted)
        };
        assert_eq!((c.branch, c.checks), (branch, checks), "{role:?}");
        assert_eq!(c.first.map(|f| f.step), Some(0), "{role:?}");
    }
}

/// **Where the whole records first differ**: the step along every
/// decision and candidate and each run's entry there, the old run's
/// first; `None` and the record's length where the records are equal;
/// the shorter record's end where one stops.
///
/// Red with the two runs' entries swapped, and with a check's candidates
/// read into the branch.
#[test]
fn the_first_difference_holds_each_runs_entry_at_its_step() {
    let old: Record = (
        vec![choice(Asked::A, true), check(Asked::K, true)],
        vec![candidate(1, MarkItem::End, Role::Check)],
    );
    let equal = compared(&old, &old);
    assert_eq!(
        (equal.branch, equal.checks, equal.first),
        (FirstTurn::Agree, FirstTurn::Agree, None)
    );
    let empty = compared(&(vec![], vec![]), &(vec![], vec![]));
    assert_eq!(
        (empty.branch, empty.checks, empty.first),
        (FirstTurn::Agree, FirstTurn::Agree, None)
    );

    let new: Record = (
        vec![choice(Asked::A, true), check(Asked::K, false)],
        old.1.clone(),
    );
    assert_eq!(
        compared(&old, &new).first,
        Some(FirstDifference {
            step: 2,
            checks: 1,
            old: Some(RecordStep::Decision(check(Asked::K, true))),
            new: Some(RecordStep::Decision(check(Asked::K, false))),
        })
    );

    let stopped: Record = (vec![choice(Asked::A, true)], vec![]);
    let c = compared(&old, &stopped);
    assert_eq!(
        c.first,
        Some(FirstDifference {
            step: 1,
            checks: 0,
            old: Some(RecordStep::Candidate {
                site: QUERY.site(),
                item: MarkItem::End,
                role: Role::Check,
            }),
            new: None,
        })
    );
    assert_eq!(c.branch, FirstTurn::Agree);
    assert_eq!(c.checks, FirstTurn::Parted(Parting::Ended { step: 0 }));
}

/// **An entry carries what was compared, its role included**: one
/// query's candidate, with one item, handed to a check in one run and to
/// a choice in the other, is where the records first differ, and the two
/// entries there differ.
///
/// Red with the role dropped from a candidate's entry.
#[test]
fn a_candidate_handed_to_another_role_is_two_entries() {
    let c = compared(
        &(
            vec![],
            vec![candidate(0, MarkItem::Candidate(0), Role::Check)],
        ),
        &(
            vec![],
            vec![candidate(0, MarkItem::Candidate(0), Role::Choice)],
        ),
    );
    assert_eq!(
        c.first.map(|f| f.step),
        Some(0),
        "the records differ at once"
    );
    assert!(
        c.first.is_some_and(|f| f.old != f.new),
        "the entries say what differed: {:?}",
        c.first
    );
}

/// **A check's turn is named only where the records agree up to it**:
/// the reviewer's pair, a check that changed sides of a choice with the
/// other sign. The choices agree, but the whole records first differ at
/// step 0, before the check's turn, so the checks part.
///
/// Red with the condition dropped (a check's turn named wherever the
/// checks first differ).
#[test]
fn a_check_that_changed_sides_of_a_choice_parts() {
    let c = compared(
        &(vec![check(Asked::K, true), choice(Asked::A, true)], vec![]),
        &(vec![choice(Asked::A, true), check(Asked::K, false)], vec![]),
    );
    assert_eq!(c.branch, FirstTurn::Agree);
    assert_eq!(c.first.map(|f| f.step), Some(0));
    assert_eq!(c.checks, FirstTurn::Parted(Parting::Step { step: 0 }));
    assert_eq!(c.checks.flip(), None);
}

/// **Records whose walks each agree hold a moved check**: one run
/// answers a check before a choice, the other after it, with the same
/// sign. Each walk reads the same steps, and the records differ at step
/// 0. No walk parts; the comparison names a moved check, at the checks
/// the two share before the difference, so a difference always turns,
/// parts in one walk, or holds a moved check.
///
/// Red with a moved check read as a parting of either walk, or left
/// unnamed.
#[test]
fn a_check_that_moved_against_the_choices_parts_the_checks() {
    let c = compared(
        &(vec![check(Asked::K, true), choice(Asked::A, true)], vec![]),
        &(vec![choice(Asked::A, true), check(Asked::K, true)], vec![]),
    );
    assert_eq!(c.branch, FirstTurn::Agree);
    assert_eq!(c.first.map(|f| f.step), Some(0));
    assert_eq!(c.checks, FirstTurn::Agree, "every check agrees, in order");
    assert_eq!(
        c.parted(),
        Some(editor_core::resolve::PartedAt::Moved { step: 0 })
    );
}

/// **A check that moved parts the checks at the count of checks before
/// it, not at the whole record's step**: both runs answer `j`, then `a`,
/// then one answers `k` before `b` and the other after it, all with one
/// sign. The records first differ at step 2, with one check before it.
/// The checks part at 1, the count along their walk.
///
/// The PR's own row (`a_check_that_moved_against_the_choices_parts_the_checks`)
/// differs at step 0, where every count is 0; this one separates them.
/// Red with the new arm's step read off the whole record (`f.step`).
#[test]
fn a_check_that_moved_parts_at_the_checks_it_follows_not_the_record_step() {
    let c = compared(
        &(
            vec![
                check(Asked::J, true),
                choice(Asked::A, true),
                check(Asked::K, true),
                choice(Asked::B, true),
            ],
            vec![],
        ),
        &(
            vec![
                check(Asked::J, true),
                choice(Asked::A, true),
                choice(Asked::B, true),
                check(Asked::K, true),
            ],
            vec![],
        ),
    );
    assert_eq!(c.branch, FirstTurn::Agree);
    assert_eq!(c.first.map(|f| f.step), Some(2));
    assert_eq!(
        c.parted(),
        Some(editor_core::resolve::PartedAt::Moved { step: 1 })
    );
}

const SEARCH: SearchSite = SearchSite::new("hand_search", "the faces that touch a face");

/// One run of the search: `n` verdicts for each standing candidate, its
/// name before them and its close after, then the choice that follows.
fn searched(n: usize, standing: &[[u32; 2]]) -> Record {
    let mark = |before, item| Mark {
        site: SEARCH.site(),
        ..candidate(before, item, Role::Choice)
    };
    let mut marks = vec![mark(0, MarkItem::Searched)];
    let mut verdicts = Vec::new();
    for &pair in standing {
        marks.push(mark(verdicts.len(), MarkItem::Named(Stands, pair)));
        verdicts.extend(vec![choice(Asked::A, true); n]);
        marks.push(mark(verdicts.len(), MarkItem::Closed));
    }
    verdicts.push(choice(Asked::B, true));
    (verdicts, marks)
}

/// The search's `pair`, answered `from` in the old run and `to` in the new,
/// at `step`.
fn stood(pair: [u32; 2], from: CandidateRead, to: CandidateRead, step: usize) -> FirstTurn {
    FirstTurn::Stood(PairTurn {
        site: SEARCH.site(),
        pair,
        from,
        to,
        step,
    })
}

/// **A name one run holds and the other passes by is a question that
/// turned**: the candidate stands in one run and is clear in the other,
/// whether the other goes on to a later candidate, to what follows the
/// search, or ends. Of two names at one place the lesser is the one its
/// neighbour lacks, and it is named whichever run holds it.
///
/// Red with a name read as any other mark (`Parted`), and with the greater
/// of two names, or always the old run's, named as the one that turned.
#[test]
fn a_candidate_that_stands_in_one_run_alone_turned() {
    let (p, q) = ([0, 3], [0, 5]);
    let cases = [
        (
            "the last one gone",
            searched(1, &[p]),
            searched(1, &[]),
            stood(p, Stands, Clear, 1),
        ),
        (
            "a new one",
            searched(1, &[]),
            searched(1, &[p]),
            stood(p, Clear, Stands, 1),
        ),
        (
            "the first of two gone",
            searched(1, &[p, q]),
            searched(1, &[q]),
            stood(p, Stands, Clear, 1),
        ),
        (
            "a new one before it",
            searched(1, &[q]),
            searched(1, &[p, q]),
            stood(p, Clear, Stands, 1),
        ),
        (
            "another in its place",
            searched(1, &[p]),
            searched(1, &[q]),
            stood(p, Stands, Clear, 1),
        ),
        (
            "the second gone",
            searched(1, &[p, q]),
            searched(1, &[p]),
            stood(q, Stands, Clear, 4),
        ),
    ];
    for (what, old, new, turn) in &cases {
        let c = compared(old, new);
        assert_eq!((c.branch, c.parted()), (*turn, None), "{what}");
        assert!(c.turned(), "{what}");
        assert_eq!(c.branch.flip(), None, "{what}: no decision's sign turned");
    }
    let mut stopped = searched(1, &[]);
    stopped.0.clear();
    let c = compared(&searched(1, &[p]), &stopped);
    assert_eq!(c.branch, stood(p, Stands, Clear, 1), "the other run ended");
}

/// **A candidate the new run left unread is no turn, and no parting**: it
/// is the first difference, and what it says is that the new run did not
/// decide. One the old run alone left unread the new one answered, so it
/// turned; one unread in both runs is no difference.
#[test]
fn a_candidate_left_unread_is_a_turn_only_where_the_new_run_answers_it() {
    let p = [0, 3];
    let unread = || {
        let (verdicts, mut marks) = searched(1, &[p]);
        for m in &mut marks {
            if m.candidate().is_some() {
                m.item = MarkItem::Named(Unread, p);
            }
        }
        (verdicts, marks)
    };
    let (clear, stands) = (searched(1, &[]), searched(1, &[p]));
    for (old, new, from, to) in [
        (&clear, &unread(), Clear, Unread),
        (&stands, &unread(), Stands, Unread),
        (&unread(), &clear, Unread, Clear),
        (&unread(), &stands, Unread, Stands),
    ] {
        let c = compared(old, new);
        assert_eq!(c.branch, stood(p, from, to, 1));
        let answered = to != Unread;
        assert_eq!((c.turned(), c.unread()), (answered, !answered), "{c:?}");
        assert_eq!(c.parted(), None, "{c:?}");
    }
    assert_eq!(compared(&unread(), &unread()).branch, FirstTurn::Agree);
}

/// **A parting inside a candidate both runs hold is a parting**, and not
/// the next candidate's turn: one run read the first candidate with one
/// verdict fewer, so it closes the candidate where the other decides on.
/// Red with the close left out of the record: the shorter run's next name
/// would stand against the longer's verdict and read as a turn.
#[test]
fn a_parting_inside_a_standing_candidate_is_not_the_next_ones_turn() {
    let (p, q) = ([0, 3], [0, 5]);
    let c = compared(&searched(1, &[p, q]), &searched(2, &[p, q]));
    assert_eq!(c.branch, FirstTurn::Parted(Parting::Step { step: 3 }));
}

/// **A probe that ran longer in one run is no turn of the next candidate**:
/// the solids' search probes a pair its gate leaves (`topo::census`'s
/// `backstop_instance_containment`) and takes its decisions inside that
/// pair, so the shorter probe closes the pair where the longer decides on.
/// Red with the close put before the probe: the next pair's name, which
/// stands in both runs, would stand against the longer probe's verdict.
#[test]
fn a_longer_probe_of_one_pair_is_not_the_next_ones_turn() {
    let run = |probe: &[Asked]| -> Record {
        let mark = |before, item| Mark {
            site: SEARCH.site(),
            ..candidate(before, item, Role::Choice)
        };
        let mut verdicts: Vec<_> = probe.iter().map(|&p| choice(p, true)).collect();
        let n = verdicts.len();
        verdicts.push(choice(Asked::J, true));
        let marks = vec![
            mark(0, MarkItem::Searched),
            mark(0, MarkItem::Named(Stands, [0, 1])),
            mark(n, MarkItem::Closed),
            mark(n, MarkItem::Named(Stands, [0, 2])),
            mark(n + 1, MarkItem::Closed),
        ];
        (verdicts, marks)
    };
    let c = compared(&run(&[Asked::A, Asked::B]), &run(&[Asked::A]));
    assert_eq!(c.branch, FirstTurn::Parted(Parting::Step { step: 3 }));
}

/// **A check's candidate turned only where the records agree up to it**, as
/// a check's sign does ([`a_check_that_changed_sides_of_a_choice_parts`]).
/// Red with the condition read of signs alone.
#[test]
fn a_checks_candidate_behind_an_earlier_difference_parts() {
    let as_check = |(verdicts, marks): Record| {
        let check = |v: Verdict| Verdict {
            role: Role::Check,
            ..v
        };
        let mark = |m: Mark| Mark {
            role: Role::Check,
            ..m
        };
        (
            verdicts.into_iter().map(check).collect::<Vec<_>>(),
            marks.into_iter().map(mark).collect::<Vec<_>>(),
        )
    };
    let (old, new) = (as_check(searched(1, &[[0, 3]])), as_check(searched(1, &[])));
    assert_eq!(compared(&old, &new).checks, stood([0, 3], Stands, Clear, 1));
    let mut late = new.clone();
    late.0.insert(0, choice(Asked::J, true));
    late.1.iter_mut().for_each(|m| m.before += 1);
    let mut early = old.clone();
    early.0.push(choice(Asked::J, true));
    let c = compared(&early, &late);
    assert_eq!(c.branch, FirstTurn::Agree);
    assert_eq!(c.checks, FirstTurn::Parted(Parting::Step { step: 1 }));
}
