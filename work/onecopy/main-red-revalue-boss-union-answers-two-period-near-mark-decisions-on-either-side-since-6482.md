---
id: main-red-revalue-boss-union-answers-two-period-near-mark-decisions-on-either-side-since-6482
kind: issue
title: Main red at eps 1e-6 and 1e-12: since PR 6482 revalue_boss_union's two builds answer two period_near_mark decisions with different signs, each on a margin of exactly 0
status: closed
opened: 2026-11-14
priority: P1
cost: M
closed: 2026-12-24
---


Found by PCERT's nightly-reds lane on 2026-11-11 and held on GREEN until its merge was named (`work/green/main-red-revalue-boss-union-reads-two-period-near-mark-flips-at-1e-6.md`, closed onto this row); bisected by GREEN's ε 1e-6 lane (`green/eps-1e-6`, PR 6934).

**What fails**, at ε 1e-6 and at 1e-12, green at the default ε. `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p editor-core --test all -E 'test(=revalue_corpus::revalue_boss_union)'`, on main `b363f5fa1`:

> boss_union: the decisions the builds answered with different signs are not the owed ones, in order ([]) … flips: [(5609, "period_near_mark", 0.0, 8.881784197001252e-16), (5617, "period_near_mark", 0.0, 8.881784197001252e-16)], mode: Some(InStep) … left: ["period_near_mark", "period_near_mark"], right: []

Both flips are `geom-core/src/period.rs`' `period_near_mark` on a margin of exactly `0.0` against `8.9e-16`. The two decisions' indices drift from night to night (5999 and 6007 of 11640 on 11-10; 5609 and 5617 of 11130 now); the flips do not.

**Bisected, first-parent, at ε 1e-6:** green at `7072c784b`, `477efb442`, `4f80e4eb5` and `e9eaae651`; red at `a6f0b5e99`, the merge of PR 6482 (`onecopy/angle-reads`), whose first parent is `e9eaae651`; red at `1f7642056` and main. The nightly agrees: it passed on 11-04 (main `63cbd7c3`) and has failed since 11-05 (main `ccaa9e0b`).

**Owed.** Decide whether `boss_union` owes these two flips, and name them in the row's owed list with the reason, or whether a parameter standing on a period's mark should not turn on that last place. Why the default ε does not show them is part of the answer.

**Pinned** (PR 6934): `revalue_boss_union` is a standalone test under `test_utils::pinned_red::row` at 1e-6 and 1e-12, on the two flips with their margins and without their indices. Take the pin off with the decision.

## One cause with two other rows (EMBEDGATE, 2026-12-23)

The same tie parts
`work/conic/cut-cylinders-apart-move-parts-at-a-period-mark-exactly-zero-at-its-anchor-since-9159.md`
and
`work/embedgate/two-revalue-documents-part-at-a-period-mark-read-at-exactly-zero-on-the-gate.md`:
a parameter exactly half a turn from the reference it is named about, so
the half-period mark's margin is 0 in ℝ and the last bit picks its sign.
`Period::near` takes either copy and both name one point (audit row F31).

Here the reader is `ConicArc::hit`, reached from `point_in_solid_faces`
through `RuledFaceRegion::on_edge`. Read at 1e-6 on `embedgate/gate`
`cb999c93395` and `embedgate/merge-main-2` `4f42b28a516`, not on main:
the build's choices flip at these two marks alone, and with the F31
decisions left out they agree on every choice with no flip. 1e-12 was
not run. Leaving F31's decisions out of what `revalue_corpus` compares
would answer this row and CONIC's; the cost is that a constant that
should have moved is no longer caught in those margins.

## Decided: the two flips are owed (2026-12-24)

Both are one question, asked on the boss's two rims: is a vertex of the rim it makes in the plate's top on that boss rim's arc over `(0, 2π/3)`. Each rim is cut in three, so the vertex at `4π/3` stands exactly half a turn from the arc's middle, on a mark of `Period::near`. On the nominal the margin is 0. On the moved one, at some steps, the angle's `atan2` is an ulp lower and the margin is `8.9e-16`.

No answer turns on it, because no side is read. Each boss rim stands 0.5 m from the plate's top, and `Span::read` answers a point off the carrier (`OnCarrier::Off`) before it reads an end's side or anything else off the copy. The review of PR 10358 showed this; the lane had argued it from the naming on the arc's own turn, which never runs here. The reader that ledger row F31 marks *Not yet*, `Span::witness_params`, is not among the callers. `span_rows`' `a_point_off_a_circle_is_off_an_arc_with_no_side_read` holds it.

The default ε does not show them because the revalue step is `100·ε`: another ε moves the lengths by other amounts, and at 1e-9 the moved vertex's angle happens to keep its double. Nothing about 1e-9 protects the row.

`revalue_corpus`'s `Tie` names such a flip: its predicate, how many there may be (two), how far off zero the moved margin may read (a few places of a turn), and the test that holds that no side is read. The pin is off. With main at `0c4668fa6` the row passes at 1e-6, 1e-9 and 1e-12. On a later main it is red at all three for another reason, `ContactRead::Crossing`, which is `work/embedsmooth/revalue-declared-tangency-reads-a-contacts-touch-that-does-not-re-value.md`'s.

At the least ε, 1.37e-12, where the row at 1e-12 now runs (`.config/least-eps`), the two builds agree on every decision compared.

**The `Tie` is gone too (BOXFINISH foot-reading lane, 2026-12-24).** Both marks are steps off the record, which the instrument now reads apart, and on it no decision turns at any ε. So the row owes nothing there, and `Tie`, which had no other user, is out of `revalue_corpus`. The marks still turn, and others with them now. What a build asks beside one is what the row leaves unread, 52 to 59 of some 7,600 steps, and it pins that count. `a_point_off_a_circle_is_off_an_arc_with_no_side_read` stays.
