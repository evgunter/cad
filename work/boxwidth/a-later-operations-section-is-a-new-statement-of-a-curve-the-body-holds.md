---
id: a-later-operations-section-is-a-new-statement-of-a-curve-the-body-holds
kind: issue
title: A later operation states a section again that the body already holds, so its joins compare two curves
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Measured on the held section's branch, before PR 11972.

A boolean states each face pair's section once and holds it for the whole
operation (`boolean::section_table`, `[one-way.region]`), and every germ of the
pair rides it. The next operation states its sections anew. Where one of them
is a curve that the body already has as an edge, minted by an earlier
operation, the result holds two statements of one curve, and a join of the two
edges compares the curves by reading points of one on the other
(`geom::CarrierRead`) in place of knowing that they are one.

**The least document.** A rod of radius 1 along `z`, from 0 to 1. A slab under
it, `x` from −2 to 0.3 and `z` from −1 to 0, united with it: its top cuts the
rod's rim. A slab above it, `x` from −2.5 to 2.5 and `z` from 0 to 2, met
with the result, the new slab as the first operand. Both operations cut the
rod's wall by the plane `z = 0`. The same is seen where the second operation
unites a slab beside the first one, `x` from 0.1 to 2, again as the first
operand. Each reads 40 to 44 points on a carrier so, and 22 with the operands
the other way round, 20 to 22 of either being the germs' own feet; why the
order tells was not read.

**Counts**, joins that compare two statements, over 42 operations at `f64` on
such scenes and the same ones with the radius or the slabs' ends boxed, each
order of the operands:

| what an edge's germ rides | at `f64` | over boxes |
| --- | --- | --- |
| the edge's plane or the pair's wall (before) | 72 | 300 |
| the pair's held section (now) | 52 | 164 |
| the edge's own curve (tried) | 0 | 0 |

At `f64`, 44 of the 52 have the same numbers in both statements. Over a box
none of the 164 has.

**What riding the edge's own curve did there.** The chord restates the edge's
curve, so the statement goes from operation to operation with the edge and no
join has two. It is not the way: it is a choice of curve for each edge, where
`[one-way.region]` asks for one for the pair, and over ±1e-5 on the slabs'
ends it refused 14 of 16 second operations where the held section refused 12.

**What to build.** Not decided. The pair's section takes the statement of an
edge that the body already holds on both of its surfaces, chosen once for the
pair as the held section is.

**Done** when a join of an earlier operation's arc with a later one's, on one
face pair's section, reads no point of either.
