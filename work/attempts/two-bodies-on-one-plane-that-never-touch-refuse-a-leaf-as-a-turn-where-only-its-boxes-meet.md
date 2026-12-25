---
id: two-bodies-on-one-plane-that-never-touch-refuse-a-leaf-as-a-turn-where-only-its-boxes-meet
kind: issue
title: Two bodies on one plane that never touch: a wide leaf whose boxes meet is refused, and the refusal says that a face pair came to stand, though nothing turned
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10503
priority: P1
refs: [10503, a-face-the-other-operand-never-touches-is-moved-onto-its-plane-where-their-boxes-meet]
parent: the-booleans-pair-walk-leaves-its-route-on-the-record-so-a-decided-leaf-parts
---

Behind the pair walk's parting (PR 10503). A candidate that is decided
clear leaves no record now. This one is not decided clear: the glue door
asks whether two faces are on one carrier, and they are.

**Pose** (measured, ε 1e-9). The unit block, and a prism over the triangle
`(2.5,0.5), (2.5,2), (1,2)` slid along `x` by `1e-3 ± 5e-4`, both over `z` in
`[0,1]`. No member of the leaf has the two touching: the block's corner is
0.35 from the triangle's long side. The leaf's boxes meet and its witness's
do not. The leaf's glue door reads the two tops on one plane, the witness's
is never asked, and `bool_glue_pairs` names the pair `[0, 0]` in the leaf
alone. Union and subtract alike.

- On PR 10267 the leaf is refused as `Parted`, at the same query.
- On PR 10503 it is refused as a turn (`FlipCrossing`), naming the pair.
  Nothing turned, so **the reason that a user is given is wrong**.
- Splitting does not help: of `1e-3 ± 5e-3`, eight leaves are refused.

Two bodies side by side on one ground plane are ordinary, so this may be
common in assemblies and layouts. No corpus document was seen to do it.

**The cure is most likely the kernel's own**, the row
`a-face-the-other-operand-never-touches-is-moved-onto-its-plane-where-their-boxes-meet`:
a pair of faces read certainly apart is not glued, and is then clear here.
It moves bodies built at `f64`, which PR 10503 may not do.

**The same shape by reading, at two more searches.** `bool_section_pairs`
names a pair for a coincidence of its two carriers (coaxial, one radius),
also without asking whether the faces meet. And a vertex of an edge read off
one face, but standing on a vertex of the other body, is recorded under that
face (`reduce::vertex_on_curved_face_at`).

**Done** when both poses certify, and no leaf is refused by a turn that names
a pair whose faces are apart at every member.

- 2026-12-24 — **No leaf is refused at the glued pair with the glue door that
  asks whether the faces meet** (PR 10725, measured with PR 10503). `1e-3 ±
  5e-4` certifies in one leaf. Of `1e-3 ± 5e-3`, 7 of 16 leaves certify, on both
  sides of the slide at which the boxes part. **8 are still refused as a turn,
  at another reading**: `topo::SolidPointRead::OnPlane`, Positive to Negative,
  where a corner of the prism crosses the plane of a wall that it stands clear
  of. That sign does turn, and the body does not
  (`a-corner-crossing-a-side-faces-plane-away-from-the-face-refuses-the-leaf-that-holds-the-crossing`).
  One is left to the budget. Held by
  `two_bodies_that_never_touch_are_never_glued`. The
  other two searches named above were checked: `glue::touched` keeps a section
  pair's row only where the faces meet.

**Closed.** PR 10725 is in, and no leaf is refused at the glued pair. The
leaves still refused are at a sign that turns, and are the row
`a-corner-crossing-a-side-faces-plane-away-from-the-face-refuses-the-leaf-that-holds-the-crossing`'s.
