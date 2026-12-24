---
id: cut-cylinders-apart-move-parts-at-a-period-mark-exactly-zero-at-its-anchor-since-9159
kind: issue
title: cut_cylinder's apart move parts at a period mark read exactly zero at the nominal since PR 9159 anchored the arc-held ellipse
status: closed
opened: 2026-12-14
closed: 2026-12-24
branch: conic/cut-cylinder-apart-at-anchor
pr: 10386
priority: P3
cost: M
---


Filed by PICKUP (PR 9309) while re-pinning `crates/editor-core/tests/revalue_corpus.rs`.

## What

`revalue_corpus::revalue_cut_cylinder` was pinned `Apart`. On main, the
apart move now parts the two builds, so `compare` falls back to the in-step
move and the row reds "compared under another move than its pin".

**The merge.** A first-parent bisect on hosted `probe.yml`, running that row
alone, names merge 539 `93632ed84`: **PR 9159** (`conic/anchor`, "an
arc-held ellipse's parameter is zero at its anchor at any phase; the
cylinder's section is held on its arc"). Merge 538 is green.

**Where it parts.** A probe at merge 539 printed the decisions around the
first difference:

| # | p0 | p1 |
|---|---|---|
| 970 | `period_near_mark` 5.261972067945381 (+) | `period_near_mark` 5.261972082760513 (+) |
| **971** | **`period_near_mark` 0.0 (Zero)** | **`period_near_mark` 4.440892098500626e-16 (+)** |
| 972 | `period_run_behind` π (+) | `period_near_mark` −2π (−) |

Decision 971's margin is exactly zero at the nominal. At the default ε it
reads one rounding off zero once the variables move apart, so the zero is
not a theorem the build carries. The anchor's parameter lands exactly on a
period's mark, and the move breaks the tie by rounding. 970 decisions are
in step before it.

**At 1e-6 and 1e-12 it holds.** The apart step scales with ε
(`revalue_corpus.rs` `step`), and there the moved margin rounds back to
zero. All 2537 decisions are in step, no flips, and the row passes `Apart`
with its floor (moved 1756 at 1e-6, 1682 at 1e-12). So the parting depends
on ε, which is against the file's premise that "what flips, and where two
builds part, is the same at every ε".

Related, the same class of an exact zero that a move reads off by rounding:
- `plate_param`'s parting at an `EntersRead::Enters` that is exactly zero
  (`work/inlane/under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane.md`;
  its earlier `point_in_loop_arm` parting is fixed by PR 9850);
- `work/onecopy/main-red-revalue-boss-union-answers-two-period-near-mark-decisions-on-either-side-since-6482.md`,
  where two `period_near_mark` margins are exactly 0 against 8.9e-16.

## How it is held

`revalue_cut_cylinder` stays pinned `Apart` (floor 1302). It is pinned red
at the default ε (`test_utils::pinned_red::row`) on its fallback to the
in-step move at 2537 decisions, and it runs as written at 1e-6 and 1e-12.

## Owed

Whether the period mark should be decided on an exact zero that the anchor
puts there. If the anchor makes the coincidence by construction, the
comparison should know it as a theorem, and then the default-ε pin comes
off. If the zero is accidental, the row may instead want the in-step move,
with an apart-to-parting row holding coverage up to decision 971, as
`plate_param` has. But that row would hold at the default ε only.

Band P1 → P3 (2026-12-24, tracker clean-up): what is wrong is the reach of a test instrument at one ε, and no wrong answer is known. The same class on four other documents is `work/inlane/under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane.md`, at P3. They stay two rows, since this one has its cause and its pin cites it.

## Closed

**Re-measured on main `a4f1530b0b`.** Still parting at the default ε, at
decision 1155 of 3093 now: a `geom_core::PeriodRow::NearMark` reads 0.0 at
`p0` and 4.4e-16 at `p1`, and the next decision is a `RunBehind` at `p0`
and a second `NearMark` at `p1`. At 1e-6 and 1e-12 the apart move holds
(3093 compared, no flips).

**Which side was wrong: the kernel.** The decisions are
`Period::run_from`'s. It named `to`'s copy by `Period::near` about `from`,
then decided which side of `from` that copy lay. `near` puts a mark at
`from`'s antipode. On `cut_cylinder` a chord's arc of the anchored section
ellipse runs from one seam to the other, which is the anchor's antipode by
the document's symmetry, at every value of its variables. The run is
continuous there: either copy runs half a turn. So the mark decided
nothing that is read, but on the mark the walk stops at once, and a
rounding off it asks the next mark. Two builds a rounding apart then took
different numbers of decisions. The zero is not a band case the apart move
must refuse. The walk asked a question that has no answer anyone uses.

**What landed.** `run_from` walks the sides of `from` on which copies
`to + k·P` lie: copy 0, then out to the first copy on the far side, then
bisect. It returns the run of the least copy not behind `from`. A copy is
decided only where the run jumps, at `to ≡ from`. A tie counts as ahead and
the walk asks on past it, as the `to` just above it does, so the sides
asked are a function of the copy read: two from a turn behind `from` to
short of a turn ahead, on `from` as a rounding either side of it (the old
walk asked 3 on `from`, 3 a rounding off it). The count still steps by a
side across `from ± P`: no walk of these sides can be constant across every
jump, since its outcomes change only there and it is unbounded, and the old
walk stepped at the antipode marks instead. `k = 0` still runs `to − from`
bit for bit. A `to` in the upper half of a turn short of a copy
`from + mP`, `m ≠ 0`, runs `(to + kP) − from`, one rounding fewer than the
old `((to + (k − 1)P) + P) − from`. The tie rule is the old one wherever the
tie falls, and that makes one enclosure sound that was not: one wider than
half a period whose least copy ahead reaches past `from + P` (`to =
[0.97, 8.63]` from 0) ran unclamped, missing its points' runs under 0.97;
it now ties on the copy below and runs `[0, P]`. The gallop and bisect is
`period.rs`'s `first_failing`. `Period::decide` keeps its own hand-written
one: sharing it through a closure that carries the stop's decision made
`m10_5_clearance_interval::a_band_whose_upper_bound_answers_at_the_root_splits_as_its_lower_alone`
about 10% slower in a debug build (20.3 s against 18.5 s, three runs each). F31's `run_from` entry in
`docs/predicate-dimension-audit.md` says so.

**Pins.**
- `editor-core` `revalue_corpus::revalue_cut_cylinder` is unpinned. It
  holds under `Apart` at all three ε: 3095 compared, moved 2324 (default),
  2292 (1e-6), 2218 (1e-12), no flips. Its floor is 2214. It owes
  `geom_brep::ContactRead::Crossing` as laundered at every ε, on main's
  `b28cc627a4` with the old `run_from` as with the new: EMBEDSMOOTH's
  `revalue-declared-tangency-reads-a-contacts-touch-that-does-not-re-value`.
- `geom-core` `period::period_rows`: `run_from_asks_alike_about_the_antipode`
  and `run_from_asks_by_the_copy_it_reads` (the counts on `from`, on
  `from ± P` and an ulp either side), `run_from_walks_to_a_far_copy_and_through_a_tie`
  (the bisect, and a tie inside it and in either gallop, by the signs
  asked), all under the probe feature; `run_from_reads_nan_where_there_is_no_copy`
  (non-finite ends, past `i32::MAX` turns, two billion turns exactly) and
  `run_from_at_an_enclosure_past_a_turn_runs_the_whole_turn`.

**Sweep.** I searched for the shape: a reader that names a copy by `near`
about a reference, then decides the copy's side of that reference, where
the answer is continuous at the reference's antipode.
- `Period::run_from`: fixed here.
- `Period::in_window` (`above`, `at_or_above`, and so `Span::on_turn`) has
  the same shape and is not fixed here. No corpus row is shown to part on
  it. Filed as
  `work/conic/a-window-rename-decides-a-near-mark-at-its-starts-antipode.md`.
- The other `near` callers name a value about a middle or a seed and keep
  the copy. Their tie at the antipode is F31's stated rule, not this
  shape. Not changed.
- `revalue_boss_union`'s two in-step `NearMark` flips at 1e-6 and 1e-12
  are not `run_from`'s. Its pin still holds with this change.

