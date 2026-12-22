---
id: a-face-read-as-a-plane-has-no-constructor
kind: issue
title: Read-off-geometry poses have Python constructors and no public Rust ones; a face read as a plane is spelled as its operand tree
status: open
opened: 2026-12-11
priority: P3
cost: E
---


## Finding

"This face, read as a plane" is the commonest plane a recipe reads (a
mirror's plane, a split's tool, a mate's head), and D10 says a face
reads as one. The Rust document surface has no constructor for it, so
an author outside the viewer writes the whole operand tree:

```rust
RoleRead::plain(Operand::Pose(Box::new(PoseDef::Plane {
    face: Operand::select(body, names),
})))
```

The constructors exist, on the other two surfaces:

- the viewer's `plane_of(face) -> Operand`
  (`crates/viewer/src/placement.rs` `fn plane_of`, ~:1889), whose doc
  names this use ("the plane a split or a mirror reads off a picked
  face"), but which is `pub(crate)`;
- Python's `PoseDef.plane(at, face)` (`crates/pncad-py/src/py/pose.rs`
  `fn plane`, ~:209), with `PoseDef.axis` and `PoseDef.point` beside it.

So this row is one instance of a family: the read-off-geometry poses
(`Plane`, `Axis`, `Point`) have Python constructors and no public Rust
ones. `PoseDef`'s one Rust constructor helper is `PoseDef::point_in`
(`crates/editor-core/src/pose.rs`), which is not of that family, and
`pncad::document::pose` re-exports the module as it is.

The sites that spell a face's plane by hand:

- `demos/tour/src/clevis.rs` `fn document` — the mirror plane, the
  foot's start cap (`RoleRead::plain`);
- `demos/tour/src/assembly.rs` `fn plane` (~:233) — a mate head's
  plane, wrapped as the scene's own helper;
- `crates/viewer/src/placement.rs` ~:412 (`ReadPose::Plane`'s arm of
  `fn def`) and ~:1890 (`plane_of`'s own body), and ~:4134 in that
  file's tests;
- `crates/viewer/src/session.rs` ~:4918 — the plane read through its
  normal (`RoleRead::through(.., PoseRole::Normal)`).

## What would close it

Public Rust constructors for the read-off-geometry poses, beside
`PoseDef::point_in` — `PoseDef::plane_of(face)` and its axis and point
siblings, matching Python's — that the two tour sites and the viewer
call. Whether the plane's should also take the flip (a face's plane
with its normal reversed, `PoseDef::Flip`) is the open half;
`work/coincide/a-face-read-as-a-plane-has-no-stated-sense.md` is the
row that decides which sense a face's plane carries.
