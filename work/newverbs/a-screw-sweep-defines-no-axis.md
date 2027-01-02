---
id: a-screw-sweep-defines-no-axis
kind: issue
title: A screw sweep's node defines its body and not the axis it turned about, so nothing mates to a thread's axis by name
status: dispatched
opened: 2026-12-24
priority: P2
cost: E
---

A revolve defines two outputs, its body and the `axis` it turned about
(`Node::Revolve`'s ports in `crates/editor-core/src/node.rs`), so a pose or a mate reads
that axis by name and the coincidence walk knows two bands about it are
coaxial. A screw sweep (`SweepMotion::Screw`) defines its body alone. A
nut set on a rod restates the axis, and
`two-threads-on-one-axis-say-how-far-apart-they-are` would have to find it
in the walls.

A screw's axis is written in the section's own coordinates for `beside`
and `around`, and is the section's normal through a point for `across`.
All three are lines the document holds.

**Done when** a sweep along a screw defines its axis beside its body, in
every stance, `Operand.output` and a mate read it in Rust and Python, and
`coincide.rs`'s `axis_of` answers it for the screw's walls. A sweep along
a path has none, and is refused by name.
