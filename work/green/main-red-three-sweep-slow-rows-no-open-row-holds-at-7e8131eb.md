---
id: main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb
kind: issue
title: Main red (slow set) at 7e8131eb: three sweep rows no open row holds (a straddle answered with no crossing, the coplanar conic's containment, the near-node poses)
status: open
opened: 2026-12-02
priority: P2
cost: M
---


Found by GERM U4d's slow-set run (PR 8019, head `6231e533`, ε unset)
and each confirmed red on clean main at `7e8131eb` with the same
message (`cargo nextest run -p sweep --profile ci --ignore-default-filter
--test all -E 'test(=<name>)'`). The open rows that name these tests
state other failures, so each is filed here.

## What

1. `a_vertex_on_a_grazing_plane::the_boolean_reads_a_grazing_vertex_against_its_section`
   (`crates/sweep/tests/a_vertex_on_a_grazing_plane.rs`, line 396): at
   ψ 3°, δ +0.900ε the boolean refuses `ClassificationInvariant { what:
   "a line whose ends straddle a plane face's plane was answered with no
   crossing strictly inside it and no window" }`, the planar lane's
   straddle guard (`crates/topo/src/boolean/reduce.rs`, the
   `SpanVerdict::NoInterior | …` arm after `span_verdict`). Both ends read
   past the band on opposite sides while `cross` answers no inside
   crossing; a root joined to an end by the end rule's run (SPLICE PR
   7920) is one way that happens, not yet confirmed as this one.
2. `germ_coplanar_conic::every_op_refuses_or_answers_its_closed_form`
   (`crates/sweep/tests/germ_coplanar_conic.rs`, line 328): "outer
   equator arc in the box top": `point_in_solid` at `(0, ±0.2, 2.5)`
   answers `Ok(Out)` against the closed form, for `A ∪ B`, `A ∩ B` and
   `A ∖ B`.
3. `bisector_nodes::the_near_node_poses_at_the_witness_band`
   (`crates/sweep/tests/bisector_nodes.rs`, line 1255): pinned to stop on
   `RebasedCarrier … TransversalityArm … dihedral_arm_wedge` at A's cap
   δ = 1e-8, direct (B, A), ∪; it now stops on `Join(BooleanJoin(Euler(
   DescriptionUncertified { edge: Minted, … TransversalityArm …
   dihedral_arm_wedge })))`, margin `1e-8` in band. The closed
   `main-red-the-near-node-poses-at-the-witness-band-again` was this row
   before.

Signed: (GERM U4d implementer)

## 2026-12-10 — item 3's current stop (TANG U2d, PR 8825)

`bisector_nodes::the_near_node_poses_at_the_witness_band` now stops
earlier: at A's cap δ = 1e-8, direct (A, B), ∪, "the rim's placement in
band", got `ResultInvalid { findings: NotFinished { findings:
[TiedVertexUnread { …, cause: Narrow(Zero) }, …] } }`. The same on main
`6ca4d76d3` (measured by TANG U2d) and `fee3fe683` (the TANG
orchestrator's delta check), and on PR 8825's heads, whose change (the
node pass) mints no node in that cell. PR 8825's hosted gate at
`9001e6746` is red on it.

## 2026-12-10 — item 2 held by INSIDE (`inside/coplanar-conic-out`)

Item 2 (`germ_coplanar_conic::every_op_refuses_or_answers_its_closed_form`)
is held by INSIDE's
`main-red-the-coplanar-conic-row-pins-two-witnesses-outside-the-donut-as-inside`
and closed by the PR on branch `inside/coplanar-conic-out`. The row was
the wrong party: `(0, ±0.2, 2.5)` lie outside the donut
(`(ρ − 2)² + y² = 0.29 > r² = 0.25`), so the `Out` reads are right. The
row's memberships are now read from closed-form predicates, checked
against the operands. Reproduced on main `fb1154b5c`; passes on the
branch.


**2026-12-14 (PR 9159).** Under the arc-held section the grazing split's
pads clear at the default ε (`work/quad/two-volume-pads-pass-their-ceilings-at-the-default-eps`).
So `sweep::a_vertex_on_a_grazing_plane::the_split_reads_a_grazing_vertex_against_its_section`
now stops first, at the default ε and at 1e-6, on this item's ψ 3° straddle
(`φ 0.9 ψ 3° δ +0.900ε: refused: 2 section ends found no partner`). Both
trees refuse there alike, the base of that PR included, and the row pins
that stop.

**2026-12-15 (PR 9333).** With the split's pad ceiling
gone, `the_split_reads_a_grazing_vertex_against_its_section` stops at
1e-12 too on this item's ψ 3° `+0.900ε` straddle, with the same text.
The row's pin now holds it at 1e-12, 1e-9 and 1e-6.
Item 1, `the_boolean_reads_a_grazing_vertex_against_its_section`, is red
on main at 1e-12, 1e-9 and 1e-6 with the text above (origin/main
`78dbf2472c`). It turned the slow-set gate of PR 9333 red, which edits
the file. It is now held by `test_utils::pinned_red::row` at those three
ε, pinned to that text and citing this item. Unwrap it when the
straddle is fixed.

**2026-12-17 (SECTCONE, `sectcone/judge-7354-moves`).** Item 3's arm
refusal is judged right and accepted by the row: at A's cap δ = 1e-8 the
cap's plane cuts a `2δ` chord on the other wall, whose faces cross square
(`dihedral::at_wedge` read sin θ = 1.0, arm 9.9999999e-9), so the
certification's arm gate refusing the mint in band is the band-edge
reading, not a tangency. The row's pin now holds the current stop,
`TiedVertexUnread … Narrow(Zero)` at direct (A, B), ∪, and cites this
item. Behind that stop the row is red further on main (probe run
49994567432, the pin lifted, default ε): at δ = 1e-6, far outside the
band, a single cap's ∪ and several ∖ cells refuse `ResultInvalid
TiedVertexUnread Narrow(Zero)` where the row requires them to build, and
every both-caps cell refuses `ClassificationInvariant { "odd number of
surviving crossing records at a vertex pair" }`. The whole row passed at
`5ea1ac0a70` (run 45312853278), so these cells moved after it; at
`4a94f7109b` the row stopped at δ = 1e-8 before reaching them, so whether
PR 7354 or a later merge moved them is not bisected.
