# Review of PR 10940 at `4fd74e3c7a6` (against `4ea3e538200`)

**Verdict: APPROVE-WITH-FIXES.** Finding 1 has to be fixed before the merge. Finding 2 is the doc and finding 3 is the PR body.

The `f64` and `Dual<f64>` results hold everywhere I looked, bit for bit. What fails is `Dual<Interval>` on a plateau, one sentence of the doc, and three statements in the body.

Line numbers are the frozen head's `crates/topo/src/link.rs` unless another file is named. "The dump" is my probe: 102 cones × 20 segments = 2040 segments, read on both trees at `f64`, at `Interval` and `Dual<Interval>` (no width, and ±1e-3), and at `Dual<f64>`. It compares values, tangents and decision logs by bits.

## Findings

**1. MAJOR, DEMONSTRATED, sure. At `Dual<Interval>` a plateau's tangent no longer encloses both its sides.** (4639–4650)
- DESIGN `[scalars]` says: "At an `Interval` the tangent encloses the subdifferential."
- On the base, a least at one nearest piece handed out `least` itself. Its `T::min` over tied candidates had already hulled their tangents. The head re-forms the tangent from `kept` alone, the first tied candidate, so the hull is lost.
- In the dump, 10 of 2040 zero-width readings moved, all by narrowing. Example, `block1e0~`, a segment in a face: base `[-0.4438, 0.8103]`, head `[0.8103, 0.8103]`.
- Closed form: a block's corner, a segment level with its top face, one end rising as the other falls. The subdifferential is `[-1, 1]`. The head reads `[1, 1]`, or `[-1, -1]` with the motions swapped, at heights 0, 0.25 and −0.125.
- The body says "`Dual<f64>` and `Dual<Interval>`: every value and tangent the same". For `Dual<Interval>` that is false.
- Ties between pieces still hull correctly, through `pick_admissible`'s `T::max`: an end on a tie, and a segment in a bisector plane, both read `[-1, 1]`. Only ties between candidates regressed.
- Reach: the stackup differentiates at `Dual64`, so no user sees this today. In `editor-core` I found `Dual<Interval>` evaluated only in tests.
- Row: `at_an_enclosure_a_plateau_holds_both_its_ends_motions`, on the review branch.

**2. MINOR, DEMONSTRATED, sure. "A root's own tangent never reaches the least" is false at `Dual<Interval>`.** (4225–4227; the arm is 4653–4663)
- Where a root is no point, the last arm hands out `c.v`, which carries the root's own tangent. This is the usual path there: 3553 of 4080 `Dual<Interval>` readings took it, at least 1513 of them with inputs of no width.
- Example: a tie on a block's corner. The least's tangent is `0.27832`, the faces' own are `0.336` and `0.185`. The mix arrives through the root's tangent.
- The doc's own reason ("which has no bound at a double root") applies too. Over a box of ±1e-2 a segment outside the corner reads value `[0.29, 0.31]` with an unbounded tangent.
- The base does the same, bit for bit, but its doc opened with "At a point scalar". The tangent is a valid one, so the doc should change and not the code.

**3. MINOR, DEMONSTRATED, sure. The body's "What moved" is wrong for `Sym` over a box, and a drive changed.**
- The body says no value and no sign moved at `Sym` over a box, and that every new log is the old one cut short. On 100 segments (5 cones) at `Sym<Interval>` ±1e-3:
- 32 logs differ, and 30 of those are not a prefix either way;
- two segments that the base refused `Undecided` now read;
- one enclosure got tighter, and one refusal carries another margin.
- What moved looks like an improvement. A likely cause is that the ends `t = 0, 1` were opaque unknowns and are now literals.
- It reaches a certificate. A drive over the crossing-ridges gap (touching, ridge outer, ±1e-9, 3 leaves) certifies 1 leaf (mass 0.25), where the base certified 0. The other 35 drives I ran are identical. I did not trace which decision flipped it.
- No row pins either effect.

**4. MINOR, DEMONSTRATED, sure. The least's three guards are unpinned.** Each of these mutants leaves all 28 `oracle_rows` and `cone_oracle` rows green:
- `kept`'s filter removed (4642);
- a refused candidate re-read so that it falls to `c.d` (4629);
- the last arm's `fixed` replaced by `c.v` (4653–4663).

The filter mutant and the last-arm mutant also change no value or tangent in the dump. No `link` row reads at `Dual<Interval>`, so finding 1 had nothing to catch it.

**5. MINOR, DEMONSTRATED (never reached) and BY-INSPECTION (what it would do), sure. `d.unwrap_or(c.d)` would silently hand out what the doc says cannot happen.** (4629)
- `c.d` carries the root's own tangent. The second reading repeats the first on the same values, so it cannot refuse.
- With a panic in its place, all 28 rows and the whole dump pass. `.unwrap_or(least)` (4663) is the same shape.
- In a fail-loud kernel, an unreachable arm that breaks the stated guarantee should not read as a fallback.

**6. NOTE, DEMONSTRATED, sure. One `found` says what three say.**
- I replaced the tail with a single call that takes the least and the root together, and dropped `fixed`'s own `found`. Values and logs are bit-identical across the dump, and the rows are green.
- The outer call's step ignores its argument. `fixed` then re-holds a `t` that is already held.

**7. NOTE, DEMONSTRATED, sure. The decision counts in the body are low.**

| | Body | Dump |
|---|---|---|
| `f64`, fewer | 6 to 26 | up to 56 |
| `Dual<f64>`, more | up to 23 | up to 46 |
| `Dual<Interval>`, more | not given | up to 388 |

- Plain `Interval` at no width also asks fewer (36 of 2040 logs), and the body does not list it.
- "6 to 26 a call" is also written into the row file.

**8. NOTE, off-target, DEMONSTRATED, sure. At contact, a sensitivity can have the wrong sign, on both trees.**
- A block and a prism ridge lying in its face, both turned by 1/9: the gap's differences are +1 both ways and `sensitivities` reports −1. Ten other turns read +1.
- At the link, 48 of 400 turned corners read −1 for a segment moved off its face at +1.
- The cause is `|n·q|` differentiated at a rounding residue of about 1e-17.
- `work/atrest/an-f64-dual-tangent-carries-left-and-right-slopes.md` names the sites, but as a kink to come and not as a wrong sign today.

## Claims

1. **"Never reaches": falsified for one of the three places.**
 - Fallback to `c.d`: never reached (finding 5).
 - `c.v` in the last arm: reached at `Dual<Interval>`, never seen at `Dual<f64>` (finding 2).
 - Refused candidate: not settled. No least was a refused candidate in the dump, or in the 200 other `link::` rows. None of 10,772 points placed on a face plane's extension, equally far from two others, refused. By inspection it would carry `distance`'s tangent at the held root: one wedge's side, not `λ`, as on the base. The doc does not say so.
2. **Value and refusals: held** at `f64`, `Interval`, `Dual<f64>` and `Dual<Interval>`, all 2040 segments by bits, zeros' signs included. Held at `Sym<f64>` and `Sym<Interval>` of no width (100 segments). **Falsified at `Sym<Interval>` over a box**, for the better as far as I saw (finding 3). Each box reading that read holds the `f64` centre value; I did not sample across the box.
3. **Decisions only picked a tangent: held.** Every one of the 2040 `f64` logs is the base's log or a prefix of it, and no value or refusal moved.
 - Who reads the list: the drive's certificate compares whole vectors (`crates/editor-core/src/drive.rs:591`), and one drive changed.
 - The K samples of `link_offset_tie` lose these readings. An earlier such change got a dated note in `docs/K-REPORT.md` (~3577); this one has none.
4. **The envelope: held at `Dual<f64>`.**
 - The tangent is bit-identical to the base's on the dump, and on 19,008 readings against an independent convex signed-distance oracle (one-sided quotients at 1e-4 and 1e-5).
 - The oracle disagrees on 387, all of a segment in a face, all equal on both trees (finding 8).
 - `λ` is the exact tie's tangent, taken at the handed-out root. For planes the runs are constant, so the difference is of order (offset gap ÷ run).
 - At `Dual<Interval>` it falls to finding 1.
5. **Nesting: one call says it** (finding 6). At `f64`, `Interval`, `Sym` and `Probe` the step never runs. Head only, a call costs:

 | Cone | `f64` | `Dual<f64>` | `Dual<Interval>` |
 |---|---|---|---|
 | block corner | 0.8 ms | 1.3 ms | 12 ms |
 | six-ray star | 5.9 ms | 9.9 ms | 114 ms |

6. **Rows: the PR's two mutants held, my two are not caught.**
 - Root's own tangent: `a_least_at_an_end_moves_as_the_end_does` red.
 - Share's own tangent: `a_ties_share_is_held_as_its_root_is` red.
 - Root moving in a tie: the bisector row red. Opaque root at `Sym`: the new `Sym` row red. `λ` swapped: 6 rows red.
 - The fallback mutant and the filter mutant stay green (finding 4).
7. **Gap measure: held.** Six crossing-ridge placements in both seats, plus eleven turned contacts: values, differences and sensitivities are identical on both trees. Sensitivities match the differences except at the 1/9 contact (finding 8). With the ridges touching, the differences part (1 and 0.287) and the sensitivity reads 0.287, one side, as documented.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. The first three matter most.

- **S1 (Q5, Q8), 4222–4249, sure. A stranger cannot tell what tangent they get.** The doc states one rule, then a false absolute, then the exceptions in the order they were found. "The tangent is the envelope's" is followed by "One piece nearest … give the envelope's", as if other cases did not. What an enclosure gets, and what a refused candidate gets, is only in a body comment. "A value between the sides in a fourth (below)" points past two other sentences.
- **S2 (Q1, Q7), 4621 and 4646, sure.** `fixed` and `tied` are the same call twice: hold `(c.v, c.t)`, move to the point, read, give `c.t` back. The last arm repeats `least`'s own reduction over the same list. The least is now computed by three folds that must agree, and finding 1 is what happened where they did not.
- **S3 (Q3), `crates/topo/src/link/oracle_rows.rs:571` and 604, sure.** The row's title says "and its tangent its own", but it asserts only `is_finite()`. The row it replaces asserted the tangent. The value half now holds by the door's construction: a mutant that hands the step's value along stays green. I would look for the same in other rows re-pointed at `found`.
- **S4 (Q2), 4226 and 4554, sure.** "Share" means the root's parameter in the first place ("it is the share's along the segment") and `λ` in the second. The doc sentence does not parse without the code.
- **S5 (Q4), `crates/geom/src/curves/one_foot.rs` (`found`'s doc), likely.** The door says a function of a root owes "that number read at the root's own tangent". This caller holds the root fixed instead. The two agree by the envelope theorem, but neither doc says so, so the caller reads as breaking the contract that it links.
- **S6 (Q3), `crates/topo/src/link/cone_oracle.rs:1777–1792`, likely.** The row's `want` is the first-listed pair, `x` and `z`, though the exact tie is `x` and `y`. It pins a pick by order as though it were the answer. The doc admits it, but a correct two-sided tangent would turn it red.
- **S7 (Q4), `work/boxfinish/the-nominals-tail-of-small-escalations-and-standing-differences-where-f64-decides.md:24` and `ordinary-documents-fail-a-node-at-a-box-a-millionth-wide-that-builds-at-no-width.md:70`, unsure.** Both list `link_offset_tie` escalations of a `gap` measure. If those were the tangent's questions, this PR removes them. I did not re-run those documents.
- **S8 (Q7), 4501–4660, sure.** `read` names three things: the candidates, a piece's readings, and the admissible list inside the step. The inner one shadows the outer.
- **S9 (Q7), 4793, likely.** `Candidate` stores `x` and `v`, which follow from `t`, `d` and `held`. The value and the sign it was made with can part.

## What I executed

- Gates on the head: `from-computed-sites.sh`, `from-f64-allowlist.sh`, `bounds-allowlist.sh` and `work.py lint`, all clean.
- `topo`, both trees: the dump, the convex oracle, 100 segments at `Sym`, and closed-form probes at `Dual<Interval>`.
- `topo`, head: the 28 `oracle_rows` and `cone_oracle` rows un-mutated and under twelve switches; the 200 other `link::` rows un-mutated, green.
- `editor-core`, both trees: gap values, differences, sensitivities and 36 drives. On the head, all 10 rows of `gap_reads_vertex_and_edge_cells` pass.

**Not run, or stopped to hand this in:**
- The plateau row on the base: I stopped that build. The dump shows the base's hull on the same kind of segment.
- A search for refused ends near the apex, and samples across `Sym` boxes: written, not run.
- The base's timings.
- `the_lanes_record_alike_at_the_nominal_interval`: stopped with 12 rows passed and none failed. It reads no gap.
- `topo`'s fast set, clippy and the doc gate. The body lists them as still to run, and so they are.

**Rows for the fix pass:** branch `scalar/review-link-lowest`, `c752594b542`, one commit on the frozen head, no trailers. All three ran in my probe file, but **the branch's own spelling has not been built**.
- `at_an_enclosure_a_plateau_holds_both_its_ends_motions`: red on the head.
- `at_an_enclosure_a_tie_moves_as_its_root_does`: green on the head.
- `at_f64_no_decision_is_asked_for_a_tangent`: green on the head.

The worktree is clean and detached at the frozen head, and the target directory is deleted.

## Deviations

- **The least goes through `found` with the root held fixed**, where the door's text asks for the root's own tangent. Disclosed, and sound. The door's doc owes a sentence (S5).
- **The row file stays `open` with nothing left on it.** Disclosed, no reason given. It owes a closure, or a line saying what it waits for.
- **The roster of `found`'s callers.** The body defers it until PR 10905 lands. You tell me it has, so it is due now. I did not check the roster.
- **Silent:** the lost hull (1), the `Sym` box readings and the drive (3), the shorter `Interval` logs (7), and the K sample change (claim 3). The first owes the fix, and the rest a line in the body.
