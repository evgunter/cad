---
id: the-turn-bound-carries-the-stored-charts-normals-not-the-angle-about-the-edge
kind: issue
title: Between stations the turn bound carries the sign of the stored charts' normals, where every other reading of the class reads the angle about the edge
status: open
opened: 2026-12-23
priority: P3
cost: M
---

C7 (`crates/geom-brep/README.md`) says that every reading of an edge's class reads the angle between the directions in which the faces leave the edge, seen along its tangent. The turn bound (`WedgeWalk::covers`, `crates/geom-brep/src/edge_wedge.rs`) does not. It bounds how far the stored charts' normals turn, so the stations it carries from are read on those normals too (`FaceJet::stored_normal`). On a row whose copy ripples within ε over a short length the two differ, by the ripple's slope times the cotangent of the angle the wall's lines make with the edge.

**What it can and cannot get wrong.** It is asked only of a crease that every station already reads about the edge, so it gives no touching wall a crease: `the_turn_bound_reads_no_crease_off_a_ripple` holds that, with the row reader switched off. It can leave a crease unread that the angle about the edge would carry: where the stored sine reads the other sign or none, the bound carries nothing. Between two stations it proves the stored normals' sign and not the angle's; the two part there only by the slope of an offset that stays within ε, which C7 concedes as a distance.

**What would close it.** Bounding the turn of the wall that holds the edge exactly (`EdgeOnRow::held`): its normal is `C′ × D`, so its turn is bounded by the edge's curvature and by how far `D` turns along the row. Rows that the contact reader reaches do not need it: what is left is a spline row or an arc rim beside a curved analytic face, and a line or a spline edge whose face stores no certified image of it (`SideImage::derived`, `work/embedsmooth/a-face-that-stores-no-image-of-the-edge-has-its-smooth-join-unread.md`).
