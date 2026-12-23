---
id: the-chain-demo-detects-no-self-intersection
kind: issue
title: the chain demo detects no self-intersection: adjacent links interpenetrate at every non-zero draw and nothing refuses — the study needs the clearance engine or a boolean before it can say so
status: closed
opened: 2026-09-22
priority: P1
cost: H
refs: [SYM-14, symbolic-tier-and-clearance-engine]
branch: sym/chain-clearance
closed: 2026-12-10
---


## What

**Specifically requested by Ev, 2026-09-22 (P1), on #3073:** "the ultimate
goal of this feature is among other things to detect self-intersections,
so it should get filed as a follow-up (potentially a blocked one, if the
features to do this don't exist yet)".

SYM-14's chain (`demos/tour/src/chain.rs`) is four bars and five pins,
every one its own body, no boolean anywhere (the plate's convention: the
study is about where the pins ARE). Adjacent bars butt end to end at a
joint, so at any non-zero joint angle the two rectangles overlap in a
thin wedge on the inside of the bend (about half the bar height times
`tan θ`, ~40 µm at 3σ = 1.7°) and gap on the outside. Two separate
solids in the same place is just two solids: **nothing in the study
detects it, refuses on it, or counts it.** The sheet's 68/512 violations
are the tip pin's 1 mm true-position tolerance; the certifiable box's
wall (0.111 of the study) is the pin cylinder's transversality margin
going poisoned — neither has anything to do with the bars touching.

## What would say it

Two doors exist in the tree, neither reachable by this document today:

1. **The E7 clearance engine** (`crates/editor-core/src/clearance.rs`,
   CLEAR's): a clearance assertion between adjacent links (the
   `min_clearance` measure this row first named retired in PR 6292), asserted
   non-negative (or above a clearance), would make interpenetration a
   VIOLATION the advisory lane counts and the certified lane refuses or
   certifies. On the certified lane it is BLOCKED:
   `work/clear/symbolic-tier-and-clearance-engine` — the engine is
   written at `geom_core::Interval` concretely, `MinClearanceLane for
   Sym<T>` answers `None`, and `drive` refuses a document carrying a
   `min_clearance` measure up front (`SymbolicClearanceUnsupported`)
   when the tier is on, so the chain would lose the very lane that
   draws its certified enclosure. On the advisory lane (`f64` replay)
   whether the measure answers at all is unmeasured — it is the first
   thing this row's unit measures.
2. **A boolean union of the links**: interpenetration becomes the
   boolean's business — a union that succeeds says nothing, one that
   refuses says something, and neither is a clearance. The chain is
   planar extrudes, so the prismatic boolean reaches it; but the study
   would then be about the union's refusal class rather than about a
   measured clearance, and the certified lane's reach over a union of
   four bodies is unmeasured.

The alternative that needs no new door — build the links with clearance
so they cannot interfere at ±3σ by construction (rounded ends around
the pin, as a real chain link has) — answers Ev's question for THIS
chain and detects nothing; it is the document's fix, not the feature's,
and is not what this row asks for.

## Home

SYM, with SYM-14 (the demo is here); the certified half waits on CLEAR
(`symbolic-tier-and-clearance-engine`, P1 on CLEAR's slate) and this
row is parked there the day its advisory phase reports blocked too.
A unit from this row: Phase 1 measures the advisory lane's
`min_clearance` over adjacent links per replay (does the `f64` replay
answer it; what the 512 draws say about the interference wedge) and the
union door's refusal class; Phase 2 is the certified detection, which
is CLEAR's composition row first.

## Measured (2026-12-10)

The blocker named above is gone (CLEAR's
`symbolic-tier-and-clearance-engine` closed in PR 5928:
`MinClearanceLane` and `SymbolicClearanceUnsupported` are deleted, and
the clearance engine runs at `Sym<Interval>`). The measure retired in
PR 6292; a clearance is now an assertion,
`Node::clearance(a, b, ClearanceBounds::…)`. Measured on the study's
document at two and four links, one assertion per adjacent pair of
bars, written as a user writes it (release at opt-level 1, default ε):

| door | lane | nominal | the whole box (±3σ) / the 512 draws |
|---|---|---|---|
| `clearance(bar k, bar k+1) ≥ 0` | `f64` (`monte_carlo`) | — | 512/512 undecided: `NeedsCertifyingLane`, by design |
| same | `Interval` / `Sym<Interval>` (`assertion_at`) | refused `budget` (65 536 cell pairs) | refused `budget` |
| `≥ 1 µm`, `≥ 10 µm` | `f64` | — | 512/512 undecided |
| same | `Interval` / `Sym<Interval>` | **Violated** | **Violated** |
| the product's `⊔` census (`run_checks`) | `f64`, per draw | adjacent bars: contact rows, no overlap; besides them 10 interference findings, each pin inside the bars it joins and the tip pin inside its target (`tests/gallery.rs` pins the 10) | adjacent bars overlap at every joint in 512/512 draws (423 of the 1 536 bar-bar findings unlocalized, still overlaps); the pin findings stand at every draw |
| same | `Interval` | overlaps decided, all `Unlocalized` (no lane) | refused: the product does not finish |
| same | `Sym<Interval>` | see the ATREST row | refused (product) or nested-session panic |

**A clearance assertion is the wrong door for this chain.** E3 (as
amended by fork row 267) reads the distance between the two point
sets, and two bars butted end to end are at distance zero when they
touch and when they overlap. `≥ c > 0` is violated at nominal, where
nothing interpenetrates; `≥ 0` can never be decided at equality and
refuses on budget. The result is the same at either `c` and on either
lane, so it cannot tell a straight joint from a bent one.

**The door that says it is the `⊔` census**, which the design ratifies
for exactly this (DESIGN.md `[operations.operators]`: `⊔` "records a
touch and reports an overlap as an interference finding"). The chain's
product is already a `⊔` (`world::set_product`), so no new door is
needed and the chain's geometry is unchanged. The census tells contact
from overlap on the advisory lane. It has no reading on the certified
lane yet.

## Landed

- `chain::census` reads the product's census at one evaluation, with
  only the at-rest resident on. It returns the joints whose two bars
  overlap, the count of every other overlap (the pins), and the count
  of places the census could not look. A could-not-look finding names
  no pair, so a joint left out of the set is undecided while that
  count is non-zero. `chain::bent` is the shared "set the joints,
  evaluate" step that the cell and the test both use.
- `mcchain` runs the census on each replayed draw. It asserts that no
  two bars overlap at nominal. It asserts that every joint bent past
  `2·K·ε` of wedge depth, in a draw where the census looked
  everywhere, is reported overlapping. Each joint must be asserted at
  least once at the ε in force; by the cell's own estimate that is
  nearly all 1 536 joint draws at the default ε, a few hundred at
  1e-6, and all at 1e-12. The cell prints the whole census: the pin
  overlaps at nominal and per draw, the draws where it could not
  look, and the per-joint counts.
- `tests/chain.rs`, in the tour's slow set: a two-link fixture. At
  nominal and with only the base turned, no two bars overlap. With
  joint 2 at ±3σ, joint 2 overlaps. In every case the census looks
  everywhere.

## Filed

- ATREST `the-census-answers-no-interference-over-a-parameter-box`: the
  certified half, which nothing answers yet.
- COINCIDE `run-checks-inside-a-symbolic-session-nests-the-coincidence-doors-session`.
- SYM `the-advisory-lane-counts-no-interference`: `monte_carlo`
  carries no census, so the cell replays its draws to count.
