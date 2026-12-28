# PR 11971: decisions of the orchestrator, and the review

Review of 7f2591ea49a: APPROVE-WITH-FIXES, 0 MAJOR, 5 MINOR, 3 NOTE. No second review unless a decision below brings out a lost answer or a false certificate: the orchestrator reads the delta.

| Finding | Decision |
|---|---|
| M1 (an end level with an edge on another line opens the box) | TAKEN. The edge's line is asked in the same climb as its ends, and one decided "no" settles it. Rows: the review's pose with the third end at 0.75 + s over the box, whole record against the nominal and both ends of the box (one definite "no", nothing open but the known `GermOrderRead::Side`), red with the old order. The `# Errors` text says which members part. |
| M2 ("what it left open stands" holds for one of four kinds) | TAKEN, by order of merging. `undecided_in` is made whole in a PR of its own (the row `a-records-open-questions-are-worked-out-in-many-places-that-differ`). If that is on main first, the sentences are true as they stand and are left. If this one goes first, the door's doc, the `#[expect]` reason and F104 say "every reading it left escalated", and name the row. |
| M3, the second run's open readings dropped | TAKEN: the drawn box 16523 becomes a row as a written pose. It must hold `SectorPairRead::Overlap` and `GermOrderRead::Side` open, red with the readings dropped. |
| M3, the far end's place not asked | TAKEN: look for a pose from the reasoning, not by drawing (an end whose far end lies past the edge's own, or in band of it, from either side). If there is one it is a row. If there is none, the question goes, since nothing needs it. |
| M4 (the cost) | TAKEN: the body has the review's table. One profile of n = 80: the share of the parting itself against what the larger body costs. If the parting's own share is more than a tenth, S8's set is built once and not for each end. |
| M5 (tier 3′ near the band) | TAKEN: the body says what was drawn, and the 18 of 1,891. |
| N1 (a vertex with no corner) | TAKEN: the seed and "main does the same" go into `a-cut-names-an-edge-its-tools-parts-join-in-some-orders-only` as evidence. |
| N2 (a second cut) | TAKEN: the two counts in the body. |
| N3 (topo's page is silent) | TAKEN: a short clause, in the present tense: when an operation is done a second time, with what changed, which refusal speaks, and what stands. It describes this change and binds nothing else. |
| S1 (one operation written twice, in `reduce.rs` and `fate.rs`) | TAKEN, in this PR: one function that says of an end and an edge *parts it here*, *no*, or *in band*, in one climb with the line. What a caller makes of *in band* is the caller's, said at each of the two. M1 is what two copies cost. If the two ask different questions after all, at most ten lines on which, before anything else is built. The rows of `fate.rs`'s parting run at the three ε, and its answers over main's drawn sets do not move. |
| S2 (ask before the first run which pairs need it) | A row, P2, `cost: M`, `design: true`, with M4's table as its reason. Not here. |
| S3, S5, S7 | TAKEN: the docs say what is so and do not argue; "first pass" is swept through `ops.rs`, `cuts_in_result` and `interior_cuts.rs`; `PartInFaceRead`'s doc says of which pairs it is asked. |
| S4 (`rides`, a flag for "do not settle me") | TAKEN if a list of its own is no larger than the flag; else one sentence why not. `Lines` as a parameter stays. |
| S6 (a row that cannot tell the first refusal from the second) | TAKEN: the row holds something that only the first run's refusal has. |
| S8 | with M4. |

---

# Review of PR 11971 at 7f2591ea49a

## Verdict: APPROVE-WITH-FIXES

There is no MAJOR. I found no false certificate, no wrong solid, and nothing that main builds lost or changed. There are five MINORs. M1 is the one I would hold the merge for. M2 and M3 are small.

**How "main" was read.** One instrumented build of the head, with switches that turn off the second run and `tie_breaks_after`'s new order. By inspection these are the only two ways the diff changes an f64 answer. I did not build main itself.

## MINOR

**M1. An end that has nothing to do with an edge, level with one of its ends, changes the record and leaves a box open** (`reduce.rs`, `parts_at`). DEMONSTRATED, sure.
- `Short` is asked, recorded and allowed to refuse before the edge's *line* is asked. So any edge lying in the same face counts, however far off it is.
- Pose: the two grooves of the PR's own row (`CROSS` over [0,1], `FLUSH` over [0.25,0.75]). A third wedge lies on another line, y = 3.5, 1.5 away. Its end is at 0.75+s, and its cap is oblique so that no other reading is level with it.
- All 8 members drawn over s = ±1e-3, and the nominal, build one identical body. The box's second run refuses `Escalated(PartInFaceRead::Short)`, and that is the only thing open.
- The members' own records differ: `PartInFaceRead::Short` is Positive at some and Negative at s = 0. By E6 a leaf on one side of that pose then reads as a flip against a witness on the other, so its mass would be refused with nothing changed.
- With the third end at 0.6+s, the box builds and agrees with its members. Only `GermOrderRead::Side`, the known one, stays open.
- `fate.rs`'s `Run::stands` puts the line in the same climb, for this very reason ("one that is decided against says no, whatever the others leave open"; `wedges_a_gap_apart_and_in_band_of_one_line_build`).
- The `# Errors` text ("where some members part a piece and others do not") is false here: no member parts anything in that pair.
- Replay: `SHEAR=1 ALIGN=1 boxes 0 2 1 1`.

**M2. "What it left open stands" holds for one of four kinds** (`ops.rs`, `boolean_door`; ledger F104). BY-INSPECTION, sure of the code, unsure that it can be reached.
- `k_stats::undecided_in` keeps `recorded.escalations` alone. `LeftOpen` also has `unread`, `undecided` (a candidate whose escalation was superseded) and `unanswered`. `drive.rs`'s `open_question` acts on all three.
- `dropped_under("F104")` drops them where the second run refuses. The box is then refused whole on the first run's overlap, and not split.
- I looked for a witness and found none. Ten f64 second runs refused with an `undecided` mark, and one did inside a box's log, each beside an escalation. None had `unread` or `unanswered`.
- The head commit's message, the `#[expect]` reason, the door's doc and F104 all claim the whole.

**M3. Two mutants the brief names survive every row I ran; neither has a row by my reading.** DEMONSTRATED for the sweep rows, likely for the rest.
- *The second run's open readings dropped.* It is a real defect: with it, drawn box 16523 (`DIST=1`) refuses `Overlap` with nothing open while its members build. Without it, that box is open on `SectorPairRead::Overlap` and `GermOrderRead::Side`. The editor-core row "across the pose where the grooves end together" does not reach the door: in my replay of that document, the wedges' union refuses first and no second run starts.
- *The far end's place not asked.* No sweep row fails, and 600 drawn documents came out alike. `parts_at_rows` draws `far`, but compares a box with members under the same rule, so it cannot see this. Either a pose needs the far end, or the check has no shown use.
- I read the topo and editor-core rows and did not run them.

**M4. The cost claim is low.** DEMONSTRATED, sure (one timing each, on a loaded box).
- The body says a result costs "up to twice one run". One long wedge beside n short ones on one line, slab less lump, against the refused first run:

| n | first run | both runs | ratio |
|---|---|---|---|
| 5 | 34 ms | 85 ms | 2.5 |
| 20 | 203 ms | 682 ms | 3.4 |
| 40 | 0.83 s | 3.08 s | 3.7 |
| 80 | 4.5 s | 17.4 s | 3.8 |

- I did not split the parting's share from what follows it. The bodies have hundreds more cells in the second run, which is likely most of it. I did not time a refused pair of runs.

**M5. "All of the gained results pass tier 3′" is not true near the band.** DEMONSTRATED, sure.
- 18 of 1,891 gained results fail tier 3′ as *undecided* (`BoundaryCrossesItselfUndecided { PieceInBand / InBand }`, `CensusEscalated`). All are at ends I had moved by 0.3 to 100 ε.
- I looked at five such documents: in four, both operands pass tier 3′ themselves. An example is seed 108702, ends 1.49999997 and 1.500000012.
- Main leaves the same finding on operations of its own at such offsets, so it is no new class. The sentence should say what was drawn.

## NOTE

- **N1. A vertex with no corner can stay** (DEMONSTRATED, sure). Each case I traced sits where a recorded edge-edge touch ends. Main does the same with no second run (wedges [1,2] of seed 101520). It is the class of `a-cut-names-an-edge-its-tools-parts-join-in-some-orders-only`.
- **N2.** A second cut on a gained result refused in 327 cases and built in 6,667 with the right volume. Nearly all the refusals are the extra box *less* the gained union, `LineWedges`, where main also refuses the first operation.
- **N3.** `crates/topo/README.md` has nothing on an operation being done twice. The design is only in doc comments. Likely owed.

## Claims, one by one

1. **Right solid: holds.**
   - 24,000 drawn documents. Slab: plain, notched across the line, pocketed beside it, shorter than the wedges, ending at the line, creased at it, or itself the result of such a cut. Lump: 2 to 4 wedges, sometimes on two lines, the lump as target too. Three frames, one of them a random tilt.
   - 1,891 gained. No volume differed from an exact count taken from the drawing (tolerance 1e-6).
   - Round walls: five pairs that touch along a ruling, three length pairs each. All gained results are valid, and the sums of parts agree to 1e-13.
   - A target of two stacked solids refuses before the door, as main does.
2. **Nothing lost: holds.**
   - 0 lost, 0 built results changed. The other 33 changed answers are refusals that became another refusal.
   - The new order acts only where main refused (it returned `None`), so it cannot reorder anything that built. Reversing it kills `two_lines_straight_through_one_point...`. More than two on one ray still refuses. Node rings use the same function; I only read that.
3. **Good edges: holds.** No result had an edge under 12 ε and nothing was parted twice. The records hold but for M5.
4. **Riding edges: holds.** `riding_edges`, the splits and the null edges are all read after the parting, and `settle_in_face` re-reads its pieces. With riding edges not parted, two rows fail. With them recorded, one row fails.
5. **The record.** (a) Holds: `Overlap` comes from a definite climb. (b) M1, M2. (c) About 1,400 boxes, nearly all on poses that ask for a second run or the new order: 40 closed whole, 458 open on `Side` alone, 917 open. None closed with a member that said otherwise.
6. **Four runs: holds**, by reading. The second run takes the caller's operands through the closure, never a cut-in's.
7. **The refusal said: holds.** In the 11 `JoinedTouchUnsettled` I checked, the solids and faces are live in the user's operand, and the finding is that operand's own.
8. M4.
9. **Mutants.** Killed: no second run, no order, order reversed, the new vertex unrecorded, riding not parted, riding recorded. Survive: M3's two.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. **The two that matter most are S1 and S2.**

- **S1 (Q1, sure).** `part_in_face` with `parts_at` (`reduce.rs`) and `part` with `Run::stands` (`fate.rs`) are one operation written twice: "part each line edge at the ends of others that stand on it, short of its ends". They have already drifted: `fate` escalates in band and asks the line in the climb, `reduce` answers no in band and asks the line last. M1 is that drift. `slit.rs`'s `part` shares the name and does something else.
- **S2 (Q7, likely).** The operation is done whole to learn what the reduction holds already: two entries of `in_face` on one line that share no vertex. The reason given (always parting lost 144 results) is about parting always, not about asking earlier which pairs need it.
- **S3 (Q2, sure).** `boolean_door`'s doc is about as long as its body and argues the case ("most often right", "is not asked for one"). `Pass`'s doc carries the proof of "four runs, and no loop", which nothing enforces: `cuts` and `lines` are independent fields that any caller may set.
- **S4 (Q7, likely).** `rides` is a flag on a deferred entry that means "do not settle me". `in_face` now holds two populations with two readers, and every fixture has to write `rides: false`. The same shape: `Lines` goes through about ten call sites that only ever say `Whole`.
- **S5 (Q4, likely).** "First pass" in `ops.rs`, `cuts_in_result` and `interior_cuts.rs` meant the run before a cut-in. There are now two firsts, `Pass::FIRST` among them, and a cut-in's "first pass" may be the door's second run. The prose was not swept.
- **S6 (Q3, sure).** `two_ridges_on_one_line_refuse_as_they_did` cannot tell the first refusal from the second: both are `LineWedges { Overlap }`. It does not hold "the first refusal speaks".
- **S7 (Q5, likely).** `PartInFaceRead` is documented as "whether two edges run along each other", and is asked of every pair in the face.
- **S8 (Q8, unsure).** `part_in_face` rebuilds the set of pieces for every end. I did not see it in the times.

## Ran and read

- **Ran**, all at the default ε: 24,000 f64 documents with second operations; about 1,400 boxes at `Sym<Interval>` against 9 members each; round, stacked and cost poses; 20 sweep rows (the 5 new and 15 of their sibling suite) under 8 mutants; `work.py lint`, which passes.
- **Only read**: the topo unit rows and editor-core rows, the node rings' use of the order, the cut-in paths. I ran no other ε, no slow set, and no `drive` itself.
- Probes are one local commit in `/home/user/rv-11971`: `665434734c4`, `probe/rv-11971/`. `instrument.patch` has the switches and mutants; `boxes.rs` holds M1's pose. The crates are restored to the frozen head and the target directory is removed. Nothing was pushed or commented.

