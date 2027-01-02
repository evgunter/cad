# PR 12000: what becomes of each finding

Reviewed at 7a6dda6c494 (one FULL review), APPROVE-WITH-FIXES, no MAJOR. The report is below, whole.

| Finding | Decision |
|---|---|
| MINOR 1, a tie drops what the paths left in band, and the doc says it does not | **Fix, by proof or by record.** First try to prove that two pieces no wider than the zero tie every member (and look for a break: a piece whose width the box leaves in band, a ring longer than the zero whose two pieces lie apart). Proved: the doc states that geometry in place of the false sentence, and a row holds the box and its members to one answer. Broken or not proved: the tie keeps those rungs open. A break is a MAJOR and comes to the orchestrator at once. |
| MINOR 2, the fault that no row turns red can be reached | **Fix**: the topo row at `f64` from the reviewer's scene. The body's sentence goes, but for a bare Unsaid. |
| MINOR 3, no words for the new questions | **Fix**: words for both, beside the planar twin's, and the open row's list. |
| NOTE 4, a degenerate path beside one that passes | **One sentence** in `PathRefusal::ending`'s doc. |
| NOTE 5 | Nothing. |
| Style Q1, `loop_side`'s header; Q5 and Q2, `path_ring_side`'s doc; "After every pair"; the premise that nothing checks | **Fix**: one statement of the premise, and that the ladders do not check it. |
| Style Q3, the second loop in the row; Q4, the times | **Fix** if it reads better; the times taken again at the profile CI uses, and the rows cut to what a fault needs if they are over 10 s there. |
| Style Q1 (one question under three names), Q7 (an `ask` whose ending may abort) | **One row** in `work/leafrecord/`, P3, naming `work/selftouch/a-ring-on-a-round-face-has-two-readers-and-needs-one.md`. |
| A spline wall over a box is not covered | **Body**, as what was not tested. |

Then main, merged in the same push. No delta review, unless MINOR 1 ends in a change of what the tie records.

---

# Review of PR 12000 at 7a6dda6c494: **APPROVE-WITH-FIXES**

There is no MAJOR. I found no false certificate. The fixes are one false sentence in a doc, one missing row that can go red, and words for the new question.

"Main" below is the merge base 405b44efc9d, not today's main. ε is 1e-9 throughout.

## Findings

**MINOR 1: the doc says a tie keeps what the paths left open, and it does not. DEMONSTRATED, sure.**
- `path_ring_side`'s doc says: "No side said, and a tie, are answers too, and a reading that a path left undecided on the way to one of them stands beside it, so no box is said to have none where a member may have one."
- For a tie this is false. `SideReading::Width` answers `Tied` as an answering rung of an `Any` climb, so every path rung kept in band ahead of it is superseded and leaves the frame.
- Scene: a `ball_poled_y` ball with a capped ring near its seam, less a block whose face stands 0 to 0.8 zeros off the seam's plane.
  - The ring's first question is answered Tied over the box. The trace shows its paths ending `Err(Band)`, and none of them is on the record.
  - What stays open there is two `SectorRead::Straight`, and one `RingSide` that I read as the later question's. So this leaf does not certify.
- On main the same box records 168 `WindowRead::Gap`, 48 `SpanRead::EndChord` and 24 `EndRunRead::Off` escalations. The head has none of them.
- I found no harm. 150 drawn rings at 5 offsets within ±0.97 zero are tied at every member (750 readings).
- The likely reason (BY-INSPECTION, likely) is that two pieces no wider than the zero put each path's end within the zero of the second edge's plane, so a member's path passes too. That geometry is what the doc should say, in place of the escalation.

**MINOR 2: the author's fault that no row turns red is reachable. DEMONSTRATED, sure.**
- The same ball, with the cut 0.45 zeros off the seam, at `f64`. All 12 paths of the first question pass, and they leave `SpanRead::EndChord` in band beside Tied.
- The head's record has 11 such escalations. With the undecided readings dropped beside an answer, it has 0.
- That fault is green in all 112 `chord_join::` rows and in both new sweep rows. The scene is cheap at `f64` and would make the row. The body's "I found no scene that reaches it" can go.
- It reaches the tie. For a bare Unsaid I found no scene either.

**MINOR 3: the new question has no words. DEMONSTRATED, sure on the fact, likely on the relevance.**
- `topo::decision_words` returns `None` for `RingPathRead::RingSide` and for `RingTied`. Its planar twin `ChordJoinRead::RingSide` has "which side of a section across its face a hole lies on", and `FateRead::RingSide` has words too.
- A ring whose side turns between a leaf and its witness would be reported as an unnamed decision. `QUESTIONS` (`boolean/mod.rs`) is documented as the questions this crate asks through the reader door.
- The paths' own readings had no words either, so this is no regression. The open row `questions-that-can-turn-between-a-leaf-and-its-witness-have-no-words` lists its questions by hand and now misses these two.

**NOTE 4: a degenerate path beside one that passed is dropped in silence. BY-INSPECTION, unsure.**
- `PathRefusal::ending` says that a narrower box may offer another path. But `settle_frames` turns "degenerate beside a pass" into a pass, and the door drops its unsettled flag when it answers, so Unsaid carries nothing open.
- A decided zero is every member's, so only an enclosure of no finite length could matter. I have no scene. Main was as silent there.

**NOTE 5: the new record line for an all-degenerate refusal. BY-INSPECTION, likely.** It now leaves `DoorRead::Unanswered`. The operation fails on it, and `classify_replay` bisects a failed node before and after. I found no caller that goes on past it.

## The claims

1. **The division holds the premise: held.**
   - Every way in is `rehome_rings`: from `join`, from `place_piece` (a divided ring, a lone strut) and from `join_lone_ring`. Only the split and the boolean construct a `ChordJoiner`. No blend or turn calls it; `merge_faces` uses only `SegmentCurve`, in a test.
   - 70 boxes: a closed one-edge ring on a ball (both poles) reached at its middle, a sector's edge on a cone and a torus, and a square's side on a rod, each in 7 ranges that include one reached only at the box's corner.
   - Where the cut meets the ring at some members alone, every box is refused with something open and the ring is never sided.
   - Where the ring lies on the cut throughout (±0.5 zero), no side is asked.
   - Where it is clear throughout, the ball's (one pole) and the rod's build closed and agree with their members. The cone's, the torus's and the other ball's refuse with something open.
2. **A box's answer is each member's: held where I could reach it.**
   - About 300 drawn boxes (rod, cone, ball, torus; one to three rings; less, meet, split and a narrow tool), each against 5 members on whole record and cells.
   - 46 certified, 33 of them with a ring sided. None parted from a member.
   - In and Out are covered. Tied is covered only by the ball's seam. Unsaid did not occur in the drawn boxes.
   - **A spline wall is not covered over a box**: no lofted seed finished inside 60 s and 7 GB, and no lofted `f64` seed asked the question.
3. **Unsaid and tied:** see MINOR 1 and 2.
4. **Refusals: held.** 132 boxes on both builds: the same bodies and refusal texts (digits masked, cut at 260 characters), the same count of escalations, and the same first one with the same finality. None of those had `RingSide` first, so for a ring left in band the evidence is the seam scene alone. By reading, the head calls a question final only where everything left open is, so it can bisect where main refused for good and not the reverse.
5. **Callers go on from the side alone: held** by search. The one miss is the words (MINOR 3).
6. **Nothing moves at `f64`: held.** 1,113 seeds of my own draw on both builds: body, volume, refusal and escalations are the same in all. 713 records differ in length. That is far more than the author's 12 of 4,000, because my draw is all rings on curved walls.
7. **The rows can fail: partly.**

| fault | topo `chord_join::` (112) | the two sweep rows |
|---|---|---|
| tied recorded as outside | 1 red, the new row | green |
| a path rung in band answers Out | 4 red, the new row among them | green |
| what was left open is dropped beside an answer | green | green |
| the same, beside a refusal | green | green |

The last is nearly no fault: the door still records the refusal's own margin, and only its finality could differ.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8.

- **Q1, sure, matters most.** "Which side of a division is this ring on" is now one recorded question under three names with two answer types: `ChordJoinRead::RingSide` and `FateRead::RingSide` through `loop_side`, answering `DivisionSide`, and `RingPathRead::RingSide` with its own `RingSide` and `Answer`. Two of them differ only in their enum. It is no fifth answerer, since the reader was there before. `loop_side`'s header calls itself the one home and does not name this one. MINOR 3 comes of that.
- **Q1, sure.** `ring_in_run` is asked straight after, answers the same question and is not under it. So one ring's side is one verdict where a path decides, and where none does it is an Unsaid or an escalation followed by the door's readings. `work/selftouch/a-ring-on-a-round-face-has-two-readers-and-needs-one.md` is the row.
- **Q5 and Q2, sure.** The doc of `path_ring_side` is over 60 lines, pieced from 17 commits by blame. It states "the first path speaks for the whole ring" and its premise in three paragraphs. The new paragraph is the one that carries the false sentence. The detours paragraph after it opens "After every pair" and has lost what it followed.
- **Q5, likely.** "A ring that meets the run at some members of a box alone is not this question's to find" is a premise nothing here checks. Main's longer record showed a breach by accident, and now nothing does. My hunt says it holds. `paths_rung` says the ladders do not check it, and this doc could say so as plainly.
- **Q7, likely.** `Err((Box<JoinError>, Result<AttemptEnd, Aborts>))` is hard to read: a pair built so that the closure can hand back its second half, boxed for clippy, for a list of one attempt `[()]`. It uses `ask_in_turn` only because `ask` has no way to abort. An `ask` whose ending may be `Aborts` would be plainer. Other callers may have the same shape; I did not sweep.
- **Q3, unsure.** The loop over `says` at the end of `a_rings_side_is_all_that_its_record_holds` is a second test inside the first.
- **Q4, unsure.** In `.config/nextest.toml` the new sweep rows are listed at 70 s and 20 s at opt 0. Together they took 16 s at opt 1.

## Ran, and only read

- **Ran:** my own crate against the head and the merge base at opt 1; the author's two sweep rows inside it; topo's 112 `chord_join::` rows, clean and under four faults.
- **Only read:** the drive's classification, the ladder and the door, `fate::rehome`, the new P3 row (I did not re-measure its table), and the audit rows.
- **Not run:** other ε, clippy, the gates, `ring_path::` and `loop_side::` under the faults (they ran past my time limit), and a spline wall over a box.
- **Kept:** commit d5e8d980a11 in `/home/user/rv-12000`, under `probe/rv-12000/`, not pushed. `head/src/bin/tie1.rs` with arguments `0.95 0.07 0.03 0.45` is the scene of MINOR 2, and with `0.95 0.07 0.03 0 0.8` that of MINOR 1. `touch.rs` is claim 1, `lab.rs` claim 2, `cmp.rs` claims 4 and 6, and `faults.patch` claim 7.
