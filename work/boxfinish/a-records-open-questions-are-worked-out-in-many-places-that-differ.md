---
id: a-records-open-questions-are-worked-out-in-many-places-that-differ
kind: issue
title: What a record leaves open, and whether a smaller box may settle it, is worked out in many places, and they differ on one record
status: closed
opened: 2026-12-27
closed: 2026-12-28
priority: P1
cost: M
---


**The rule** (ERROR-DESIGN E6): a leaf certifies only if every question is answered
definitely; one left undecided bisects it; and it is refused as a sliver only where no
smaller leaf could decide its question. So a record is asked two things: is anything left
open, and may a smaller box settle it?

A record can say *open* in three ways, and no function reads all three:

- **E**, an escalation (`Recorded::escalations`);
- **U**, a search's candidate with no answer (`CandidateRead::Unread` or `Undecided`, a mark);
- **A**, a question that ended on no margin (`DoorRead::Unanswered`, an ordinary verdict).

Findings only, on main `4af55431ce0`. "Seen" is a scratch row that put one record to each
reader, or a count over tests; the rest is by reading.

**Cured (2026-12-28).** `Recorded::left_open` is the one reading of the first question. PR 11966 put
`open_question`, a frame's own stretch (`rests_since`, and so `read_candidate` and
`rests_undecided`), `members::trial` and the fuzz's copy of the driver's rule on it. After it:

- **2.** The reader door (`read_in_turn_with`) hands an A on beside an answer, as it does an E and a U. A
  candidate left on an escalation it does not name again, since the escalation speaks for it.
- **4.** An agreeing ladder passes a rung kept in band only where nothing is open on no margin beside its
  slivers (`Run::passed`).
- `undecided_in` keeps all three for a second asker.

**Where the rest is:** `Wanting` in `a-search-refuses-on-what-it-set-aside-and-keeps-its-escalations-alone`;
3 in `work/attempts/a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node.md`;
the second question, 4 to 9, in `whether-a-smaller-box-may-settle-what-is-open-has-many-answers`. What
follows is as it was found.

## Who asks whether anything is open

| reader | E | U | A |
|---|---|---|---|
| `log_read`, then `left_unread` (`editor-core/src/drive.rs:2560`, `:2545`) | yes | only where the records first differ at it | no |
| `open_question` (the same file at `1ca79758a1c`), after `log_read` | by `log_read` | yes | yes |
| `Frame::rests_since` (`geom-core/src/k_stats.rs:611`), for `read_candidate` | yes | yes | no |
| `rests_undecided` (PR 11247, open): `rests_since` by another name | yes | yes | no |
| `read_in_turn_with`, beside an answer (`k_stats.rs:2145`) | yes | `Unread` alone, since `Undecided` has its escalation | no |
| `Wanting::left_by` and `reading` (`:4491`, `:4481`) | yes | no | no |
| `undecided_in` (`:1745`), what a kept value leaves with its second asker | yes | no | no |
| `Run::passed` (`ladder.rs:908`) | yes | no | no; a thread flag says it, set by `ask` and not by a bare `unanswered()` |
| `pair_under_signs` (`topo/src/census.rs:5626`), `pair_reads.rs:85`, `stands.rs:417`, `point_touch.rs:354`, `past_a_clearance` (`geom-brep/src/curve_face/pose.rs:529`) | yes | no | no |
| `members::trial` (`geom-core/src/test_support/members.rs:219`) | yes | no | no |
| `agreeing_ladder_members_fuzz.rs:285`, `:436`; `said` in `ladder.rs:3168` | yes | the first difference; any | no |

`trial` says that it counts "what a leaf certifies on". Many rows ask
`escalations.is_empty()` for themselves in the same sense.

## Who asks whether a smaller box may settle it

| reader | which escalations | what it calls final |
|---|---|---|
| `indeterminate` over `log_read` (`drive.rs:2569`) | the first | `terminal_sliver` |
| `Wanting::may_settle` (`k_stats.rs:4524`) | any | `terminal_sliver`, or a point margin |
| `Wanting::rests` (`:4537`), `read_in_turn_with`'s `all_final` (`:2199`) | all | `terminal_sliver` |
| `Run::passed` (`ladder.rs:908`) | all | `terminal_sliver`; at a point scalar, everything |
| `speaks` (`census.rs:5667`) | by height | `terminal_sliver` |
| `EngineRefusal`'s `terminal` (`topo/src/clearance.rs:3999`) | one | `terminal_sliver`, or poisoned |
| `refinable` (`geom-brep/src/props/quad/run.rs:885`) | one | anything but an enclosure that is no sliver |
| the recourse sentences (`geom-brep/src/recourse.rs:499`, `certify.rs:1516`, `topo/src/validate.rs:4103`) | one | not `over_a_box`, or not an enclosure; a sliver over a box is told that a narrower box decides it |
| rows: `ray_walk.rs:2112`, `loops_meet_rows.rs:373`, `either_way_rows.rs:164`, `reduce.rs:13199` | all, or any | `terminal_sliver` |

## Where they differ, with the record

**1. U or A alone** (seen). The record of one unread candidate, or of one `ask` that ended
`AttemptEnd::Unread`. `open_question` says open. `Wanting`, `undecided_in` and `trial` say
nothing is. `rests_since` sees U and not A: a candidate that is said clear over an unanswered
question leaves nothing at all. *Right:* `open_question`. `trial` can pass a box that the
drive will not certify.

**2. An answer over A** (seen). `ask` answers, and the A inside is gone, where an E or a U would
stand beside the answer. *Right:* the door treats the three alike. Whether the A may go is
the reader's to say, as it is for an E.

It happens: 603 answers in 18 tests of the six kernel crates' fast set (18,807 tests, one
seed), all under three questions of `topo`: `RuledRegionRead::Read` 433,
`SphereRegionRead::Read` 162, `CarrierTouchRead::OffFace` 8. No other door that was counted
(`read_candidate`, `Wanting`, `step`, `undecided_in`, an agreeing ladder, `pair_under_signs`)
let go of a U or an A.
(At 9b4be97cf89 it is 8 and not 603: the region readings leave no A now, and the 8 of `OffFace` stand.)
**None that was traced is wrong.** Four of the region tests were: each A there is a leg's
crossing reading that refused over windows (`PathMet::held`, `topo/src/region.rs`), and the
path passed it because every window is decided off the leg. The 8 of `OffFace` certify
nothing: they are at `f64`, in two rods' unions that all refuse, and each answers "not
certified off the face", on which the span's reading refuses or a plane places the touch
itself.

**3. A run passed over** (seen). `OpenRuns::passed`, and every `splice_superseded`, takes E
off the record and leaves U and A. So a run that its reader argued the answer does not rest
on still reads as open to `open_question`. That is safe and costs a certificate. In the
region readings of 2 only the question around them hides it. *Right:* a run passed over
leaves none of the three. `step` does so already.

**4. A sliver beside U or A** (seen). An agreeing ladder answers past a rung kept in band whose
record is one sliver and one U, or one sliver and a bare `unanswered()`; the U or A stays on
the record. `log_read` refuses the same leaf for good, as the sliver speaks. *Right:* the
rung is open, as a smaller box may read the candidate
(`work/attempts/a-question-unanswered-over-an-unread-candidate-counts-as-final.md`).
For the leaf, it depends on which came first, and the record cannot say: a mark is placed
among the verdicts (`Mark::before`) and an escalation is not placed.

**5. A sliver, then a straddle** (seen). The drive refuses for good; `Wanting`, `ask` and a
ladder say that a smaller box may settle it. *Both are right, of two questions.* A node's
record is a sequence: every smaller leaf meets the same sliver first, so the first speaks. A
`Wanting`, an `ask` that ended and a ladder hold alternatives: any one settled may answer, so
it is final only where all are. A caller has to say which it holds.

**6. A poisoned margin** (seen). The drive and `may_settle` say a smaller box may settle it;
`refinable` and clearance's `terminal` say none may. *Right over a parameter box:* it may, as
a divisor's enclosure can leave zero behind. The other two cut a face's own cells, and each
says why at its site.

**7. A point scalar** (seen). At `f64` nothing narrows, and `may_settle`'s own doc says so, but
it answers yes for a poisoned margin and for two bounds that `straddle` joins. For the second
the margin itself says `over_a_box`
(`work/attempts/a-point-ladder-over-boxes-is-not-caught-where-a-rung-only-straddles.md`).
*Right:* no.

**8. A decided sign that a gate rejects** (seen). It is minted with `terminal_sliver: false`,
so every reader says a smaller box may settle it, and none can
(`work/certread/a-gate-rejection-of-a-decided-enclosure-bisects-to-budget.md`).

**9. `read_in_turn` that ends `Unrecorded`** (seen) leaves none of the three: `ask` adds the A
by hand, and so do two callers. No reader of the record can see one that does not.

## The one form

One reading of a record in `k_stats`, and every reader above goes through it:

    impl Recorded { pub fn left_open(&self) -> LeftOpen }

`LeftOpen` holds the first escalation, the first unanswered candidate's site and whether a
question ended unanswered. It answers `any()`, and one of two for the second question, so that
the caller says what it holds (5):

- `in_turn()`: the first speaks, for a node's record;
- `either()`: final only where every one is, for alternatives. This is `Wanting`'s fold.

U and A have no margin, so both count as what a smaller box may settle. Whether one escalation
may be settled is one method of `Indeterminate`, which 6, 7 and 8 are cured in, and which the
drive, `Wanting`, the ladder and `speaks` share.

A frame's own stretch (`rests_since`, and `rests_undecided` once it lands) is the same reading
from a mark onwards. A door that lets go of a run takes off, or hands on, all three together
(2 and 3).

**Order.** First `left_open` with `any()`, for the readers of "Who asks whether anything is
open": it finds more open than today in 1 and 4, so its certified leaves are counted before
and after. Then 3, which gives certificates back, and is
`a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node`'s rule in
`work/attempts`. Then the second question.

**Not known:** which was first, a mark or an escalation (4), until an escalation has a place.
The drive's `open_question` and PR 11247's `rests_undecided` are other lanes' and land first.

**Done when** no reader outside `k_stats` works out either question from a record's channels,
the rows' copies among them, and a row puts each record of 1 to 9 to the one reading.
