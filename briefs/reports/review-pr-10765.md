# Review of PR 10765, frozen head 14e43420c9f

**Verdict: APPROVE-WITH-FIXES.** 2 MAJOR, 3 MINOR, 4 NOTE. No behaviour moved that I found. But two bounds that the PR calls caps pick which answer comes out, and the P2 reason on the check-4 row is false. All three were shown by running.

The probes are on `scalar/review-a-spent-bound-picks-nothing-r` at 39c0fb42538 (one scratch commit on the frozen head, not for merging). Nothing is posted on GitHub.

## Findings

**1. MAJOR, DEMONSTRATED, sure. `SSI_MAX_STEPS` is no cap: it picks which carrier is stored** (`crates/geom-brep/src/ssi.rs:187-195`; the row's "`SSI_MAX_STEPS` stays a cap").
- Mechanism, `ssi/handle.rs` `Banked::closed_loops`: a seed whose march is refused, `StepBudget` included, is pushed to `refused` (:360) and later seeds are tried. At the end (:408) a refusal is returned only if no tube holds its state. So a seed that spends the budget gives way to another seed on the same loop, and that seed's carrier is banked.
- Run: a biquadratic dome (centre control 1, two side controls -0.05) cut by a horizontal plane at 0.3 of its top, eps 1e-3. Budgets up to 36 refuse. From 37, 38, 39, 40, 41 and 46 the answer is one branch each time, with six different knot vectors. The one at 46 is the one at 20 000.
- Of 72 such shapes, 29 gave more than one carrier as the budget grew.
- The scaled runs could not see this: these loops take tens of steps, against 20 000. I know of no input that spends 20 000.
- By inspection only: the node-arc path (:395, :398, :402) has the same shape. A larger budget could also turn an answer into a refusal, since a march that now closes goes to `ends.finish(..)?`, which aborts.
- Reproduce: `PK=1 SK=0.05 EPS=1e-3 SH=0.3 cargo test -p geom-brep --lib probe_the_step_budget -- --nocapture`.

**2. MAJOR, DEMONSTRATED, sure of the effect. `RIM` is no cap: a larger one turns an answer into a refusal** (`crates/topo/src/lean.rs:60-63`; the row, "Caps ... `lean.rs` `RIM` and `BALLS` (its bound from below)").
- The stations at one count are not among those at another (`T::station(t0, t1, 2i+1, 2*each)`), so more of them can lower the bound from below. The doc's "More of them only bring the bound from below nearer the run" is untrue.
- Run: random prisms and revolved sectors with a band of the face's own size. I called it a flip where `below` cleared the band's escalation at 16, and at a larger `RIM` the bounds straddled the band. `leans_as` (`editor-core/src/names/geompred.rs:718`) refuses such a straddle as `InBand`.
- 43 of about 950 cases flipped at some `RIM` from 17 to 128, 27 of them at 32. Example: a plane face, band 0.4305, `below` 2.239 at 16 and 0 at 32, `above` 2.564 at both.
- Limits: I read the bounds from `face_lean` and compared them with the band myself; I did not run the selection door. A face has to be only a few band widths across. The run hit its time limit before its 1200 cases.
- `BALLS` holds: it keeps a running maximum.

**3. MINOR, DEMONSTRATED, sure. "No input is known that parts so past `DEPTH` 10" is false** (`work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md`, "Why P2").
- The row's own loft family (the tilted D, arc side down, offset 1.2) at angle 0.7 and height 0.64421715 lies between the two edges I found: it builds at `DEPTH` 10 and refuses `MixedDihedral` at 11, with `READS` at 512.
- The height where it starts to build, by bisection:

| Angle | `DEPTH` 10 | `DEPTH` 11 | `DEPTH` 20, `READS` 200000 | sin(angle) |
|---|---|---|---|---|
| 0.3 | 0.2955195338 | 0.2955197458 | 0.2955202060 | 0.2955202067 |
| 0.5 | 0.4794249256 | 0.4794252689 | 0.4794255380 | 0.4794255386 |
| 0.7 | 0.6442169823 | 0.6442174435 | 0.6442176867 | 0.6442176872 |
| 0.9 | 0.7833261028 | 0.7833266635 | 0.7833269092 | 0.7833269096 |

- The rulings at the arc's crown turn down below sin(angle), and the deeper readings close on that value. So the shipped depth passes truly mixed bodies in a window about 7e-7 m high, some 700 eps at eps 1e-9.
- The window is narrow, so P2 may still be right. Its stated reason is not.
- Reproduce: `DEPTH_PROBE=11 cargo test -p sweep --test all probe_depth -- --nocapture`.

**4. MINOR, BY-INSPECTION, likely. DESIGN's *Not yet* reads as a full list and is not** (`docs/DESIGN.md:2173-2180`). "A few can still move an answer once spent:" is followed by five. Findings 1 and 2 are two more. The old text ("some bounds whose docs do not say so can still pick") was true of them. "Each with a refusal of its own" is also not so of `RUN_BUDGET`, `BALL_VISITS` or `STRETCHES`, which leave a question undecided.

**5. MINOR, BY-INSPECTION, likely. Bounds that the scratch list marks as picking a stored or built value are on neither side of the row.**
- `CLOSE_DEPTH` (`curve_face/line_patch.rs:177`, read at :906): spent, the region stands as it is, and the list says the crossing's stored parameter comes from it. The row itself measures 116 of 128 spent. Its doc says that the scalar's resolution stops it first; the list has "a depth stop is recorded as `Closing::Depth`".
- `NODE_SETTLES` (`ssi/ends.rs:70`; also `ssi/march.rs:1354`): spent, fewer samples are fitted. The list says "a value used to BUILD", and practically unspendable.
- The row says that each bound that could move what is built "was then followed to the caller that decides", so a reader takes these as settled.

**6. NOTE, BY-INSPECTION, unsure. The clearance walk's depth.** The row files it under caps that "refuse". The code's own comment (`topo/src/clearance.rs`, "The exhibit arm") says that a probe place "can end an upper bound's walk that would have split on", and `max_cell_depth` sets those places. It may also choose which witness is reported. One fixture (two hexagon walls, depths 0 to 13, four bounds) showed no movement, because its root probe already finds the closest pair.

**7. NOTE, BY-INSPECTION, unsure. `BALL_VISITS`.** Spent, it keeps ray windows that would have been dropped. Dropped, `spline_crossings` can go on to an odd meeting, which is `Fatal` and ends the query, where a graze takes another ray. I have no input.

**8. NOTE, BY-INSPECTION, sure. The sweep of added bounds misses at least `RAY_STEPS`** (`topo/src/clearance/part_distance.rs:2819`, 12). It returns the place that it reached, the same shape as `NEAREST_STEPS`, which is marked. `MOST_CUTS` (`cover/stretches.rs:402`) and `text-outlines/src/run.rs`'s caps are unnamed too; the first says that it is a cost and the second refuse.

**9. NOTE, BY-INSPECTION, sure.** The row says of `ROOT_HALVINGS` "all run, and the last is built". The loop breaks at adjacent floats, as the constant's own doc says.

## Claims

1. **Each cap is a cap: FALSIFIED** for `SSI_MAX_STEPS` (demonstrated), and for `RIM` (demonstrated).
   - Held by reading: `ACCOUNT_CUTS`, `ROW_DEPTH`, `PAIR_BOUNDARY_DEPTH`, `RUN_BUDGET`, `SPREAD_HALVINGS`, `CELLS`, `END_READINGS`, `BALLS`, `PAIR_VISITS`, `CONTACT_PIECES`, and `one_net.rs` `HALVINGS` (it keeps the parent's bound) and `TURNS`.
   - Held as far as I read: `WITNESS_HALVINGS` (not every reader of `section_cert`), `FEET_BUDGET`, `PIECE_BUDGET`. For the last, the list's open lead `curve_pair/span.rs` `pieces_near` answers with the whole span, a wider window. I did not follow its reader at `curve_face.rs:629`.
   - Not settled: the clearance walk's two (6), `BALL_VISITS` (7).
2. **Each split serves both sides: held by reading** for the seven. No reader has the wrong half. The halves are equal today, so no test can tell; see Style.
3. **Behaviour did not move: held by reading.** Every value is the same. `covered(Box4::at(at), &covers, 0)` is right: the budget is then one read, and a point has no side to cut. I ran no before-and-after comparison.
4. **What the docs say spending picks: held** for those I read against the code: `NODE_GRADES`, `TAKEN_HALVINGS`, `MOST_PARTS`, blend `HALVINGS`, `INVERT_DEPTH`, `INVERT_FLOOR`, `NEWTON_STEPS`, `ROOT_HALVINGS`, `COINCIDENCE_STEPS`, `NEAREST_STEPS`, `MAX_TURNS`, `WINDOW_PIECES`, `WINDING_CELLS`. `SWEPT_DEPTH`'s doc leaves out that an unbounded piece at that depth answers `None`. I chose these; they were not drawn at random.
5. **What stays open: the reasons held** for `contact.rs`'s two, `spline_floor` and `worst_case`. I did not check `spline_trim`'s four or the symbolic tier's. The *Not yet* is incomplete (4).
6. **The check-4 row: partly falsified** (3). I confirmed in the code that `wedge_reading` passes a `Span` escalation unmarked with no finding. I did not recount the 40 edges or run its two loft examples.
7. **The sweep: not complete** (8).

## Style

Exercised: Q1 to Q8, by reading the diff. All by inspection. S1 and S2 matter most.

- **S1. Two halves with one literal, and nothing that tells them apart** (likely). A class: `ssi/four.rs` `SKIP_CUTS`/`ACCOUNT_CUTS` and `COVER_ROW_DEPTH`/`ROW_DEPTH`, `EXIT_DEPTH`/`PAIR_BOUNDARY_DEPTH`, `carrier_distance.rs` `RUN_BUDGET`/`JOIN_BUDGET`, `end_root.rs` `HALVINGS`/`SPREAD_HALVINGS`. A reader handed the wrong half gives the same bits today. The mistake would show only once a work factor scales the caps, which is the case that the split is for.
- **S2. The phrase is prose, and nothing checks it** (sure). Some thirty docs carry one sentence for a later gate to find. A bound that carries neither the phrase nor "A cap" (`CLOSE_DEPTH`, `RAY_STEPS`, `RIM`) looks like one that nobody has read. `ruling.rs` breaks the phrase's line inside the DESIGN reference, so a search for the whole line misses it.
- **S3. Pairs in one parameter to hold the argument count** (likely). A class: `(root, most)`, `(run, most)`, `(pieces, deepest)`, `(budget, deepest)`, `(deepest, give_up)`. The pairs name no thing. `(ROW_DEPTH, false)` at `row_crossing`'s call reads as nothing without the callee.
- **S4. Public functions with no caller left outside tests** (likely). `run_on` and `run_on_plane` in `carrier_distance.rs` lost their production caller, `run_on_curve`, in this PR. My search finds only `_rows.rs` files and one test in the same file. `run_within` had none before.
- **S5. A doc that names what is not called** (sure). `run_on_curve`'s doc says that each distance is certified by [`run_within`]. The body calls `run_on_plane_within` and `reading`. It was so before this PR, which edits that body.

## What I executed

- `geom-brep` lib: the step-budget probe, 3 shapes and then a sweep of 72, with budgets bisected to the first answer and then 25 above it.
- `sweep`: the loft probe at `DEPTH` 10, 11, 12 and 20 with `READS` 512, and at 20 with 200000. Four angles each.
- `editor-core`: the `RIM` probe. Two earlier runs of it were void (the band was so wide that every bound from below read 0) and are not counted. The clearance depth probe, one fixture.
- `scripts/work.py lint`: ok.
- Builds were at opt-level 1 without debug info, after an ordinary build of the four crates ran out of memory. For speed, two aggregate test roots were cut down to the suites that I needed; that is not in the pushed commit.

**Not executed:** the PR's suites, clippy, the gates, any mutant, the slow tests, the scaled runs again. The implementer's comment gives 16911 fast tests and 82 slow ones green, and the doc gate red on three links in files that this PR does not touch. I checked none of that.

## Deviations

- Disclosed: `SSI_NEWTON_ITERS` and `SECTION_SETTLE_ITERS` not split. Sound: the settle keeps its best state at any count.
- Disclosed: no token added. Sound for this PR.
- Disclosed: `editor-core`'s fast set not run. It matters little here, since no value moved.
- Silent: none found.
