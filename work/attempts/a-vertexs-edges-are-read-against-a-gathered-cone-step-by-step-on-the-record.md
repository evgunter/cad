---
id: a-vertexs-edges-are-read-against-a-gathered-cone-step-by-step-on-the-record
kind: issue
title: Where a vertex's edge or a flank's bound lies against the other solid's cone is on the record step by step, so a leaf parts from its witness
status: open
opened: 2026-12-24
priority: P1
cost: M
---

`link::Cone::reads_tied` reads where a direction lies against the other
solid's material at a shared vertex or along a shared line. A Boolean asks
it in two places: `vtxfac::cone_classes`, the class of each edge of a shared
vertex, and `recl::resolve_edge_edge`, each flank's bound. It tries parity
arcs to one reference after another until one reads, and each of its steps
(`LinkRead::Plane`, `Wedge`, `Ahead`, `Arc`, `ArcReach`) was a verdict of the
node. A leaf that answers by another reference than its witness then parts
from it, with one answer in both records.

## Measured

Off `attempts/pair-walk` (95f4a40c05), whose cure takes away the parting that
most of these documents meet first, with the draw of its review
(`review_10503_members.rs`: two or three prisms and rods on a lattice, one
corner coordinate moved by the box, six leaves at the most). 360 documents,
352 of them read.

| Where the leaf first parts | Documents |
|---|---|
| `LinkRead::Wedge` at the witness, `LinkRead::Arc` at the leaf | 21 |
| a face's boundary pass in `solid_contain` (`PolygonBoundary` or `OnPlane`, against `PolygonSegment`) | 5 |
| elsewhere (`FarShortOfATurn`, `ChartIncidence`) | 2 |

**One of the 28 is a real turn by its bodies**: in 2:16 every member sampled
of the leaf builds another body than the witness. In the other 27 none does.

**The pose** is 1:1 of that draw, a union. The leaf's cone reads every
sector's plane as the witness does. The crossing of its first reference's arc
is then placed at `z / (z + o)` along the arc, `o` the far end's offset off
the plane. `o` is proved positive over the box, but its enclosure holds zero,
so the quotient is unbounded, the crossing is left unplaced on no margin, and
the next reference answers.

**Three more poses, from PR 10503's lane**, which closed its own row in favour
of this one. In `crates/editor-core/tests/review_10503_members.rs` on
`attempts/pair-walk` (`f0b9040738`), each with
`REVIEW_PARTED=1 REVIEW_DRAWS=1`:

| Pose | Operation |
|---|---|
| `REVIEW_SEED=3 REVIEW_FROM=17` | subtract |
| `REVIEW_SEED=2 REVIEW_FROM=16` | union |
| `REVIEW_SEED=4 REVIEW_FROM=18` | intersect |

The first two are in the table above, as 3:17 and 2:16. The third is outside
the seeds drawn there, and has not been run with this cure.

## The cure

The whole reading is one question of the reader door
(`LinkRead::Material`). Its answer says which sheet a direction on the
boundary lies on, since the flank's reader goes on by it. Two things go with
it:

- **Which reference answers changes no answer** is what the record of a cone
  at one vertex now rests on, where a parting used to stand in for it. It is
  argued at `Cone::reads_tied`, and `boolean::cone_fuzz` holds every
  reference of each drawn cone against its exact oracle. A cone gathered of
  several vertices keeps its steps on the record (`Cone::of_several`): the
  solids of a `⊔` may share material by any depth.
- **A question that no reference answers always leaves an escalation**, on a
  margin or on none. Ten of the 18 documents looked at one by one hold a leaf
  where `cone_classes` reads nothing and the build goes on with the vertex
  unread. With nothing on the record such a leaf parts, which is final. It is
  now split. `k_stats::unanswered` would not do: it is a verdict, so a leaf
  and a witness that both left it would certify over a member that reads.

**What the first rests on**: that no two corners of one solid share material
past the band. The rule is `[topology.tiers]`'s, and the gate does not ask it
yet (`the-at-rest-gate-certifies-embedding`). Corners within the band read one
class by every reference since a tied sheet is read at the corner's reach
(`a-long-edge-over-a-tied-seam-is-named-by-a-wedge-that-no-solid-holds`).
Before that, a probe much longer than the corner read past them.

## On main after that cure (2026-12-25)

The same draw, and 4:18 with it, on the merge of main at `b89823fbc09`:

| | Without this | With it |
|---|---|---|
| the 28 documents above and 4:18: certified leaves | 20 | 44 |
| their parted leaves | 39 | 3 |
| 257 documents of the draw: certified leaves | 274 | 293 |
| leaves of these parted at this reading | 22 | 0 |

No leaf parted at a cone of several vertices, so keeping its steps cost
nothing here.

## Left out

- The census reads links of real points by the same cone
  (`Cone::reads_over`, `Cone::winds`, `Cone::closes`), step by step on the
  record. No document drawn parted there.
- The boundary pass of `solid_contain` has a row of its own.
