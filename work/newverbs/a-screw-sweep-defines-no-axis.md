---
id: a-screw-sweep-defines-no-axis
kind: issue
title: A screw sweep's node defines its body and not the axis it turned about, so nothing mates to a thread's axis by name
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-27
pr: 11897
branch: newverbs/screw-axis-output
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

## Closed

A sweep along a screw defines `body`, `axis` and `space`, as a revolve
does, and one along a path `body` and `space` (`Node::outputs`). The axis is
the written line lifted out of the section's plane, or for a section across
the axis the section's normal (`eval/wire/pose.rs`'s `turned_about`, which
serves the revolve too). `axis_of` answers it for a screw's walls, by the
arm that answers a revolve's bands. A read of a screw's sweep that means its
body now names it (`Operand::output(sweep, 0)`), as a read of a revolve does.
