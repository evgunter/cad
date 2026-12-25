# Review of PR 11234 at `61a181adeb8`

**Verdict: NOT-MERGEABLE-AS-IS.** 3 MAJOR, 3 MINOR, 7 NOTE.

The door itself is right: I attacked it and could not break it. The PR also makes nothing worse than main. But two of its central claims are false.
- The one site it says it mends still certifies over members that refuse. This happens at the site itself on a spline, and again through a caller that throws the new reading away.
- A site its table calls "proof" does the same.

I saw no wrong answer anywhere; every bad member *refuses*. That is the defect this PR is about, and the one it counts (98 cases) at `walk_kept`.

The PR also conflicts with main now (NOTE 1).

Rows are on `attempts/review-one-sided-door`, commit `d7272b6aca0`. Paths below are under `/root/.local/share/cad-work/rv-door/`, with line numbers at the frozen head. In the counts, "certified" means the middle member has the box's answer and record while another member refuses.

## MAJOR

### 1. `walk_kept`'s reach is still open on a spline whose span ends about a knot. DEMONSTRATED.
`crates/geom/src/curves/on_carrier.rs:1811`; the cause is at `:917-924` (`speeds_by_span().over(..)`).

- **Cause:** a spline piece's reach uses the greatest speed of the knot spans the piece may touch. A box whose span end straddles a knot takes the fast span's speed. A member short of the knot takes the slow one's. So the box's reach does not hold the member's.
- **Door:** `answers_among` sees a reading that is undecided and clear of zero, or decided Positive, and leaves nothing. No `f64` bound is involved, and `holds_its_members` says `true`. So the gap the doc admits only "under a bound" is reached without one.
- **Pose:** a degree-1 spline along z, knot at 1, speeds 1 then 1.5 to 30. Span about `(1−1.8ε, 1+c±half)`, half 0.01 to 0.1 ε, point 10.1 to 10.8 ε off.
- **Box:** halves and answers Clear with an empty record. **Member:** stops at the piece and refuses on `PieceClear` in band.

| | boxes answered | left open | hold a refusing member | certified |
|---|---|---|---|---|
| head (same at 1e-9, 1e-6, 1.37e-12) | 31 | 17 | 14 | **7** |
| main (run, 1e-9) | 48 | 0 | 27 | 8 |

- The PR's own row passes at all three ε because it draws a line, which has one speed.
- On single-speed carriers the mend holds. Of 1,500 boxes per kind, refusing members go from 93 (straight spline), 6 (ellipse), 47 (spiric) and 2 (spline) on main to 0 at the head.
- Row: `on_carrier::review_door_rows::a_span_that_ends_about_a_knot_is_clear_where_its_members_are` (red).

### 2. `offset_derive`'s `nearer` drops the reading that the mend leaves. DEMONSTRATED.
`crates/topo/src/offset_derive.rs:1022-1032`.

- `nearer` runs `clear_by_or` inside `k_stats::step(.., |_| true)`, so the whole record goes, the parted reach included. Its stated reason is "the branch is shown past the distance, or the refusal says what it rests on". That does not cover a reach which other members stop at.
- **Pose:** two straight single-speed splines on one line. The farther one's length is 2 to 8 pieces of about ε and moves with the box. The middle point is 9.9 to 11.1 ε past the distance.
- **Box:** says which branch is nearer. **Member:** refuses, both tries spent.
- **At 1e-9:** 77 answered, **0 left open**, 17 hold a refusing member, **5 certified**. At 1e-6: 76 / 0 / 16 / 6. At 1.37e-12: 77 / 0 / 17 / 5.
- Main gives the same counts at 1e-9. So for this caller the mend changes nothing.
- I read the other callers that run the walk aside: `curve_pair/span.rs:516` and `:1970`, and `curved_edges.rs:395`. By inspection they keep the record where they rest on Clear, or are harmless.
- Row: `offset_derive::review_door_rows::the_nearer_branch_over_a_box_is_every_members` (red).

### 3. `end_root.rs`, "each window shown is a proof", is not a proof that members agree. DEMONSTRATED.
`crates/geom-brep/src/curve_face/end_root.rs:445` (`WINDOW`), asked at `:477, 500, 516, 522`; the decision it feeds is at `:419`.

- Which window is found decides what `EndRootRead::Whole` reads. A member shown the full run reads what is left past a quarter turn, which is in band, and refuses `Window(Some)`. The box, not shown the full run, halves, reads `Whole` Positive and answers.
- **Pose:** an arc tangent to a unit wall, its radius at the turn (about 0.5 and 1.5), span π/2 plus 2, 5 or 9 ε/ρ, half width 0.1 ε to 1e3 ε.
- **All three ε:** 24 answered, 0 open, 24 hold a refusing member, **24 certified**. Main at 1e-9: the same 24 of 24.
- By inspection the refusal reaches a boolean: `crates/topo/src/boolean/reduce.rs`, `junction_end_window`, maps it to `JunctionEndUnsettled::InBand`. No whole document was driven.
- The P1 row `work/boxfinish/a-box-and-its-member-may-halve-an-end-roots-window-differently.md` already knows that records part here. It does not say that a box certifies over a refusing member. Neither the PR's table nor its audit row points to it, and both call the site sound.
- Row: `end_root::rows::review_a_window_shown_over_a_box_is_no_answer_for_a_member_shown_the_run` (red).

## MINOR

1. **`answers`' doc states its gap too narrowly.** `k_stats.rs`, "What the caller owes under a bound". A box decided the other way needs no bound, only a margin whose inputs the box chose differently (MAJOR 1). `Margin::holds_its_members` cannot see this. DEMONSTRATED by row 1 at speed ratio 30.
2. **The near end of a passage is written up as worse than I could make it.** `edge_gap.rs:190-197`, the PR body, and the row's doc.
   - I compared single rays: 15,208 box rays at 1e-9 with the start about the passage, and similar numbers at the other two ε. Every box ray in the record was itself in band and open. None gave an answer that a member's ray did not.
   - This suggests that the box's ray does not go on *to an answer* here, and that the answers come from later rays. By inspection I believe a proof exists: the box's gap is not past the band wherever a member's is not.
   - The site is harmless as far as I can tell. The comment "a member's ray may end where its box's goes on" misleads.
3. **That row's draw is narrow, and its floor is nearly empty.** `near_parallel_rows.rs:499` asks for one answering box (`tally.holds(.., 1)`). The start is always square to the lean, so no edge is met nearer than the start. I did not draw starts near two edges, near a vertex, in thin bodies or on curved faces.

## NOTE

1. **Main has moved and conflicts.** At `85b08495fa2`, `crates/geom-brep/src/curve_face/pose.rs` conflicts: the ball cull is now `past_a_clearance`. That code and `census.rs:8748` on main use `shows_positive()`. So "every site says it" will be untrue after a merge unless both are turned.
2. The door-beside-PR-11053's-ladders row is "left" only in the audit row's text. PR 11053 is now on main, and nothing is filed for it.
3. The table omits `geom-core/src/bisect.rs`, which only notes a reading into `Wanting`. It is harmless.
4. `ray_walk.rs:576-590`: a place read early sets a ray aside, and the "not past the cluster" reading is not among what the ray rests on. This affects completeness only. Main has it, and the audit row says so while the PR body does not.
5. **The leaf argument is sound for what it says.** `answers` only adds readings, so where it never fires no leaf moves. It says nothing about sites that should fire and do not (MAJOR 1 to 3). With 912 of 1,252 slow rows unrun, "no document is known to lose a leaf" is accurate, and is no more than that.
6. **`Waiting`:** only "inside an end" rests on that premise. "A vertex behind the start" waits too, and its argument holds by inspection, because the edge rests on the reading.
7. Three `prunes` sites rest on no proof, and only two of those draws are in this PR. For most other sites no row compares a box with its members, so a wrong "proof" there would go unseen, as at `end_root`.

## Departures from the body
- "mends the one that was wrong": not on splines with a knot, and not through `nearer`.
- "`end_root.rs`, 4: proof": false.

## Claims

| Claim | Result |
|---|---|
| `f64` unmoved at every site | **held**, by inspection of each site; fast sets pass |
| Door reads the band's edges as a decision does | **held**. A new row runs every pair of ends at each edge ±1 ulp, zero, far and infinite, for all six `ShownBy`, against the `f64` funnel at each member, at three ε |
| NaN, point box, `Dual`, `Sym` | **held** by the PR's rows, which I read and ran at three ε |
| Under an `f64` bound any undecided reading is left | **held** |
| Main's `walk_kept` certifies over refusing members | **held** (my own draw) |
| `walk_kept` mended | **broken** (MAJOR 1, 2) |
| `end_root` proof | **broken** (MAJOR 3) |
| `line_patch`, no member refused | not refuted, weak: 22 answering boxes of near-tangent lines, no bad member; I stopped it as too slow |
| Near end harmless | not refuted |
| Other "proof" sites | held **by inspection only** |
| Planted faults go red | **held**, all six: `prunes` at `walk_kept`; every reading left; none left; a point leaving its own; zero not asked; the bound ignored |
| 6,884 and 6,847 fast tests pass | **held**, 1e-9. Only my own rows were red |
| 460 / 98 / 1,040 / 589 / 4,163 / 16,652, and the `editor-core` counts | not checked |

I also made every `prunes` leave its straddle. Besides my own rows, that turned red 3 rows in `geom` (all `walk_kept`) and 3 in `geom-brep` (2 in `end_root`, 1 in `line_patch`). No row in those two crates notices the difference at any other site. I did not run this in `topo` or `sweep`.

## Style
Exercised: Q1 to Q7. The first three matter most.

- **`ShownBy` is a second `SizedPass`** (Q1, sure). `k_stats.rs:3904` against `predicate.rs:2619`. Both name the set of signs that pass, with the same variants (Positive, Negative, Zero, NonZero, NonNegative), and `holds` does what `admits` does. They have already drifted: one has `NonPositive`, the other `AnySign`. Nothing in the diff mentions the other.
- **`window_gap` works around the missing "any sign"** (Q1/Q2, sure). `curve_face.rs:558` asks `prunes` twice through a closure, once by NonNegative and once by Negative, then has a dead `unwrap_or(Zero)`. `ShownBy`'s doc says a test that every sign shows "asks nothing", yet this site is one. `stands.rs` strains the door the same way: it prunes, then reads `undecided()` itself.
- **`why` is prose that nothing checks, in a parameter that is thrown away** (Q2/Q5, sure). `let _ = why` at `k_stats.rs:3978`. "a proof:" is a naming convention, and MAJOR 3 is one that was wrong. Several strings argue that the box's own answer is right ("every window shown holds the end's root alone") and not that members agree, which is what `prunes` asks. `WINDOW`, `HELD` and `ENDS` are of this kind.
- **The new `on_carrier` row hand-rolls the shared comparison** (Q1/Q3, sure). `on_carrier/rows.rs:2598` takes `Draw` and `off` from `test_support::members`, but writes its own box-against-members loop where `trial` and `Tally` exist. Its version does not compare records, so it does not show which cases certify.
- **Measured counts and dates in test docs** (Q6, sure). `line_patch.rs` ("4,163 read whole… 16,652 members") and `near_parallel_rows.rs` ("589 answered… 1,040 times"). The tests draw other sizes, and nothing goes red when the numbers stop being true.
- **An unwrapped 120-column doc line** at `line_patch.rs:2224` (sure).
- **Two paths for one import** (sure). `edge_wedge.rs`, `half_angle.rs` and `stands.rs` spell `ShownBy` through its module; the other sites import it.
- **`prunes` and `answers_among` borrow, `answers` consumes** (Q7, likely). `answers`' doc tells a caller to ask twice of one reading, which works only in one order.
- **Two reasons stated per site** (Q2, likely). `one_sided` already takes a `why`, and each `prunes` takes another, often restating the first.
- **`shows` and `shows_positive` stay public "for `passes` alone"** (Q6, likely). Main has since gained two more callers, so the way round the door is already being used.

## Ran and not run
- **Ran:** the fast sets of `geom-core`, `geom`, `geom-brep` and `topo` at 1e-9; the door rows, `end_root`, `nearer` and passage rows at all three ε; the knot row at all three ε; the three MAJOR rows on main at 1e-9; the planted faults; `work.py lint` (clean).
- **Not run:** `sweep`, `editor-core`, any slow row except the passage draw, clippy, and any whole document or boolean through the three findings.
- **Clean-up:** the main worktree and the target directory are removed. Logs are in `/root/.local/share/cad-work/scratch-rv-door`.
