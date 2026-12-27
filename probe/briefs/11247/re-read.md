# PR 11247, the re-read at cc13f2a502e: decisions, then the report

**r1: fix.** `FaceFree { clear: false }` is no "clear": it goes to `Unread`, as `Deferred` does, so its
name stays on the record. Sort `Examined` from `holds()`'s three answers in one place and not from a
`bool`; `Lies` and `Along` with nothing recorded keep `Clear`, with their reason said there
(`lying_in` asks again).
First look whether the covered line arm with one end on the carrier can say more than `false`: the
cover puts the line on one closed side, and `line_touch_inside` has just answered that it touches
nowhere inside. If that shows that the rest of the edge meets the face nowhere, the arm says so, and
the event is `clear: true` where its end is certified off the face. If it does not, say in one
sentence what it leaves out.
Rows: one unit row over the event's sort, and one driven pair (a declared glue, an end off the face at
a vertex of the other body) whose record is read; count how often `clear: false` comes up over the
declared-glue rows and the corpus. An `Unread` that comes up on ordinary glued parts is told to the
orchestrator before the sha: a coming change splits a leaf that holds one.

**r2: fix.** The body is rewritten to the code at the head.

---

# Re-read of PR 11247 at cc13f2a502e: APPROVE-WITH-FIXES

Both MAJORs are cured and all four mutants go red. One MINOR in the code and a stale body are left. Probes are on `review/screened-pair` (9dae31ff95e).

## MINOR

**r1. An unanswered `FaceFree { clear: false }` is named `Clear` in the search.** BY-INSPECTION, sure of the code, unsure that it bites.
- `holds()` says `Unanswered` for it, but `examine_pair` returns `Examined::of(recorded)`, which is `Examined::Clear`. So `read_candidate` drops the candidate's name and verdicts, as if every member had it clear. `PairHolds::read` would say `Unread`.
- It is reachable: the covered line arms with one end on the carrier call `Placement::declared([Some(h), None], false)`, so an off-face end there always gives `clear: false`. The other source is an end whose trim gave no verdict.
- On a789c9d122 and on main such a pair was `Recorded`, so `Stands`: its name stayed on the record. Now a pair that nobody read clear leaves nothing, unless the separating test was open. `REDUCE_EDGE_FACES`'s "a pair is clear where it leaves nothing the operation builds from" may cover the first source. It does not cover "no verdict from its trim".
- `Lies { recorded: false }` is also `Unanswered` and `Clear`, but there the doc says why (`lying_in` is asked again). `FaceFree { clear: false }` goes into no list.
- None came up in my 576 Booleans, which declare no glue. Either name it unread, or say at `Examined::of` why it is clear.

**r2. The PR body describes the old code.** Sure. It still has `separating::screened` and `Screen::read`, `a_pair_read_again_later_is_not_answered`, the verification table at a789c9d122, "its driven row is held for this PR's fix pass", and the list of other callers without `replace_face` and `draft`. It says nothing of `PairHolds`, `FaceFree`, `read_behind` or the order.

## 1. M1, where the test stands: right

- **By reading:** nothing else in the crates holds a position in the open frame's escalations. `Since` holds a count and compares it for inequality, `LeftOnce` holds marks, and a mark's `before` counts verdicts. An inner insertion never lands ahead of an outer run's start.
- **By a row**, `rsp_nested_and_shared_runs_keep_the_order_they_were_asked_in`, green on the head and red with the test pushed last:
  - three tests deep behind something already open
  - an answered pair inside an unanswered one
  - one shared open reading under three pairs
  - a `Kept` reading that has a test and a run of its own, asked in a detached frame and spliced, asked again outside, and replayed in another frame
  - `rests_undecided` around all of it, twice
- **The block along the cone-ended rod**, my own scene and bisecting loop, depth 6: 79.7% certified, 0% before. The test read on the record as main reads it gives 78.1%.
- I did not run your `the_part_that_is_clear_certifies`.

## 2. M2, the count: holds

Two runs, 576 random Booleans at f64, no declared glue.

| | before | now |
|---|---|---|
| parted pairs, read behind the test | 390 | 873 |
| of them read as sharing a point | 83 | 0 |
| off-face ends among them | 83, `Recorded` | 178, all `FaceFree { clear: true }` |

**Is `clear: true` ever said where the edge does touch the face?** Not in what I drew. An oracle samples each edge read clear, bisects where the residual turns, and places every point on the carrier in the face's trim. Over 3,045 edges read clear and not parted (346 `FaceFree`, 2,699 `None`) it found no point of the face. As a control, it found the shared point in 3,190 of 3,190 pairs read `Recorded` or `Pierce`. It samples 200 steps an edge, so it can miss a touch between two samples that does not cross.

**Can the lookup alone still give `Recorded`?** No, by reading. The lookup returns `FaceFree` only. `Lies { recorded: true }` in `lying_on` asks `held_here`, or that every end is `Recorded`. `CurvedEvent::lying` turns `FaceFree` into `recorded: false`. `factored_crossing`'s own `Recorded` comes from `node_landing` in this face. `Along { recorded: true }` and the spline arms place their ends on the face's own boundary.

## 3. The mutants: all red

| mutant | red row |
|---|---|
| `walk_pairs` always answering | `a_refusal_that_reads_nothing_leaves_the_test_open` |
| `examine_pair` always answering | `an_edge_no_arm_reads_leaves_the_test_open` |
| `examine_pair` taking an `Err` as an answer | the same row |
| `rests_undecided` ignoring an unread candidate | `a_pair_with_no_answer_leaves_the_turning_gap_open` |
| new: the test left behind the run | `a_test_that_stays_stands_ahead_of_the_reading_behind_it`, `a_refused_certificate_leaves_the_test_open_ahead_of_it` |

## 4. The style items

- **S1, S2, S4, S6: done.** One home for `rests_undecided`, no "screen" left at this door, the events sorted by meaning with `Pierce` in, a named answer.
- **S3: done as a reason.** `stand_clear`'s doc says why it asks second. The two orders stay two pieces of code, which I would accept.
- **S5: done but for r1.** `holds()` is the one sort, and r1 is the place that turns its three answers back into a `bool`.
- **S7: the sentence is mended** for an end that another face holds. r1 is what it leaves open.
- **S8: done**, said in the doc.
- **m2: done.** The new row for the two callers is right to ask first what a parted member would answer for `OnlyJoined`.

## What I ran, and what I only read

**Ran:** the two f64 runs, the rod scene, and 23 `topo` rows (22 of the crate's, and my nested one) under five mutants and none, at opt-level 0.

**Only read:** the merge in `walk_pairs`, which I found nothing wrong with, `factored_crossing`, the tracker rows, and the editor-core rows. I did not repeat the box hunts of the first review.
