# Review of PR 9980 at `ae2d3b0f44` (base `04322c2d1e`), reviewer two

## Verdict: APPROVE-WITH-FIXES

I found no unsoundness that this PR introduces, and no certified leaf that spans another body. The fixes are one claim that the PR overstates (M1), one pin that stays red (M2), and contract docs that are now false (M3).

## Findings

**MAJOR**: none.

**MINOR**

- **M1. `same_frame` still calls two different sheets one.** `crates/sweep/src/blend/reach.rs:3606`, `same_frame` / `same_sheet`. Sure of the comparator, unsure of any end-to-end consequence. DEMONSTRATED at the comparator.
  - The PR body lists this reader as unsound and repaired by "equal ends and the same number". Two independent parameters over one bracket have equal ends and equal own numbers, so it still answers true.
  - Red probe: `same_frame_rows::probe_two_axes_moving_apart_are_read_as_one_sheet`. Two axes move independently over ±0.05. `same_frame` is true and the stated lower bound is 0.010, while a member's value is −0.085.
  - The comment above it ("Unequal bits only drop a clearing term ... never what a margin encloses") and the body argue only the "not the same" direction. The wrong "same" is the unsound one.
  - End to end I could not get a wrong clearance. A washer whose two rims move independently refuses at `Sym<Interval>` (`FaceClearance`, `Invalid`) at w = 0.03 with hole 0.78 and at w = 0.055 with hole 0.70, before the bound matters. At `f64` its opposite corners do refuse (−0.0028 at 0.03). The hole-0.799 case hit my 5 GB cap.
  - It predates the PR: the base compared ends. `work/readreach/equal-wide-enclosures-*.md` files the question as "not established". The comparator half is now established.
- **M2. The pocket row stays red once PR 10148 lands.** `crates/editor-core/tests/a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip.rs:245`. Sure of the values, unsure of the cause. DEMONSTRATED.
  - With 10148's `crates/` changes (`a867b7f9ef`) over this head, the door-open half passes with 20 certified and 25 parted, as the body says. The door-shut pin then fails: (certified, parted, budget) is (18, 31, 15), pinned (18, 33, 13).
  - The body says the pocket "again reads 20 and 25" and does not say that the row is still red. With the door shut this PR's ends are off, so the shift comes from the repair or from main. 10148's head has moved since I took it.
- **M3. Public contracts are false at `Sym` now.** Sure. BY-INSPECTION.
  - `crates/geom-core/src/real.rs:1911` (`Bounds::ends`): "the inner scalar's answer at the wrappers".
  - `crates/geom-core/src/spline/locate.rs:228` and `:245` (`unasked_ends`, `structure_ends`): "the value part's at the wrappers".
  - `crates/geom-core/src/sym/read.rs:104` (`LaneBox`): "What a margin of `Sym<Self>` speaks for **at a decision**". It now governs ends, validity and boundedness as well.
  - A moving `Sym` answers the door's ends, which is the point of the PR. These are the pages that the author of a new scalar or reader opens.

**NOTE**

- **N1.** The tilted-cut and pocket rows cannot see an unsound enclosure. With every door enclosure narrowed by 10 % a side, all the tilted-cut rows and the pocket's door-open half stay green. With the per-member domain check removed, all 15 rows I ran stay green. `members_agree`'s doc says so and points to `geom-core`, whose rows do go red. DEMONSTRATED.
- **N2.** The moved-rim row (`crates/topo/tests/a_rim_moved_down_a_chain_keeps_its_arm.rs:263`) is red with the PR's ends switched off. It stays green with the ends 10 % narrower, 1 % narrower, or wider. It pins that the chord is off zero and little about the enclosure's size. DEMONSTRATED.
- **N3.** `RoundZero`'s comparison in `geom-brep`'s `props/quad/rotational` is not in the body's table of readers. It feeds an assertion only, and I read it as harmless. BY-INSPECTION, likely.
- **N4.** Brackets recorded one at a time with reads between cost about the cube of their number: 400 took 41 s, against 0.22 s recorded first (debug build). The drive binds parameters up front, so no production path does this today. DEMONSTRATED.
- **N5.** A value carried from one session into another reads the new session's bracket without the `moved` flag. The drive serves nodes only for unchanged inputs, so I found no path to it. Comparator-level probe only.

## Spec deviations

- **Reported**: the row `an-invalid-value-the-door-reads-defined-and-straddling-*` carried `design: true` and asked for designers and then Ev. The lane closed it as decided by E12's text. The body says so. Whoever merges should agree that E12 decides it.
- **Reported**: the certified leaf `[0, 0.2]` whose members hand on fewer pairs.
- **Silent**: M2's remaining red, and M1's surviving direction.

## The claims

1. **Containment: held.** 25 domain-edge expressions at 2001 members each: none outside the ends, none undefined under certified ends. I did not repeat the member check on random programs; `geom-core`'s own rows do that, and every planted fault (narrowed by 10 % and by 1 %, no `moved` check, no domain check) turned them red.
2. **Validity: held.** A census of 60,000 random programs: 4,541 were invalid at their own interval, and the door gave ends to none of those, so the census does not exercise the `Checked` path; the domain-edge probe and the existing rows do. 57 were bounded only by the door. Reverting `is_poison` or `is_bounded` to the own number turns existing rows red.
3. **Signs and ends agree: held, by inspection.** I found no reader that takes a sign from one and assumes the other. The base paired wider ends with the same door signs.
4. **Identity: fell in part.** I found no sixth reader that is unsound because of this change. One of the five repaired ones, `same_frame`, still answers "same" for two reals (M1). `same_number` compares computed numbers, so it is true for `s` and `t` over one bracket, and for `s`, `1−s` and `s²` over [0, 1]. `close_gap` and `vertex_rings` are safe under a wrong "same", because both ends then share one enclosure. "Not the same" for one real is sound at each caller I read.
5. **The cache: held.** `Session::bracket` is the only writer of `params`, and `Memo` is dropped with its session. A second parameter, or the same bracket again, is no move. A bracket recorded late falls back to the own ends.
6. **One topology per certified leaf: held on what I tried.** Seven documents (pocket below, pocket breaking through, two slots, equal brackets, a wall leaving the block, a wedge over a corner, a roof and a wall apart), 135 certified leaves, members on 5 or 5×5 points. No member has another body. Ten members, all in the pocket document, have another record: each asks fewer pair questions at the first subtract, and none is turned. `overlapping_pairs` (`topo/src/boolean/glue.rs`) drops only pairs whose padded boxes are apart, so "route, not decision" is right. A grid of members is evidence, not proof.
7. **Lifts to `Interval`: held, by inspection.** Lifting one quantity twice loses correlation only. Exact-zero reads ask for a point.
8. **Re-cut rows: held, with N1 and N2.**

   | Row | Old ends | 10 % narrow | 1 % narrow | Wider |
   |---|---|---|---|---|
   | drum's volume | red | red | red | red |
   | walk's sums | green | red | red | red |
   | boxed wall's members | green | red | green | green |
   | gather's leaf count | red | red | not run | not run |
   | pocket, door open | red | green | not run | not run |
   | moved rim | red | green | green | green |

   The old walk assertion was bit equality at `Sym`. The new containment still catches every fault I planted. The pocket's "old ends" cell is from my own copy of the document (0 leaves certify), not the row itself.
9. **The reds are the base's: held for the eight I compared.** `witness_premises_rows` (3), `sym_9_retry_interval` (2), `docm9_range` (2) and `a_gather_carries_its_finished_members` (1) print the same panic text and values on base and head. For example, `sym_9` proves 1670 theorems against a pinned 1638 on both. Base ran at opt-level 1 and head at 0.
   - Over 87 `editor-core` modules the base has 16 reds in those that finished. Head with 10148 applied has 4, all among the 16: the two `sym_9` rows, the gather's census row and the pocket (M2).
   - `sym11_exact_channel_rows`, `a_drive_serves_a_node_result_once`, `e6_split_reads_interval`, `coincidence_door` and `contradiction_corpus` hit my 200 s limit on both sides, so they are not settled.
10. **Cost: held for shapes the drive makes.** A deep shared chain is linear, about 5 times the number-only cost. On the washer's reach meter the new ends take 17.4 s and 2.6 GB, against 12.8 s and 2.1 GB with them switched off (one run each). N4 is the one bad shape.
11. **The docs: fell in part.** See M3, S2 and S4. I found no closed row that claims an enclosure for an opaque value.

## Style

Exercised: Q1 to Q8. The ones that matter most are marked **[most]**.

- **S1 [most], Q1. Four spellings of "is this the same value".** `Real::same_number` (`real.rs:650`), `same_value` (`real.rs:416`), `same_structure`, and `bit_identity::eq_bits` (`bit_identity.rs:79`). `same_number`'s doc has to spend its length separating itself from the others, and the name suggests one real, which is what it does not say. M1 is that misreading in a caller. Sure.
- **S2 [most], Q4. Prose that rests on "a wrapper answers its inner scalar's reading".** M3 lists the three I found. The class is any sentence that says "the wrappers" and was written when `Sym` and `Dual` agreed; they no longer do. I would look next at docs that say "the numeric channel" (`editor-core/src/drive.rs:43`, `:59`, `:250`). Sure of the three, unsure of the rest.
- **S3 [most], Q1. "Same number and same ends" is written out three times.** `same_frame` (`reach.rs:3606`), `close_gap` (`topo/src/spline_trim.rs:2447`) and `vertex_rings` (`topo/src/props.rs:2522`), each a little different, the last after a lift. They are one question with one hazard, and the argument for its safety is made separately, or not at all, at each. Sure.
- **S4, Q4. The closed bracket row and the PR body count differently.** `work/readreach/bracket-reads-*.md:79` says "Four readers were sound only on the value's own number" above three bullets. The body names five unsound readers, and the lists overlap only in part. A later reader cannot tell which list is the sweep's result. Sure.
- **S5, Q5. Safety comments that argue one direction.** `reach.rs:3603` says what unequal bits cost and is silent on equal bits of two reals. The same shape is likely wherever a `sole-bounds: selection` comment sits on an equality. Likely.
- **S6, Q3. The pocket row pins a floor on one side and exact counts on the other.** Door open it asserts at least 20 certified; door shut it pins every count. The precise pins are on the mode that the shipped drive does not use, and those are the ones that broke in M2. Sure.
- **S7, Q7. `door_ends().map_or_else(own, door)` is repeated through the `Sym` impls** (`sym.rs:5926`, `:5959`, `:5980`, `:5999`, with variants at `:5738`, `:5793`, `:5802`, `:5908`, `:5987`). "The door's view, else the own number" is the PR's one idea, and it has no single home. A new read has to remember it. Likely.
- **S8, Q2. Row docs carry measurement history.** The pocket row's doc walks through leaf counts, tolerances and other rows' leaves before it says what it pins. Unsure.
- **S9, Q8. Unwrapped doc lines** at `props.rs:2500` and in the pocket row's doc (line 172), and a broken wrap at `pcurve_cache.rs:5009` ("the rounds start from and the"). Sure.

**Q6**: the body discloses its deviations well, apart from the two under "Silent".

## Rubric

- **Idiom and structure: 4/5.** One door behind every bracket read, with no site edited to ask for it; S3 and S7 cost the point.
- **Test quality: 4/5.** Every fault I planted in `geom-core` was caught by an existing row; N1 and N2 are the weak ones.
- **Doc and comment honesty: 3/5.** The body states limits and unrun suites plainly, but M1's table entry and M3's contracts say more than holds.

## What I ran, and where

- **Heads**: `ae2d3b0f44` with my probes and fault switches; the same with PR 10148's `crates/` changes, with one conflict in `curve_face/stretch.rs` taken from 10148; and the base `04322c2d1e`. The `sweep` and `topo` fault runs used the tree with 10148 applied.
- **One discarded build**: my build of the clean head reused the base's compiled libraries, so I threw away everything it printed. No result above rests on it.
- **Glimpsed**: my session's branch started at `d967795981`, a later commit of the PR's branch. I saw its title only, did not read its diff, and reset to the frozen head. I saw no other review branch, analysis branch, session or comment.
- **Not checked**: the suites the body lists, any suite at another ε, the rows the body calls too large to run, `mesh` and `step-export`, the five timed-out modules, and the tour's verdicts.
- **Probes**, on `readreach/review-9980-two`:
  - `crates/geom-core/src/sym/read_ends_probe_two_rows.rs`
  - fault switches behind the variable `R2_MUT` in `sym.rs` and `sym/read.rs`
  - `reach.rs`, `mod same_frame_rows` (red on purpose)
  - `crates/sweep/tests/review_two_frames_probe.rs`
  - `crates/editor-core/tests/review_two_leaves_probe.rs`
