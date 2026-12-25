# PR 11050 at 036e4bcfc8 — review A (correctness and style)

**Verdict: NOT-MERGEABLE-AS-IS**, on finding A1 alone. The cure does what it is for: I found no lost meeting at the head, and it closes the box hole. But it now always refuses a clean, common pose that main answers, and the body describes that cost as nearly all folds a few band widths long.

**Counts:** MAJOR 1 from this PR, plus 1 MAJOR that main has too. MINOR 4. NOTE 5. Style is separate, below.

**Read first: the body changed at 18:04Z, while I was reviewing; the head did not.** The body now admits over-refusal on creased splines, the uncovered charge, and main's loss with the walk's own steps. I judged against the new body. It names a tighter bound on `attempts/a-strayed-pair-fix-pass`, which I did not read or run.

## Findings

**A1. MAJOR, DEMONSTRATED. An edge that ends on an interior corner of a creased spline is refused, at any distance scale.** `walk.rs:938` (`strayed`) and the cut-finer block at `walk.rs:~1800`.
- **Pose:** a line from (0,0,0) along (0.3,1,0). The spline is the degree-1 polyline (−1,0),(0,0),(1,±…) with its corner at knot 0.3. The legs are about 1 m and the angle is wide.
- **Head:** `Unsettled(Meter{OneStretch})` in both orders, with the right meeting already in `found`. **Main:** one meeting, in both orders.
- **Rate** (3,000 poses, both orders, 1e-9; line, circle and ellipse against splines of degree 1–3; corner at a random knot): **head refuses 6,000 of 6,000; main answers 6,000 of 6,000**. At 1e-6 and 1.37e-12 the head also refused everything (300 poses each).
- When the corner is at a dyadic parameter such as 0.5, the head answers. A test with round knots would miss this.
- **Cause (by reading):**
  - A piece always straddles the crease, so the bend bound is infinite and only `g + z + 2·span < 10ε` can prove the pair.
  - The walk stops cutting at a reach of 10ε, so that can almost never succeed.
  - With the `strayed` question switched off, 600 of 600 answered correctly.
  - Cutting on to 2.5ε recovers most lines (600 of 628) but only 444 of 712 circles and 218 of 660 ellipses. Cutting finer alone is not the fix.
- **Row:** `joint_rows::an_edge_that_ends_on_a_splines_corner_meets_it_there` (red). The pending tighter bound should be run against it.

**A2. MAJOR, DEMONSTRATED, main has it identically; not this PR's code. A box joins two span ends that a member keeps apart, and certifies.** `curve_pair.rs:1646` (`joined_to_ends`) and `1732` (`run_joins`).
- **Pose:** a line's start on an ellipse arc, with the arc's stop 34ε further along the line. The ellipse's semi-axis is boxed ±5.475e-11.
- **Box (`Interval` and `Sym<Interval>`):** one meeting, nothing open. **The member at −h (`f64`):** refuses, escalated, with a second meeting 3.4e-8 away.
- The verdict logs part exactly at the `EndRunRead` questions: the box proves the run and the member does not. The box's end is only 1.0001× the turn; at 1.05× it is open.
- This was the only such box among about 2,900 closed boxes of ordinary draws.
- **Row:** `found_meeting_rows::a_box_joins_no_ends_that_a_member_keeps_apart` (red). It deserves its own tracker row.

**B1. MINOR, DEMONSTRATED only with an injected polish; no pose found that reaches it. `strayed` can answer over a reading that is undecided.** `walk.rs:938`. The rest-of-piece proof asks only that no two points be within the zero.
- Pieces that pass 5ε apart, or that cross a second time 1e-4 away, are answered as one meeting when the pair was polished to the found one. Read where they are, both refuse.
- **Row:** `walk::tests::a_pair_at_a_found_meeting_hides_no_undecided_reading_of_its_pieces` (red on both cases).

**B2. MINOR, DEMONSTRATED. The charge for a member's place had no row of its own** (`answers_for`, `curve_pair.rs:1365`). With it removed, all 562 `curve_pair` rows pass. The body now says so. **Row for it:** `found_meeting_rows::a_ring_is_asked_past_both_points_of_a_boxs_pair`. It is green at the head. My probe shows the same pose closing over refusing members with the charge off; I did not run the finished row itself under that mutation.

**B3. MINOR, DEMONSTRATED. `a_wild_polished_place_loses_no_second_meeting` has no floor on how many readings answer.** At Δ = 1e-2 with the row's first 200 seeds, both orders, 0 of 400 answered at the head. A rule that refused everything would pass that part. Its sibling row does assert that both cases are reached.

**B4. MINOR. The body understates A1.** "13 of the 16 are one family, polylines with folds down to a few band widths" reads as a sliver problem. Also, "Main refuses each of the 11 in the other order" is true of those 11 only. On my draws (seed 5, 15,000 poses a family, both orders):

| family | main answers, head refuses | main answers both orders |
|---|---|---|
| cluster (shared points) | 44 | 40 |
| folds | 400 | 336 |
| tangent | 4 | 4 |
| ends near crossings | 3 | 0 |

**Notes**
- **N1.** `first_unanswered` (`curve_pair.rs:938`) asks a held refusal of the seat alone, without the charge that `answers_for` makes. Possible box hole, BY-INSPECTION only.
- **N2.** The proof "the pieces hold no meeting" has no row: with it removed, all 562 pass.
- **N3.** The editor-core drum row (about 28 s, slow) asserts only that nothing certifies. By the body it is not red on main, so it pins nothing this PR changed.
- **N4.** On boxes aimed at the turn (250 poses), 675 closed boxes at the head have an `f64` member that gives the same meetings but leaves an escalation open. Main has 799 such boxes, and in 9 of them a member refuses. No closed head box had a refusing member, there or in 1,800 further poses.
- **N5.** Seven of my tangent-family readings changed to or from refusal at the band's edge (1.05e-9). I did not trace them.

## Claims

| claim | result |
|---|---|
| Proof in `strayed`: the bend term and the `2s` term | Held, by inspection. It is not asked where the window bounds a reach |
| No meeting lost at `f64` | Held on my draws: 0 lost in about 180,000 readings with the walk's own steps, and 0 in about 53,000 with random polishes |
| Positive control for the loss | With random polishes main loses 5 of 400 and the head 0 |
| Both-points rule | Held; one row pins both places it is asked |
| A box answers only where members do | Held for the ring; broken by A2 in the end join, on main too |
| Dual reads as `f64` | Held: 8,000 of 8,000 the same |
| `Sym` | Only through rows; not swept |
| `offer` asks one point | By inspection a solved point covers its members; not driven separately |
| Cost of cutting finer | Always ended. Time in `meet` is about main's, but my load varied, so this is no measurement |
| Three callers of a refusal's `found` | Held by inspection: each found meeting is decided, and `OneStretch` maps to `Unread`. No body tried |
| Main loses 138 folds | **Not reproduced.** The harness at that branch's tip gave 32,000 refusals and 0 losses on both main and the head |
| Draw tables, driven document, Booleans, fast and slow suites, clippy | Not checked |

## Each part put back to main's form (562 `curve_pair` rows)

| part undone | rows red |
|---|---|
| Ring reads the first point only | `a_found_meeting_stands_for_no_pair_with_one_point_at_it` |
| Charge for a member's place | none |
| `strayed` off | `a_pair_snapped_to_an_end_elsewhere…`, `a_corner_past_a_polished_pair…` |
| `strayed` off and first point only | also the joint wild row (slow) |
| Charge off and first point only | `a_ring_is_open_where_a_members_pair…` (slow) |
| No un-snapped retry | `a_pair_snapped_to_an_end_elsewhere…` |
| Point scalars charged | 3 rows |
| No cutting finer | `two_spans_of_one_net_are_read_alike_over_enclosures` |

- So the joint wild row is red only when two parts are undone together. The body says this of the ring row but not of this one.
- The two tests given smaller pieces still test what they did, by inspection.

## Ratings
- **Idiom and structure: 3.** `Seat` and `answers_for` are clean, but the kind of scalar is inferred from a hull's width.
- **Test quality: 3.** The unit rows are sharp. The charge is unpinned, one main row has no floor, and no row ends an edge on a crease at an uneven knot.
- **Honesty of docs and comments: 4.** The body reports its own errors and limits. It loses a point for B4 and the stale module docs.

## Style
Questions exercised: Q1, Q4, Q5, Q6, Q7. Not exercised: Q2, Q3, Q8.
- **Sure (Q4/Q5):** `walk.rs` module docs and `walked`'s `# Errors` do not mention `strayed`, the finer cutting or the `OneStretch` refusal.
- **Sure:** over-long unwrapped doc lines at `ring` (`curve_pair.rs:~870`) and in the `polish.rs` module docs.
- **Likely (Q1):** `Along::beside` and `Along::strays` (`polish.rs:281`, `298`) spell one bound twice.
- **Likely (Q7):** `WindowBound.strays` is set to ∞ in `polish::bound`, then overwritten by hand in `walk::window` and `pose::closest`.
- **Likely (Q7):** `one_member` (`curve_pair.rs:840`) infers a scalar's kind from whether a hull is finite.
- **Likely (Q7):** `read_polished`'s loop reads the same pair twice when nothing was snapped; `window_span` is computed again in `strayed`.
- **Unsure:** the refusal text "a residual the band cannot meter" is odd for a strayed pair.
- **Q6:** fine; the follow-up is filed.

## What I ran
- `curve_pair::` at the head: 562 of 562 at each of 1e-9, 1e-6 and 1.37e-12. Main: 556 of 556 at 1e-6 and 1.37e-12.
- My four new rows at all three tolerances: three red, one green each time.
- The sweeps above, against real main and head binaries.
- **Not run:** topo, sweep and editor-core tests, clippy, slow suites, hosted CI. Random polishes on the tangent family timed out. My draws hold no spirics.
- My sweep's near-miss counter gave false positives, so I report nothing from it.

## Housekeeping
- **Rows pushed:** `attempts/review-strayed-a` at 83c720f18d: four rows plus the ignored probe `curve_pair/review_probe.rs`. It is red by design and not to be merged as is. As you asked, no co-author trailer. Nothing was posted on GitHub or pushed to the PR's branch.
- **Isolation:** early on, a `ps` showed me the partner's process command lines: binary names `rvx_main`, `rvx_mut` and `mut_tests`, their row filters, and some example names. I opened nothing of theirs. I also fetched `review/walk-answers-second`, the harness branch named in the PR's comments.
- **Cleanup:** my target directory and main worktree are removed. The worktree `/root/.local/share/cad-work/rv-pair-a` is clean at the pushed commit. Logs and `mutants.patch` are in `/root/.local/share/cad-work/scratch-rv-pair-a`.
