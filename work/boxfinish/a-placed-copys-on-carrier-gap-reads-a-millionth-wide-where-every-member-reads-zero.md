---
id: a-placed-copys-on-carrier-gap-reads-a-millionth-wide-where-every-member-reads-zero
kind: issue
title: A placed copy's on-carrier gap reads [0, k·1e-6] over a box of half-width 1e-6 on its offset, where every member of the box reads it zero
status: closed
opened: 2026-12-20
closed: 2026-12-23
priority: P2
cost: M
parent: a-closed-foots-zero-reach-enters-its-gap-as-an-unknown
---


Filed by BOXFINISH from
`work/boxfinish/ordinary-documents-fail-a-node-at-a-box-a-millionth-wide-that-builds-at-no-width.md`
(its 2026-12-20 member reading), main `3cee88e99a`+.

**The case.** Three ordinary documents, each replayed at
`Sym<Interval>` over a box of half-width `1e-6` on its first continuous
parameter (a placement's slide), ε 1e-9: the die's composed selection
(`lib_sel1_geoselect::the_geometric_selector_materializes_the_authored_die_composed_selection`,
its `Subtract`), two builds of
`emit_boolean_vertex_keys::a_covered_pair_is_named_alike_in_both_orders`
(a `Union` and an `Intersect`, `Naming(HoldingsUnread … Meeting …)`),
and six builds of
`emit_shared_rim_several::a_member_inside_two_others_is_in_their_rims_set`
(a `Union` each, `Naming(HoldingsUnread … Meeting …)`). Each fails its
node on `curve_carrier_gap` (`geom::curves::on_carrier`,
`Foot::gap_reading`), with the margin read `[0, k·1e-6]`, `k` from 2 to
11. The same build over the zero-width box builds the node.

**At the members.** The same builds replayed over point boxes `[m, m]`
at `m ∈ {±1e-6, ±5e-7, ±1e-8, ±1e-9, 0}`, with the shape report
installed: every `curve_carrier_gap` decision of every member build
reads `NumericZero`, `|margin| ≤ 2.8e-14`, and every node builds at
every member. The gap does not vary across the box: it is zero
throughout, on either side of the nominal and at it. The box reads it
up to eleven of its own widths off zero, so no bisection of the
offset settles it until a leaf is about `1e-10` wide.

| document | node | wide margin | members (max `|margin|`) |
|---|---|---|---|
| die (2 builds) | `Subtract` | `[0, 5.66e-6]` | ≤ 4.4e-15 |
| vertex keys | `Union` | `[0, 4.0e-6]` | ≤ 1.9e-14 |
| vertex keys | `Intersect` | `[0, 2.0e-6]` | ≤ 4.7e-15 |
| shared rim (6 builds) | `Union` | `[0, 1.1e-5]`, one `[0, 4.67e-6]` | ≤ 2.8e-14 |

**What reads wide: not traced.** At a point the decision is
`NumericZero`, not `Symbolic`: the identity test does not see the gap's
zero even at a member, so the loss sits before the gap's own form, not
in the read door's reading of it. The gap is the point's distance from
its foot. A point and a foot that each carry the offset, enclosed
apart, read a distance of `[0, c·w]` for a gap that is identically
zero, which is the shape measured here. The polish compounding a
box's width into the foot's `t` (`onecopy/an-interval-foot-seeded-far-from-the-point-escalates-on-a-clear-carrier`,
closed) is the nearest known cause, and may not be this one.

**Reproduce.** The instrument is on the never-merged branch
`boxfinish/ordinary-docs-at-a-millionth-probe` (`0846bcb305`):
`crates/editor-core/src/member_probe.rs`, hooked in `eval::evaluate`;
`probe/ordinary-docs-at-a-millionth/run2.sh` runs it and `table.py`
reads it. `table.txt` there is this measurement.

**Done when** the gap reads within the zero over a box whose members
all read it zero, or this row records why the reading cannot keep
what the point and its foot share.

## Closed

A closed foot's reach of zero entered its gap as an unknown number, so the
gap's zero was not proved and its interval was read
(`a-closed-foots-zero-reach-enters-its-gap-as-an-unknown`). Read alone,
the gap is proved zero, and the eight gap stops of the vertex-key and
shared-rim documents build at ±1e-6. The die's `Subtract` goes on to stop
at `section_site_foot_along`, the same zero reach at another reading,
which that unit's second PR clears.

A build is not a certificate: the flush pair's `Union` still leaves
`curve_pair_meet_same` undecided, the distance between two points the
reading chose, which moves with the slide.
