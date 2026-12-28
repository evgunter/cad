---
id: the-sphere-extent-scan-drops-a-refused-section-verdict-where-its-circle-reads-out
kind: issue
title: The sphere extent scan drops a section-pair refusal where its own circle read answers Out
status: open
opened: 2026-12-20
priority: P2
cost: M
---


## The finding

Found by the replay switch's delta review (PR 9610), at every scalar;
not that PR's defect.

`topo/src/boolean/ops.rs` `sphere_faces_apart` walks the section
certificate over a sphere face's pairs with `yf` (`walk_pairs`) and
collects each pair's refusal (`verdict.err()`). `sphere_extent_scan`, on
a plane `yf` the ball crosses (`NonzeroSign::Positive`), takes the first
of them as `held` and reads the section circle against the face
(`contfp`). Where that read answers `FaceContainment::Out` ("the circle
misses this face"), the scan goes on with `held` unread: a pair the
certificate refused is passed on the scan's own closed-form read, and
the refusal is dropped.

## Asks

Say whether the circle read's `Out` decides everything the refused
section pair asked (then the drop is sound and wants a sentence at the
site naming why), or carry `held` to the scan's result as its refusal
where it does not. A row with a sphere whose section pair refuses while
its circle misses the face.

## Read 2026-12-26 (nothing run)


Does the circle read's `Out` decide what the refused pair asked? Likely yes,
in `sphere_extent_scan` as it stands. The arm is reached only after
`ball_against_plane` answers `Positive` and `face_boundary_meets` answers false,
which clears the whole section circle of every boundary edge of `yf`. The
circle therefore lies wholly in or wholly out of `yf`, and `contfp` on one
witness decides which. The sphere's carrier meets `yf`'s plane in that circle
alone, so on `Out` no face on the sphere meets `yf`, whatever `held` refused.
That covers disjointness, which is all this scan asks of the pair.
Not checked: whether `face_boundary_meets` skipping a lone-vertex loop (its
`BoundaryMember::Edge` arm only) matters; `contfp` refuses an empty loop
(`extent_scan_refusal`).
Next step: the sentence at the `FaceContainment::Out` arm, and the row's test.
