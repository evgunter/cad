---
id: a-document-can-still-be-built-over-a-parameter-box-at-plain-interval
kind: issue
title: A document can still be built over a parameter box at plain Interval: the driver's expression-off mode, an axis door that admits width there, and the tests, pins and benches that run on it
status: dispatched
opened: 2026-12-06
priority: P1
cost: H
branch: boxfinish/plain-box-lane
---


ERROR-DESIGN E1 and E6 (Ev, PR 7852, 2026-12-06): a value over a
parameter box is a `Sym<Interval>`, read through its expression, and
no leaf is certified at `Interval` alone. The tree can still do
otherwise. Named by the three designers of the wide-support fork when Ev asked how far PR 7852 reaches (2026-12-06; `probe/briefs/fork-wide-support/A-reach.md`, `B-reach.md`, `C-reach.md` on `boxfinish/briefs`), each from the tree. The site-by-site hit list is the reach census's (`probe/reach-census.md` on `boxfinish/reach-census`), appended here when it reports.

**What builds a document over a box at plain `Interval` today.**
- The driver's expression-off mode: `SymbolicDials::off()`,
  `LeafLane::Numeric`, `LeafPrior::Numeric` (`editor-core`'s drive).
- `impl AxisScalar for Interval` admits a span of real width, and
  `Sym<T>`'s unnamed `axis` mints an opaque value.
- Tests, pins and benches that run on that lane:
  `m10_3_driver_interval`, `m10_4_stackup_interval`,
  `intent_s5_a_relation`, `docm2_part_interval`,
  `m10_derived_frame_interval`,
  `a_turned_discs_union_refuses_on_the_widened_copy`, the other
  `*_interval.rs` files, and the K-sweep CSV's numeric columns.

**The unit.**
1. First the differential the designers made a condition: `Sym<Interval>`
   with every symbolic rule off against plain `Interval`, bit for bit
   on the M10-3 pins. If it holds, the comparison rows ("what does the
   expression buy") keep their instrument at the pair. If it fails, the
   plain box stays reachable through a door only test builds compile,
   and this row says so.
2. Check before deleting: whether `LeafPrior::Numeric` has a consumer
   at zero width, and whether `Sym<T>`'s `axis` builds its interval
   half through `T::axis`.
3. Then: `AxisScalar::axis` at plain `Interval` answers "this scalar
   cannot represent it" for a span of real width (the state is not
   representable, not forbidden by a rule); the expression-off mode
   goes; each test above is re-cut at the pair, or deleted where its
   subject was the retired lane, one line each in the PR body.
4. `a-chains-link-refuses-at-an-edges-stored-curve-with-the-box-arm-off`
   loses its subject with the lane and closes here.

Signed: (BOXFINISH orchestrator)

**Dispatched 2026-12-06 01:00 UTC**: an Opus 5.5 implementer on
`boxfinish/plain-box-lane` (brief `probe/briefs/plain-box-lane.md` on
`boxfinish/briefs`), the differential first and an interim note before
anything is deleted. Tier: single FULL review on Fable 5.2 (a removal
whose risk is a test re-cut that stops testing; believing it takes more
than reading it).
