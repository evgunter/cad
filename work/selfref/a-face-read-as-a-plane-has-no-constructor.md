---
id: a-face-read-as-a-plane-has-no-constructor
kind: issue
title: A face read as a plane has no constructor: each author spells Operand::Pose(Box::new(PoseDef::Plane { face })) by hand
status: open
opened: 2026-12-11
priority: P3
cost: E
---


## Finding

"This face, read as a plane" is the commonest plane a recipe reads (a
mirror's plane, a split's tool, a mate's head), and D10 says a face
reads as one. The document has no constructor for it: an author writes
the whole operand tree,

```rust
RoleRead::plain(Operand::Pose(Box::new(PoseDef::Plane {
    face: Operand::select(body, names),
})))
```

`PoseDef`'s only constructor helper is `PoseDef::point_in`
(`crates/editor-core/src/pose.rs`), and `pncad::document::pose`
re-exports the module as it is.

The tour now spells it at two sites, each its own way:
`demos/tour/src/clevis.rs` `fn document` (the mirror plane, the foot's
start cap) and `demos/tour/src/assembly.rs` `fn plane` (a mate head's
plane, wrapped as a local helper). The viewer spells it at three sites
of its own (`crates/viewer/src/placement.rs`, the `ReadPose::Plane` arm
and two more; `crates/viewer/src/session.rs`, a split's projected
plane), and editor-core's test support another (`crates/editor-core/src/test_support.rs` `fn plane_on`,
which also picks the face by its normal).

## What would close it

A constructor beside `PoseDef::point_in` — `PoseDef::plane_of(face)`
or a `RoleRead` one returning the plain read — that the two tour sites
and the viewer call. Whether it should also take the flip (a face's
plane with its normal reversed, `PoseDef::Flip`) is the open half;
`work/coincide/a-face-read-as-a-plane-has-no-stated-sense.md` is the
row that decides which sense a face's plane carries.
