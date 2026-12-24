---
id: a-slot-subtracts-ssi-hull-sup-reads-a-millionth-wide-where-every-member-reads-zero
kind: issue
title: The slot across a sunk boss: its Subtract's ssi_hull_sup reads [0, 8e-6] over a box of half-width 1e-6 on its offset, where every member reads it zero
status: closed
opened: 2026-12-20
closed: 2026-12-24
priority: P2
cost: M
---


Filed by BOXFINISH from
`work/boxfinish/ordinary-documents-fail-a-node-at-a-box-a-millionth-wide-that-builds-at-no-width.md`
(its 2026-12-20 member reading), main `3cee88e99a`+.

**The case.** `emit_union_borders::a_slot_across_a_sunk_boss_divides_its_merged_wall_by_the_slot_walls`,
replayed at `Sym<Interval>` over a box of half-width `1e-6` on its first
continuous parameter (a placement's slide), ε 1e-9. In two of its
builds the `Subtract` fails `EdgeUndescribed` /
`DescriptionUncertified`, `AnalyticRung3(Stalled { Plane })`, on
`ssi_hull_sup` (`geom_brep::edge_nurbs`, `upper_bound`), margin read
`[0, 8.0e-6]`. Over the zero-width box the node builds.

**At the members.** Both builds replayed over point boxes `[m, m]` at
`m ∈ {±1e-6, ±5e-7, ±1e-8, ±1e-9, 0}`, with the shape report installed:
every `ssi_hull_sup` decision of every member build reads `NumericZero`
or `Symbolic`, `|margin| ≤ 6.3e-14`, and every node builds at every
member. The bound does not vary across the box. The box reads it eight
of its own widths off zero.

**What reads wide: not traced.** Limb 2's hull bound over a box seems
to carry the box's width at first order, as the turned disc of
`onehome/a-body-moved-by-a-boxed-turn-refuses-its-edges-and-pcurves-at-first-order-in-the-box`
does (its `1e-6°` row stalls on the same `ssi_hull_sup`). Here the box
is a slide, not a turn.

**Reproduce.** The instrument is on the never-merged branch
`boxfinish/ordinary-docs-at-a-millionth-probe` (`0846bcb305`):
`crates/editor-core/src/member_probe.rs`, hooked in `eval::evaluate`;
`probe/ordinary-docs-at-a-millionth/run2.sh` runs it and `table.py`
reads it. `table.txt` there is this measurement.

**Done when** the bound reads within the zero over a box whose members
all read it zero, or this row records why the bound must carry the
box's width.

## Closed (2026-12-24, PR 10346)

The bound was limb 2's identity over a free parameter, for a line against a
plane: one expression of the line's start and its slope, which froze, so the
bare number stood, as wide as the box moves the line in its own plane. A line
is now asked at its two ends (`crates/geom-brep/src/within_band.rs`,
`line_ends_lie`).

The case was replayed at half-width 1e-6 with the instrument above, ported to
PR 10346's tree, with the change and without. Without it, two of the four
builds fail at this `Subtract` with `[0, 8.0e-6]`, as filed. With it all four
build, and every end the lines are asked at is decided.
