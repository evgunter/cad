---
id: a-rest-pair-on-a-carrier-that-crosses-itself-is-taken-for-a-touch
kind: issue
title: A Rest pair on a spline carrier that crosses itself is taken for a touch
status: closed
priority: P0
opened: 2026-12-26
closed: 2026-12-29
cost: M
---

Two faces on one carrier whose materials face opposite ways (a `Rest`
pair) are taken to touch and never to cross. That holds on a carrier that
does not cross itself. A spline carrier may, and then two parts of it can
pass through each other.

Two readers rest on it:

- `Exempt::NoCrossings` (`crates/topo/src/boolean/ops.rs`): where the
  crossing layer finds nothing, the section pass leaves out every pair of
  `rest_contacts` (`crates/topo/src/boolean/mod.rs`), so a crossing of
  those two faces is not looked for.
- the crossing layer's cover (`GluedPairs::cover`, same file): a face
  glued one carrier with another is certified on it.

It is so for a pair the glue door found to meet and for one it left
undecided, which is glued as if it met (`census::one_carrier::stand`).

**A pair of solids shows wrong bodies** (*The pose*, below, 2026-12-29).

**The pose to try.** Two solids whose walls are opposed parts of one net,
crossing in a closed curve inside both faces, with nothing else of the two
crossing. Such a net can come from a plain loft today: a bar that runs up,
over and back down, its inner walls passing through each other by 20 to
121 mm, finishes and passes tier 3. Cut it so that each piece holds one leg
and does not cross itself, and the two pieces' walls are parts of one net
that crosses itself. A pair with aligned materials is no `Rest` pair and is
not left out, so the pose has to be one whose walls are opposed.

**Cures to weigh**, each measured first for the unions that build today
and would refuse: a spline `Rest` pair is left out only where its faces are
shown apart, or the crossings of such a pair are read as any other spline
pair's.

## The pose (2026-12-29)

`two_opposed_parts_of_a_wall_that_crosses_itself_refuse_by_name`
(`crates/step-import/tests/a_wall_that_crosses_itself_is_no_touch.rs`). The bar
has its inner wall arched, so that its legs lean 13 mm into each other over one
closed patch. One operand is a leg. The other is a block less the other leg, so
that the two walls are opposed parts of one net. The leg lies in the block but
for a lens of 1.429e-3 m³ that comes out through the patch.

On main (`15acb48ae`), at 1e-6, 1e-9 and 1.37e-12, the glue reads the pair a
`Rest` of margin 0. In both orders the union is the block without the lens. At
1e-9 the common part is the whole leg, and the leg less the block is empty. Each
body passes tier 3.

## Mended (2026-12-29)

Two faces are glued on one spline surface only where the surface is shown to
pass through no point twice (`crates/topo/src/one_sheet.rs`), once for each
surface, at the glue door (`glue::keep_to_one_sheet`), and the operation refuses
otherwise (`PairRefusalSite::OneSheetUnshown`). Every later reader takes the
glue's word, so none of them asks. The pose refuses, in both orders, at the three
ε.

**Reading the crossing was weighed and would have answered no more.** A closed
crossing inside two spline faces has no cut-in, and two parts of one net have no
section reading, so it would have refused too, farther on.

**What it asks of the surface** is the whole net, whatever part of it the two
faces hold. So two parts of a net that crosses itself elsewhere refuse as well.
Every direction the proof reads along is one the net gives, so its answer does
not change with the pose but for rounding. A net that closes is shown across its
seam where its two sides are one place by the band. The refusal says which it
was (`SheetUnshown`): two parts come near, a side is a point, or the work ran
out.

**The other readers of the premise:**

- *The census at rest* reads one carrier by a door of its own. It refuses the
  poses with no contact on record. What a record would hide is
  `work/censusread/a-recorded-rest-on-a-spline-wall-is-excused-whole-though-the-wall-may-cross-itself.md`.
- *The splitter* reads no pair on one carrier.
- *The analytic kinds* are stored so that none crosses itself
  (`census::one_carrier::may_cross_itself`), a spindle torus included.
