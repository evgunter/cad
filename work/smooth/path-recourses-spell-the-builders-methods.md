---
id: path-recourses-spell-the-builders-methods
kind: issue
title: path refusals' recourses spell the builder's methods (.tangent(), line(len), Start.arrives_tangent()), which the viewer shows to an author who picks verbs
status: open
opened: 2026-12-10
priority: P2
cost: E
---


## Finding

(UX, from `adding-a-path-step-breaks-the-profile`.) The viewer shows
the kernel's path refusals verbatim on a profile's badge and in the
profile editor, and an author there picks verbs from a row's menu;
they never type a method. The junction-cusp refusal's recourse said
"author .cusp()" and now reads "declare a cusp (the `cusp` step)"
(`PathError::tell`'s `JunctionCusp` arm in `crates/profile/src/path.rs`),
which names the step every door spells its own way: `.cusp()` on the
builder, the `cusp` verb in a program and in the viewer's menu.

A sweep of the non-test prose of `crates/profile/src/path.rs` and
`crates/profile/src/fillet_recourse.rs` for builder calls finds the rest
of the class still spelling the builder:

- `path.rs` `PathError::tell`, `SeamArrivalOffDirection`:
  "(Start.arrives_tangent())" and "FILLET (.angle(theta).fillet(r).to(Start))".
- `path.rs` `PathError::tell`, `ContinuationTargetOffRay`: "author the
  direction (.turn(delta)/.angle(theta)) and use line_to".
- `path.rs` `PathError::tell`, `NoCornerForFillet` (`CarriersTangent`):
  "author the tangency: .tangent()".
- `path.rs` `PathError::tell`, `ArcLegOnBoundArrival`:
  ".angle(θ).to(p).tangent() in place of .at(p).angle(θ)".
- `fillet_recourse.rs` `FILLET_TURN_INBAND_RECOURSE` and
  `FILLET_ANCHOR_TURN_RECOURSE`: "construct the tangency (.tangent())".
- `fillet_recourse.rs` `JUNCTION_TURN_LEVER`: ".tangent()
  (.tangent().tangent_arc_to(p) for an arc), or line(len)".
- `fillet_recourse.rs` `SEAM_TURN_RECOURSE`: "Start.arrives_tangent()".

Blind spot: the sweep read the two files' string literals for a dotted
call or `line(len)`; prose elsewhere in the crate (the `program.rs`
lattice `Refused` sentences name verbs by identifier, which is
door-neutral) and editor-core's own recourse texts were not read.

Tests pin several of these spellings
(`crates/profile/tests/arc_onto.rs`, `arc_fillet.rs`,
`path_property.rs`, `junction_turn_lever.rs`), so a rewording moves
them with it. SMOOTH is retiring `tangent_arc_to` and `continue_to`,
which already changes what `JUNCTION_TURN_LEVER` can offer; naming
each step by what it is, with its step name in parentheses ("declare
the joint tangent (the `tangent` step)", "a `line` for a straight
continuation") rather than by one door's call, would serve the
builder, Python and the viewer alike.
