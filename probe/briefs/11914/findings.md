# Review of PR 11914 at 238aecedfac

**Verdict: APPROVE-WITH-FIXES.** The rule is right, and it held everywhere outside the band. What must change before the merge is what the PR says of the band, and a row that pins it (MAJOR 1). The rest are MINOR.

Probes, outputs and mutants: branch `review/what-a-cuts-region-holds`, `probe/review-11914/` (README there). "Main" below is the merge base 7a76107a508.

## MAJOR

**1. Documents that main builds now refuse where the tool's seat is within the band of a wall of the part. DEMONSTRATED, sure.** (Sent early; now complete.)
- The PR's own towers document, seat at 2.0 + d. For d = ±1.5, ±3, ±9 eps, in both orders of the boxes, main builds and names all 12. The head refuses all 12, `HoldingsUnread { Overlap .. in band }`. With three boxes, 2 of 2 are lost. At d = 0, ±0.5, ±11, ±100 eps both sides build, and the head's names are right.
- It refuses also where the seat is CLEAR of the tower by 1.5 to 9 eps, where the next box shares no area with it.
- **Over a box**, seat 2.0 ± 1e-6 (the range crosses the wall): main certifies whole in 1 leaf. The head certifies 0 of 4 leaves at a budget of 4, stopped `Undecided`. I did not run a larger budget to its end. Seat 2.0 ± 5e-10 certifies in one leaf on the head.
- **Seats that stay clear of the walls certify in one leaf on both sides**: 2.5 ± 1e-9, 1e-7, 1e-6, 1e-5, 1e-3 and 1.0 ± 1e-3.
- By a LIST the same poses refuse on both sides: 12 of 12 at f64, and 0 of 6 leaves over the box. So the head agrees with the list, and [verdicts] asks for an in-band refusal. I think the behaviour can stand. "3 gained, 0 lost" cannot stand unqualified, since the draws have round numbers.
- Fix: state the cost in the body, and pin the refusal with a row.

## MINOR

**2. That refusal contradicts itself. DEMONSTRATED, sure.** It opens "no naming rule covers this construction", gives a recourse in the middle ("move the geometry, or ... tighten the tolerance below 7e-10 m"), and ends "There is no way through yet". `HoldingsUnread` is `Category::Unruled` whatever it carries (`names/emit.rs`, `category`). The class is older than the PR, but the PR makes it reachable from a plain cut.

**3. `UncutRemainder` does come up. DEMONSTRATED, sure (claim 5).** An annular-sector saddle resting on the round wall of two overlapping round solids: the merged wall is dropped, "a fate cut closes a ring on a curved face". 47 of 50 drawn cuts have the row. In the 11 that I compared side by side, main answers both faces and the head refuses. I found no reader of `uncut_rows` in editor-core, so I know of no document that it costs. The body's "I have not seen it happen" should give the witness (`hunt.rs`, family `saddle`).

**4. No row covers a lost region's holdings, its parts, or the uncut refusal. DEMONSTRATED, sure (claim 8).** I ran the PR's six rows, ported to a crate of mine, on ten mutants. Three survive all six:
- a lost FACE region holds every candidate;
- `read_parts` is not called after `restate`;
- `UncutRemainder` answers all instead.

Seven are killed: every candidate met, the first alone, the last alone, the turned sense dropped, `Area` for a line, the descent fed all the candidates (your "two calls fed different candidates"). I did not run the mutants against the full suites. (That list is six; the seventh "mutant" was the unmutated control, which passes. So: nine mutants, six killed, three alive.)

**5. The price is well above the body's figure, and grows with the tool. DEMONSTRATED, likely.** CPU of one cut, opt 0, least of 5 (of 2 at 30 boxes), on a box shared with other work:

| Boxes | Posts, one under each: main | head | One bar under all: main | head |
|---|---|---|---|---|
| 2 | 170 ms | 231 ms (+36%) | 145 | 186 (+29%) |
| 8 | 1,139 ms | 1,725 ms (+51%) | 933 | 1,098 (+18%) |
| 30 | 7.9 s | 15.3 s (+94%) | 5.3 s | 6.1 s (+16%) |

Every region is asked against every face of its merge, so posts times boxes. Of the 7.4 s added at 30 posts, dropping the second read of each finished face saves about 2.3 s, and not reading the parts again about 2.2 s. The cut has already read the parts against the material, and `restate` throws that away. No box test comes before `region_meeting`.

## NOTE

**6. A gain that the body leaves out. DEMONSTRATED, sure (claim 7).** The regions that the tool's own union lost, where several faces hold one, had no parts on main and have them now. In my draws main has rows whose parts do not match what is held (17 in 15 `laps` cuts, 38 in 10 `step` cuts); the head has none. The reader is `obstacles.record` in `emit_topo.rs`, which takes "no parts" for "one holds it whole". Near the band the parts refuse with their region.

## The claims

1. **Holds.** Head: 147 fused cuts in the final runs, 7,944 faces. 0 hold a face that they do not meet, 0 leave one out, 0 unread. Families: chains of 2 to 5 boxes, four boxes round a hole, overlapping boxes, cylinder, cone and ball sectors that overlap (2 or 3), saddles, undersides a fraction of eps apart. The same oracle on main finds 72 of 1,221 faces wrong (`laps`), 18 of 307 (`lapround`), 110 of 807 (`step`). **Correction to the brief**: two half cylinders or two coaxial discs flush on a wall never reach this code. Every one that I drew refuses, on the head, in the tool's union or the cut. Round walls merge only where the solids overlap.
2. **Holds.** Undersides up to 0.97 eps apart: 18 cuts, nothing unread. Three or more that climb refuse in the union, on both sides. The turned sense: dropping it turns 5 of 6 rows red. That no operation moves a region between the cut and the reading I only read.
3. **No counterexample.** 0 left out above. By reading: `held` comes from the union's own holdings, which are read by area.
4. MAJOR 1. 5. MINOR 3.
6. **Holds.** The arm takes over only `NoRim` and `Several` with the gaps untold and no shared face. Both were `Err(SharedRim)`, so nothing that was named is lost, and the new word is the better one. `Off` in that case already refused so. The `unreachable!` was never reached with `Untold`, so nothing is hidden from it. In about 250 orders of L-and-bar assemblies, outcome and number of names are the same on both sides, with no panic. Those did not compare the names' text.
7. NOTE 6. 8. MINOR 4.
9. **Holds.** Merged with origin/main (35187d5fff) without conflict. The fast sets of topo and editor-core: 11,149 of 11,149. The PR's six rows and `an_edge_the_fusing_joined_...` pass at 1e-9, 1e-6 and 1.37e-12.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. The two that matter most come first.

- **Q1, sure. One answer is read twice and kept twice.** `Through::read_regions` (`material.rs`) reads each region for `Holdings` and again for `PartedRegions`, in two loops that each do both. Where no substituted face is added the two answers are one, and only the row's `assert_eq!` ties them. The local `let read = |held| read(..)` shadows the outer `read` in both loops, which hides that it is called twice.
- **Q4 and Q5, sure. `PartedRegions` no longer holds what it says.** It now holds regions of faces that nothing parted. Still stale: `descent.rs`'s module docs, the type's own doc ("What the pieces of each merged face that was parted hold"), `FaceDescent::held`'s Errors, `FaceDescent::among`'s doc, and `BooleanNaming::parted` (`ops.rs`).
- **Q4, likely.** `holdings.rs`'s module docs list the pair door and the n-ary door. A cut by a fused tool is a third way that holdings are stated, and is not there. `[topo.cut-material]` in `crates/topo/README.md` does not say it either.
- **Q4, likely. A sibling is left.** `restate` still names a merged face by one tool face in `substituted`, `uncut`, `discards` and `verdicts` (`self.face(..)`). `work/seal/a-row-on-a-merged-face-of-a-cuts-material-names-one-tool-face.md` has part of it, and says that the holdings "state it whole", which is no longer so.
- **Q1, sure.** `UncutRemainder` is decided in `lift` (`maybe.is_empty()`) and here (`of.len() > held.len()`), two spellings of one rule. One variant's key is now in the accumulation's space or the tool's, and only its doc says which.
- **Q2, likely.** `met_by`'s "nothing between the two may move the region" is a premise that each of three callers must keep, and nothing checks it.
- **Q7, unsure.** `read_regions` is about 110 lines with nine closures. A type for a region with its candidates would let both stores come from one pass.
- **Q3, sure.** `made_by_the_tool` asserts that the descent equals the holdings. That holds only for parts with no substituted face, and the helper does not say so.

## Ran and read

- **Ran**: all of the above at f64; the boxed documents through `drive`; `docs-*` and `hunt-*` at opt 0 on both sides.
- **Not run**: the slow set on the merged tree, `sweep`'s suite, clippy and the gates. The holdings oracle at `Interval`.
- **Only read**: `one_operand_chord`'s callers, the readers of parts and of uncut rows, `tool_material`.
- **Oracle's limits**: a grid. Its few "wrongs" outside the band were slivers, and went away when I sampled finer. Three of `nearbox` are strips just past the band, which I did not resample.

## The reviewer's second message

PR 11914, on your question. It needed no new run: `probe/review-11914/out/docs-near.base` has main's names, and the rest is the document's coordinates.

**No. At d = +1.5 to +9 eps main's name is wrong by the exact geometry.** The left box covers y -1 to 2+d and the right one 2+d to 6. The left tower's top is y 0 to 2, so it lies under the left box alone and stands d clear of the right one. Main cites both.

Pose by pose, main against the exact answer:

| Seat | Left tower's top (0..2) | Right tower's top (3..5) |
|---|---|---|
| d > 0 | exact: left box alone. Main cites both: wrong | exact: right box alone. Main cites both: wrong |
| d < 0 | exact: both, the right one over a strip \|d\| wide. Main cites both: right | exact: right box alone. Main cites both: wrong |

So each of the 12 near-band documents that main builds has at least one wrong name. Main cites both boxes on both tops at every d that I ran, so its one right name is no reading of the pose.

What that does to MAJOR 1: the loss is of a document that builds, and never of a set of names that was right. That supports letting the refusal stand. It does not change the finding, since the body still says "0 lost", and a user's document still goes from building to refusing.

For d > 0 the head refuses a question whose exact answer is "not met", because the clearance is in band. At d = +11 eps and above it answers, and gives the left box alone.

# Decisions of the orchestrator (2026-12-27T17:30Z)

**Mergeable once these are in. The orchestrator reads the delta; no second review.**

- **MAJOR 1: TAKEN, as decided at 16:43Z.** The refusal stays. The body states the cost (the poses, the strip's width, the list refuses in the same poses), and takes over the reviewer's table: in every pose that is lost, main has at least one name that is wrong by the exact geometry. A row holds the refusal at ±3 ε, for the union and for the list, and the right names at 0 and ±11 ε. The body says that no drawn set could have posed it.
- **2: TAKEN.** What a refusal says follows from what it carries: with a reading in the band it is an undecided pose and not a construction without a rule, so `category` looks at the reason. If that takes more than about 20 lines, or moves the words of refusals that this PR does not touch, a P2 row with the text quoted.
- **3: TAKEN**, the witness (the saddle on the merged round wall) in the body, and in the P3 row on `uncut_rows`.
- **4: TAKEN**, a row for each of the three mutants that survive: a lost region that holds every candidate, the parts not read again after `restate`, `UncutRemainder` answered with all.
- **5 with style 1 (one answer read twice): TAKEN together.** One pass reads a region with its candidates, and both stores are made from it; the shadowed `read` goes with it. Then the table again at 8 and 30 posts, main against head, in the body. A box test ahead of `region_meeting`, and the parts that the cut has read already: only if either is at most 10 lines and moves no record; otherwise one P2 row with the reviewer's table and the shares.
- **6: TAKEN**, one sentence in the body.
- **Style Q4, Q5** (`PartedRegions`' docs, `descent.rs`' module docs, `FaceDescent::held`, `among`, `BooleanNaming::parted`, `holdings.rs`' third way, `[topo.cut-material]`'s description): TAKEN. The page's sentence describes what this change moved, so it lands here.
- **`restate`'s other four**: evidence for SEAL's row `a-row-on-a-merged-face-of-a-cuts-material-names-one-tool-face`: its sentence that the holdings "state it whole" is corrected in this PR, and the four fields are named there.
- **`UncutRemainder`'s two spellings**: into the P3 row.
- **`met_by`'s premise**: each caller says at its call why nothing moved the region. No check.
- **Q3**: the helper says for which parts it holds. **Q7**: as far as the one pass brings it, no further.
