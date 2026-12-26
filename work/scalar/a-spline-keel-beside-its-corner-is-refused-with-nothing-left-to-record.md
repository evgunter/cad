---
id: a-spline-keel-beside-its-corner-is-refused-with-nothing-left-to-record
kind: issue
title: A spline edge whose lowest point is some 19 µm past a corner on record is refused, and the census asks for no other record
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the poses of
`crates/sweep/tests/a_body_beside_its_corner_is_sound_with_the_corner_on_record.rs`,
which pins it (`a_spline_tube_stands_on_its_keel_near_its_end`).

A lofted tube rests on a slab at one point of its keel, a spline edge, just in
from the keel's end. With the end `0.6·√ε` from that point (19 µm at ε 1e-9)
and 0.1 ε over the slab, the census asks for the end's record alone and then
leaves two faces and the two solids undecided. The other ten poses, from the
end itself to `0.3·√ε`, are sound with that record. It is so at ε 1e-6, 1e-9
and 1.37e-12.

Before PR 11219 all eleven were sound with it, so this one is that PR's. The
effect is small: one pose of eleven, at the far end of the reach that the end
rule gives a corner (`crates/geom-brep/README.md` C5).

`rises` (`crates/topo/src/census/stands_on.rs`) lets a spline fall from its end
by one small allowance, and this keel falls by more. A conic edge asks
`census::point::touch_end` whose the touch is, which reads an edge of any kind
against a plane: whether it answers for a spline edge here has not been tried.
