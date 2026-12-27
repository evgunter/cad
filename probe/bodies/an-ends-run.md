**A box of a parameter's values stayed open on a question that it had answered, and so, often, did its members. The question now leaves its answer on the record and nothing else.**

**No document is known to gain from this.** The fault is on main and shown by drawn curves: 485 of 6,500 boxes there, and none with this PR. The documents that were tried drive the same with it and without it ("Is there a document", below). It closes two P2 rows, and a later change to the same walk (PR 11896) builds on it.

A *box* is a range of a document's parameter, computed on as intervals. A *member* is one value in it, computed at `f64`. The *record* is the list of verdicts that a reading leaves, with whatever it left open. A box is certified only if nothing is left open and its record is its member's. ε is the tolerance, 1e-9 m here.

## What was wrong

Where one curve ends on another, the kernel asks whether a stretch about that end lies on the other curve all along, within ε. It bounds the whole stretch at once. If that bound does not decide, it cuts the stretch in half and asks each half, and so on.

The answer was right. But the record kept what was read on the way to it:

- **the bounds that did not decide**, as open readings, though the halves had answered. So the box stayed open. A smaller box did not help, because the members cut the stretch as well;
- **the verdicts of the pieces.** A box cuts where a member need not, because its bounds are wider. So the two records differ even with nothing left open.

## The change

The walk over a stretch is one question on the record, `EndRunRead::Throughout` (`recorded_run`). It has three readers, and all three go through it: the end rule, the reading between two places on a surface (`between`), and one curve against another (`run_on_curve`).

- **An answer leaves one verdict**, whether an end gave it or a piece between. It is true of every member. "On it throughout" means that every piece was decided within ε. For a line it is decided from the ends, given that its reader holds the start on the surface, as before. "Off it" means that one point was decided past ε, and each member has one.
- **An end in the band's gap leaves nothing open beside an answer.** The end rule asks first whether an end is off the surface, and that reading is now inside the question. It was outside it in the reviewed head, where 294 of 60,000 drawn boxes answered and stayed open.
- **No answer leaves what it left before**: the pieces' verdicts, and what was open in the readers that kept it.

No answer changes, only the record.

**The refusal keeps its words.** Where a verdict turns between a box and the value it is held to, the refusal names the decision that turned (`topo::decision_words`). The new question is worded as its readings were, and so are the answers of `MeetRead`, which had lost their words to an earlier change. Twenty-three questions elsewhere have none and have a row.

## What was measured

Drawn pairs, each read over a box at the scalar that certifies, and at five members. A box counts as *failing* if it answers and leaves something open, or if a member that answers has another record.

| | one curve against another, 2,500 drawn | a curve on a cylinder or a sphere, 4,000 drawn |
|---|---|---|
| main's form | 227 fail | 258 fail |
| dropping only what was left open | 10 fail | 192 fail |
| this PR | 0 | 0 |

The second line is the one-line cure, and it is why this PR does more than that.

The review drew wider: lines, circles, ellipses, splines and spirics on planes, cylinders, spheres, cones and tori, over plain intervals. "Failing" is as above.

| ε | drawn | main's form | this PR |
|---|---|---|---|
| 1e-9 | 60,000 | 4,760 fail | 0 |
| 1e-6 | 40,000 | 2,798 fail | 0 |
| 1.37e-12 | 40,000 | 3,557 fail | 0 |

No answer moved in any of them. Through the public readers, a curve against a surface certifies 2,740 of 19,029 boxes against 2,692 with main's form, and two curves 2,511 of 17,731 against 2,406. These were read at `1caf2592056`, before the last merge of main, which does not touch the reader.

## Tests

In `geom-brep`, `curve_pair::end_run_rows` and `curve_face::run_question_rows`:

- the eight boxes in the P1's row, whose members all decide the stretch: fails with main's form;
- a short arc against a line, two boxes that cut where a member does not: fails with main's form and with the one-line form;
- the P2's two circles, whose member left the reading open in a box that closed: fails with main's form;
- a stretch on a wall, and one that leaves it between its ends, leaves one verdict of the right sign, by each reader: fails with both;
- a stretch that is not decided leaves what it read, and does not name the new question;
- `ladder_question_rows::each_question_has_the_words_its_readings_had` lists the new question and the answers of `MeetRead`;
- the two draws above, at a fixed seed, in the slow set: each fails with both. The draw on a wall also holds each member's answer to the curve's distance from the wall at 65 points.

The comment in `either_way_rows` that excused a rare failure by the P2 is gone, since that failure can no longer have that cause.

## Is there a document

None found. Looked at:

- **A ball sunk in the top of a block**, its height the variable, which leaves two of these readings open (`EndRunRead::At`) from ±2e-6 m on. Subtracted, intersected and united, at six widths from ±1e-6 to ±1e-4, up to 8 leaves each, with main's form and with this one: every count is equal, and the two readings stay. The stretch is itself undecided there, so there is no answer to keep. (It was driven on another branch, `boxfinish/the-sine-and-cosine-of-an-arcsine`, which such a ball needs to certify at all.)
- **The fast tests** of `topo`, `sweep`, `editor-core` and `verbs`, 14,484 of them, with a build that stops wherever a stretch was cut and then answered ([run](https://github.com/evgunter/cad/actions/runs/52098010520)). 30 stop, and 7 of those are over a box: whole bodies in `sweep` and `topo`, such as a disc moved by a boxed turn and a dome with a slit. None is in `editor-core`, where the documents are, though its tests have flats whose edges end on an arc that they leave at a tangent: stadiums, filleted boxes, and a tangent arc whose radius has a tolerance.

Not looked at: a ball with a square tube through it, whose drive does not end on that other branch, and the documents of the slow set.

## Rows

- Closed: `an-ends-run-is-left-open-over-a-box-whose-members-all-close`, `a-member-can-leave-an-ends-run-open-in-a-box-that-closes`.
- New, all P2: a member that answers over a reading its box closes the other way, moved out of the second of those; the questions with no words; and a span given backwards, for which two curves' reader can answer no meeting over a box whose members all cross. That last one is on main too, was found by the review's draw, and no document is known to meet it: a span's parameters are meant to rise, and nothing holds them to it.
- `a-run-on-one-line-with-no-tie-at-its-ends-refuses-under-some-orders-of-a-joins-segments` has its cause and waits on another row.

## Checks

The head is `d52a0f5bfbd`, with main merged at `b546a8ec11c`.

- Hosted, the fast tests of `geom-brep`, `topo`, `sweep`, `editor-core`, `mesh`, `verbs`, `step-export`, `step-import` and `stl`, at `1caf2592056`, before that merge: 20,403 of 20,403 at 1e-9 ([run](https://github.com/evgunter/cad/actions/runs/52146042408)) and at the least tolerance, 1.37e-12 ([run](https://github.com/evgunter/cad/actions/runs/52146044753)). Not run hosted at 1e-6 since the review.
- Local, on the head: the new rows and the end rule's others at the three ε, the workspace check, clippy on `geom-brep` and `topo`, the gates, the doc gate and `work.py lint`.
- Local, at `3b554b279a1`, before the review: the slow tests that a shorter record could move. `corpus_finish_count`, the cup and the vessel of `the_lanes_record_alike_at_the_nominal_interval`, `kept_proofs`, and the plate and boss of `m10_10` pass. Two of `sym_9_retry_interval` fail with the same counts under main's form (`main-red-sym-9-the-ladders-receipt-reads-symbolic-1492-against-its-pin-1436`).
- The rest of the slow set was not run.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWUUT2ArBPwEbJ4dDZ8
