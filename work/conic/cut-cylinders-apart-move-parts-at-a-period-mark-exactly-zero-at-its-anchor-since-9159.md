---
id: cut-cylinders-apart-move-parts-at-a-period-mark-exactly-zero-at-its-anchor-since-9159
kind: issue
title: cut_cylinder's apart move parts at a period mark read exactly zero at the nominal since PR 9159 anchored the arc-held ellipse
status: closed
opened: 2026-12-14
priority: P3
cost: M
closed: 2026-12-25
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

## One cause with two other rows (EMBEDGATE, 2026-12-23)

The same tie parts
`work/onecopy/main-red-revalue-boss-union-answers-two-period-near-mark-decisions-on-either-side-since-6482.md`
and
`work/embedgate/two-revalue-documents-part-at-a-period-mark-read-at-exactly-zero-on-the-gate.md`:
a parameter exactly half a turn from the reference it is named about, so
the half-period mark's margin is 0 in ℝ and the last bit picks its sign.
`Period::near` takes either copy and both name one point (audit row F31).

Here the reader is `Period::run_from`, in `topo::chord_join`'s
`chord_arc`, where the split halves an arc's half turn. Both builds get a
run of π; the arc they store holds another expression for it. Read at the
default ε on `embedgate/gate` `cb999c93395` and `embedgate/merge-main-2`
`4f42b28a516`, not on main: with the F31 decisions left out, the build's
choices agree throughout with no flip. Leaving them out of what
`revalue_corpus` compares would answer this row and ONECOPY's; the cost
is that a constant that should have moved is no longer caught in those
margins.

Band P1 → P3 (2026-12-24, tracker clean-up): what is wrong is the reach of a test instrument at one ε, and no wrong answer is known. The same class on four other documents is `work/inlane/under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane.md`, at P3. They stay two rows, since this one has its cause and its pin cites it.

## 2026-12-24: with the switch deleted, both moves part on a step of a question (BOXFINISH)

Measured at 1e-9 on `d3354b255f` (PR 9931) with the leaf-switch deletion
(`d0fd214c9e5`) merged in. Without the deletion the row stops in step, as on
main, at 3,094 compared.

The in-step move parts at choice 2777 and the apart move at 2817, both on
`geom::FootRead::On` (−5.6e-17 and −4.4e-17, zero): one build asks it twice and
the other not at all. The point stands 0.65 m from a conic arc. The arc's two
end chords are read just before it, and the carrier's gap and clearance after.

**No build answered otherwise, and no certificate rests on it** (by reading).
The reader is `topo`'s `ConicArc::hit`, which asks `Span::read`, one question
since PR 9931, and the search for the foot is a step inside it that no node's
record holds. The row compares `sym::revalue::record`'s stream, which holds
every decision taken. It pairs apart only those taken in an unlogged scope
(`k_stats::off_the_record::here`), and a step inside a question's attempt is
not marked as one.

**The cure** is there: a decision taken inside an attempt is marked as off the
record, and pairs in the stream that already is. It must still be re-valued
there, value by value, since a computed value read back as a constant is as
wrong inside a step as outside one: a value laundered inside an attempt has to
turn a row red. Other rows compare this stream too, so their counts may move.
It is the foot-reading lane's next unit.

## Note from ONECOPY (2026-12-24, PR 10358): `boss_union`'s ties do not settle this row

The cause is the same: an angle on a mark of `Period::near` at the nominal, which the moved lengths round off it at some steps and not at others. `revalue_boss_union`'s two flips were decided owed, and `revalue_corpus` allows them as `Tie`s, for a reason that is not this row's. Its point is off the arc's carrier, so nothing after the mark names the copy or reads a side, and its builds stay in step. Here the builds part at the next decision, which is `period_run_behind` in one and another mark in the other. So a `Tie` does not cover this row, and its pin stands. `step()`'s doc in `revalue_corpus.rs` now names this parting as an exception to "the same at every ε".

**The mark is a step off the record (BOXFINISH foot-reading lane, 2026-12-24).** The instrument now reads a question's steps apart from the record, so the turned `PeriodRow::NearMark` no longer parts the builds: every decision on the record is in step at the default ε, under the apart move. The row still cannot hold there. Past the mark the two builds walk another copy of the period, and some 340 margins differ, which reads as a laundering: the pin holds all 33 predicates. All but two of the margins differ in their last bits, 8.9e-16 at most.

The two are `PeriodRow::RunBehind`, +π in one build and −π in the other. The splitter asks them of one chord's arc (`topo/src/chord_join.rs`, `chord_arc` and `oriented_arc`, by `Period::run_from`). The arc is half a turn long, so its end's copy nearest its start is as near ahead as behind, and rounding picks. The sign picks which of two sums is the run, `n − from` or `n + τ − from`, and both are half a turn, so it steers nothing: the two builds' node records are the same, verdict by verdict (measured).

 The pin at the default ε stops on that now, and not on the fallback to the in-step move. What is owed above stands.

## Closed 2026-12-25: PR 10682 cured it

Measured, all three rows of ε: on main at `2208de464f2` the pin above holds, and
on `a6d8a9c36aa`, PR 10682's merge, nothing re-values away at the default ε, so
the row runs as written at every ε and has no pin. That PR takes a chord's end
from its section's own reading, where it was the start plus a rounded span, and
starts the section's parameter at another vertex. Which of the two did it is not
measured.

Marks still turn there, inside a question: each ε leaves 8 to 13 of the row's
5,912 steps unread, pinned by question. Each follows a `PeriodRow::NearMark` that
is 0 at the nominal and off by a rounding when moved. What is left over is
another copy of an angle, or a margin one last place away, and no constant.
