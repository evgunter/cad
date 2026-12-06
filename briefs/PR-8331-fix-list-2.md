# PR 8331 fix list 2 — the rest of the second review, adjudicated

Second file for the lane on `briefs/PR-8331-join-pole-split-fix.md` (that file is item 0 here and
comes first). Same discipline, same branch, same reporting. Findings are quoted or paraphrased
from the review; "the reviewer" is the lane that reviewed head `45808492b7`. Reproduce before you
fix where a finding is DEMONSTRATED; if a finding does not reproduce, say so and do not "fix" it.

## Taken

1. **A jointed edge lays more chords than the whole edge at one count.**
   `Schedule::of((0.0, TAU), 26, 2, &[])` counts 28 where the settled count was 26; 1,822 of
   15,000 (span, n, m) cells exceed m·⌈n/m⌉ (`chords.rs`, `Schedule::searched`, the sub-arc roots:
   `piece(a, b)` at share `(b − a)·own/span`). My reading, to check: π·26/(2π) is not 13 in
   floating point, and the ceiling takes the rounding up a whole chord. The joints are at
   `sub_arc_joint(k, m)`, equal shares, so a sub-arc root's ask is ⌈n/m⌉ in integers and needs no
   division of parameters. After the fix: the total on a jointed edge with nothing to search is
   exactly m·⌈n/m⌉; the reviewer's row `Schedule::of((0.0, TAU), 26, 2, &[]).count() <= 26` (red
   today) and a sweep over (span, n, m) asserting `≤ m·⌈n/m⌉` go in (an enumeration, not a
   fuzz). README `[mesh.sizing]`'s sentence "never more chords in all than the whole edge at one
   count" must be true as written of an edge with joints: if "one count" has to mean "one count a
   multiple of its sub-arcs", say that in the sentence (it is this PR's own sentence).
2. **A piece whose bound does not read is held by no row.** `chords.rs` `Side::over`,
   `Err(_) => (∞, 0)`, with `schedule.rs`'s `!count.is_finite()` leaf and the clamp of an ∞
   half: made to ask nothing, no lib row goes red. Add the reviewer's row: a
   `schedule::partition` whose ask answers ∞ on one half: that half is a leaf at half its piece's
   count and the total is finite; and one through `Side::over` with a real image whose bound
   refuses on a sub-span. Then make `schedule.rs`'s module doc say what the code does there (today
   it says the parent keeps its own count; the half takes half the parent's).
3. **The fold cure's rename hides what refused.** `trimmed.rs`, the attempt loop: any `Err`
   while `rounds.curing_a_fold` is returned as `FoldedTriangle`, a `MissingEntity` included.
   Ruling, narrowing mine: the rename covers exactly what its comment argues, the cure's own
   debris: a triangle the splits drove inside the rounding (`UnresolvedWinding` on this face),
   and a fold. Every other refusal is returned as itself. First take a census over mesh (slow set
   in) and sweep's meshing modules at the three ε of which error kinds reach that arm today;
   if any kind other than those two does, list it with its body and send it with your report
   before deciding it is debris.
4. **Rows that test themselves or assert a count alone.** (a) `the_carriers_share_is_its_own_count`,
   second loop: computes `((b − a)·n/τ).ceil()` itself and asserts on its own sum, calling no
   production code: make it call production or delete it (item 1's rows may replace it). (b) The
   spin row (`chords.rs` ~1776–1808) is count-only: give it the premise, or one line saying why a
   coarser schedule cannot pass it. (c) This is the third instance of one class in this PR (fix
   list 1 items 11 and 15): sweep every row this PR added or edited for "asserts on a value the
   row computed" and "asserts a count with no premise", list the hits with a disposition each,
   and say what your pattern could not match.
5. **The rows' assembly of a schedule.** `rule_sides` + `Schedule::searched` is written three
   times in the rows (`busiest`, ~1660, ~1912), each with `n = 1`, so no row reads a real edge's
   schedule with its carrier's own count through this path: one helper, and one row with the
   carrier's real count. `arms_on` and `premise_holds` are two walkers of the same premise: one
   home, or a line in each saying what the other does not do.
6. **Docs.** (a) `schedule.rs` `MAX_PIECE_ASKS`: a circle 0.1 from the pole at δ 1e-6 reaches the
   bound too (finished search 6,903 asks), and so do rod sections; say who reaches it as
   measured, or do not name a who. (b) `schedule.rs` ~49–53, "that lattice, not its boundary, sets
   what the face's triangulation holds": nothing guards it; delete it or state what bounds the
   boundary. (c) `MAX_FOLD_ROUNDS`: the measured 12 and "twice over, rounded up" are in the code
   doc and in the README: one home (the README has the measurement; the code doc cites it).
   (d) `schedule.rs`'s module doc is 53 lines of argument over ~70 of search: cut it to the
   invariants (discipline §4); the argument goes in the PR description, which you send me.
   (e) `spun_pair`'s fixture says it is `sweep`'s `tilted_sphere_pair`'s pose: if a
   `sweep::test_support` door can host the one pose in a few lines, use one home; if not, say why
   in your report and leave it.
7. **The cost on bodies with no edge near a pole.** Measured by the reviewer, unloaded, least of
   three: cone and ball at d 1e-2: 0.14 → 0.22 s (δ 2e-2), 0.14 → 0.28 s (2e-3), 0.18 → 0.36 s
   (2e-4); the rod far from the pole 0.106 → 0.172 s. Measure where it goes: asks per edge on
   those bodies, and how many edges search at all when the whole-span count already satisfies
   every piece. If an edge whose root bound is already tight is being searched, that is a
   defect to fix here (say what the early exit is and why it cannot change a count). If the cost
   is the bound's own evaluation on spline-section images, do not optimise it here: send me the
   numbers and I file it. Either way the PR text reports the cone and ball figures beside the
   rod's.
8. **Numbers that are not this head's** (PR body and tracker): the yardstick "+92 to +96 chords a
   decade" (on this head the busiest edge at δ 1e-2 holds 144, 212, 276, 344, 412 at d 1e-2…1e-6:
   +64 to +68), also in
   `work/tesslane/a-projected-circles-azimuth-bound-is-loose-away-from-its-pole-approach.md`;
   "What still refuses" gives the 1e-7 folds as nine cells, which is the row's δ grid: over δ
   2e-1…2e-4 the circle folds at 5e-2, 3e-2, 2e-2, 5e-3, 2e-3, 5e-4 and meshes at 2e-1, 1e-1,
   7e-2, 1e-2, 1e-3, 2e-4; say "on the row's grid" or give the range. Re-take every figure the PR
   body states on your final head, and mark any you did not re-take as of which head.

## Not taken (do not build; they are in the log)

- `axis_count` beside `sizing::ceil_count`, and counts carried as `f64` ordered by `to_bits`:
  filed by the orchestrator as one row, not this unit's.
- The `budget` parameter of `Schedule::searched` and `Partition::asks` as a test seam: the budget
  is the search's own parameter and `of` is the door that fixes it. If `asks` is read by rows
  only, gate it `#[cfg(test)]` if that is one line; otherwise leave it.
- `spun_pair`'s table of which (d, spin, ε) the kernel refuses: pinned both ways, cannot rot
  silently.
- The 1e-7 row pinning the fold at three δ of eight: it is the filed row's tripwire and says so.

## Report

One report for both files: frozen head, hosted `gate ok`, per item what was done or why not, the
census of item 3, the sweep of item 4, the measurement of item 7, what moved in any pinned count,
and the PR body's replacement text. ≤150 lines.
