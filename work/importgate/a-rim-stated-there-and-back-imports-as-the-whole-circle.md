---
id: a-rim-stated-there-and-back-imports-as-the-whole-circle
kind: issue
title: A rim split in two arcs, one of them run back over the other, imports as the whole circle
status: closed
opened: 2026-12-27
closed: 2027-01-02
priority: P1
cost: M
---

Found by the review of PR 11743 (its note n1), on main as well as on that
branch. A wrong statement is let through and mended in silence, where the import
is to refuse a file that contradicts itself.

## The file

A rod, radius 1 and height 2, whose top rim is one circle split at a quarter
turn into the edges `#22` and `#23`. `#22` says `same_sense` `.F.`, so it runs
from `#16` back round three quarters of the circle to `#17`, and `#23` runs
forward over the same three quarters to `#16`. The top face's one loop is that
arc there and back, and bounds nothing.

```
#1=DIRECTION('',(0.,0.,1.));
#2=DIRECTION('',(1.,0.,0.));
#3=CARTESIAN_POINT('',(0.,0.,0.));
#4=CARTESIAN_POINT('',(0.,0.,2.));
#5=AXIS2_PLACEMENT_3D('',#3,#1,#2);
#6=AXIS2_PLACEMENT_3D('',#4,#1,#2);
#7=PLANE('',#5);
#8=PLANE('',#6);
#9=CYLINDRICAL_SURFACE('',#5,1.);
#10=CIRCLE('',#5,1.);
#11=CIRCLE('',#6,1.);
#12=CARTESIAN_POINT('',(1.,0.,0.));
#13=CARTESIAN_POINT('',(1.,0.,2.));
#14=CARTESIAN_POINT('',(0.,1.,2.));
#15=VERTEX_POINT('',#12);
#16=VERTEX_POINT('',#13);
#17=VERTEX_POINT('',#14);
#18=VECTOR('',#1,1.);
#19=LINE('',#12,#18);
#20=EDGE_CURVE('',#15,#15,#10,.T.);
#21=EDGE_CURVE('',#15,#16,#19,.T.);
#22=EDGE_CURVE('',#16,#17,#11,.F.);
#23=EDGE_CURVE('',#17,#16,#11,.T.);
#24=ORIENTED_EDGE('',*,*,#20,.T.);
#25=ORIENTED_EDGE('',*,*,#21,.T.);
#26=ORIENTED_EDGE('',*,*,#23,.F.);
#27=ORIENTED_EDGE('',*,*,#22,.F.);
#28=ORIENTED_EDGE('',*,*,#21,.F.);
#29=EDGE_LOOP('',(#24,#25,#26,#27,#28));
#30=ORIENTED_EDGE('',*,*,#22,.T.);
#31=ORIENTED_EDGE('',*,*,#23,.T.);
#32=EDGE_LOOP('',(#30,#31));
#33=ORIENTED_EDGE('',*,*,#20,.F.);
#34=EDGE_LOOP('',(#33));
#35=FACE_OUTER_BOUND('',#29,.T.);
#36=FACE_OUTER_BOUND('',#32,.T.);
#37=FACE_OUTER_BOUND('',#34,.T.);
#38=ADVANCED_FACE('',(#35),#9,.T.);
#39=ADVANCED_FACE('',(#36),#8,.T.);
#40=ADVANCED_FACE('',(#37),#7,.F.);
#41=CLOSED_SHELL('',(#38,#39,#40));
#42=MANIFOLD_SOLID_BREP('',#41);
#43=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT($,.METRE.));
#44=(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.));
#45=(NAMED_UNIT(*)SI_UNIT($,.STERADIAN.)SOLID_ANGLE_UNIT());
#46=UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-9),#43,'','');
#47=(GEOMETRIC_REPRESENTATION_CONTEXT(3)GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#46))GLOBAL_UNIT_ASSIGNED_CONTEXT((#43,#44,#45))REPRESENTATION_CONTEXT('',''));
#48=ADVANCED_BREP_SHAPE_REPRESENTATION('',(#42),#47);
```

At ε 1e-9 and 1e-6 (at `0dfb8071ac`) it imports as the whole rod: 3 faces, 3
edges, 2 vertices, volume 2π. With `#22` `.T.` it is that rod and imports the
same. Our own export of a rod gives the same with its rim split at 0.04, 0.25, 0.6
and 0.96 of a turn and the first arc's sense flipped; with the second arc's
flipped, or both, it refuses at the gate. A bored rod whose hole's rim is split
at 0.04 or 0.6 imports whole too, and at 0.25 and 0.96 refuses (`a ring that
turns the same way as the bound that would hold it`).

## Whether it can be read another way

No solid is what the file says. As stated, the top face has no area, and the
wall's loop runs up the seam, over an arc and back and down the seam, so
the wall is open at the top. The nearest solid is the rod, one flag away.

- The **vertices** agree with the rod: `#16` and `#17` are on the circle, and
  every arc between them is too.
- The **senses** contradict it: `#22`'s, against `#23`'s. Nothing else in the
  file says which of the two is wrong. Were it `#23`'s, the loop would run
  the whole circle the other way round, which the faces' senses contradict.

## The cause

The import ends with the join (`merge` in `crates/step-import/src/assemble.rs`),
and the join takes a vertex of two edges on one locus as no corner (`joinable`,
`crates/topo/src/boolean/edge_join.rs`). It reads that the two lie on one
regular curve there, and not that the one **goes on** from where the other
arrives: two arcs that leave the vertex the same way are joined as one that
passes through it. The joined edge is the whole circle, and the gate reads a
sound rod after it.

## Done when

The file above refuses, naming the edges that run over one another, and so does
the bored rod at every split; a rim split in two honest arcs still joins.
`joinable` asks which way each edge leaves the vertex, or the import reads the
loop before the join. Whether a door of the kernel can hand the join such a
vertex is to be looked at too.

## Closed

**The import reads each loop.** Two edges in a row that are on one curve and leave
the vertex between them the same way refuse as `StepImportError::EdgesRunBack`, which
names the loop and both edges (`there_and_back`, `crates/step-import/src/entities.rs`).
"On one curve" is one kind and equal values. Two records that state one circle with
opposite axes are not compared there, and refuse at the at-rest gate instead.

**The join asks it too** (`doubles_back`, `crates/topo/src/edge_join.rs`): two edges
that leave a vertex the same way are not joined, so the vertex stays.

**Who can hand the join such a vertex.** `Body::merge_coplanar_faces` is public, takes
a body that no gate has read, and ends with the join. The import was its one caller
with such a body. A boolean's operands have passed the at-rest gate, which refuses
this rim.

Held by `crates/step-import/tests/a_rim_stated_there_and_back_refuses.rs`, a rod and a
bored rod at each split and sense, and by
`an_arc_run_back_over_its_neighbour_joins_nothing` in `edge_join.rs`. With both arcs'
senses flipped the rim runs the other way round and not back, and the faces deny it.
