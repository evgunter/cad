---
id: a-document-can-still-be-built-over-a-parameter-box-at-plain-interval
kind: issue
title: A document can still be built over a parameter box at plain Interval: the driver's expression-off mode, an axis door that admits width there, and the tests, pins and benches that run on it
status: closed
opened: 2026-12-06
priority: P1
cost: H
branch: boxfinish/plain-box-lane
pr: 8496
closed: 2026-12-13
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

## Sites (2026-12-06), from the reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`; read at the sites unless marked swept), appendix A

- **One production lane, the off mode**: `drive.rs`'s `classify`
  replays a leaf at plain `Interval` from the plain node store and
  classifies it certifiable; `LeafLane::Numeric`; `LeafPrior::Numeric`
  (no consumer at zero width beyond the numeric lane's own replay in
  `stackup.rs`: it dies with the lane). No production code sets the
  mode, but four public fields reach it: `DriveConfig::symbolic`
  (re-exported by `pncad`), `SymbolicDials::enabled`,
  `RangeBudget::symbolic`, `ClearanceQuery::symbolic`.
- **A second public door**: `mate::solve_document_at::<Interval>`
  (tests only over a box).
- `AtRestPolicy for Interval` treats plain `Interval` as a box scalar
  (`topo`'s `props.rs`): in effect
  `delete-the-box-scalar-sweep-leaf-switch`.
- The tour's chain cell (`demos/tour/src/chaintol.rs`).
- **The axis door**: `AxisScalar::axis` admits width at `Interval` and
  at `Dual<Interval>`, and `Sym<T>::axis` builds its interval through
  `T::axis` (`analysis.rs`), so `Interval::axis` cannot refuse width
  until `Sym` builds its interval itself.
- **Tests**: about 13 off-mode drive rows (among them the cost table's
  source `m10_7_what_the_tier_costs`, and
  `r2_a_zero_term_budget_reproduces_the_tier_off_verdict`, a
  verdict-text half of the differential); about 25 `editor-core` sites
  at plain `Interval` over a box; about 35 kernel-crate sites that
  build a parameter as a wide plain `Interval` (swept) and about 40
  borderline (a straddling value fed to pin an escalate contract):
  each owes a disposition. No box evaluation in `pncad-py`, benches
  or tools.
- A defect found on the way: `m10_8_arc_family_interval.rs` prints
  "tier OFF" while its harness drives with the tier on (an ignored
  evidence probe): fixed or deleted here.
- Rows whose premise this unit changes, each given a line when it
  lands: `work/pydoor/the-drivers-symbolic-dials-have-no-name-on-the-facade`
  (would name the off mode), `work/tier/symbolic-tier-costs-95-percent-…`
  (the off mode as its baseline), `no-interval-fixture-exercises-a-leaf-…`,
  `work/pcert/loft-builds-at-interval-and-refuses-a-rational-column-at-sym`.

**In review (2026-12-06)**: PR 8496. The differential holds bit for bit
but for E12's structural question (the orchestrator's ruling: its
closed spellings are the stated exception, not a failure), so the final
state is "holds": `AxisScalar` for `Interval` binds a span of no width
alone, the pair keeps the width through `AxisValue`, and the
expression-off mode is gone. `Dual<Interval>` binds a span of no width
alone too (its build of record would be plain `Interval` over the box);
what a derivative over a box is read at is
`a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters`'s
open question. The PR body carries the tables, every test's disposition
and the sweep.


## Closed (2026-12-13): PR 8496

No document is built over a parameter box of width at plain `Interval`. `AxisScalar` for `Interval` and for `Dual<Interval>` binds only a span of no width; the pair keeps the width through `AxisValue`; the driver's expression-off mode is gone. Every test, pin and bench that ran on it is disposed in PR 8496's body.
- Review: a single FULL review, then one delta read (APPROVE), then the orchestrator's reads of the main merges that followed.
- Residue filed here: `a-named-span-of-width-at-the-pair-binds-with-no-session-installed`.
