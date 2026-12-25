---
id: a-sweeps-path-is-not-drawn-where-the-sweep-stands-it
kind: issue
title: viewer: a sweep's path is drawn flat on its own plane, and nothing shows it standing on the profile
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by driving the sweep tool as somebody new to it
(`doors/author-a-sweep`, 2026-12-24).

**What a person sees.** A path has no place of its own, so the picture
draws it as it draws a free profile: flat on `xy`, from where its numbers
put it. The sweep stands it on the profile's origin, square to the
profile, with its left along `heading`. So the body rises out of the
floor while its path lies on it, and nothing in the picture says that the
two are one curve. It costs most where the picture is all there is to go
by: with both picks held and nothing committed, and at a sweep that the
kernel refuses at a corner, where no body is drawn. Words say it today,
in the tool's prompt (`SWEEP_PICKS`, `crates/viewer/src/pane/create.rs`).

**The shape of a fix.** The revolve's axis is the pattern
(`sketch::revolve_axes`): a display aid drawn while the sweep, or a
profile or path that it reads, is selected, and in the tool while both
seats are held, on each drawing of the profile. What stands the path is
the kernel's rule (`path_legs`, `crates/editor-core/src/eval/wire.rs`),
which answers legs and no points, so the viewer must not write a second
one: the kernel has to answer the standing curve, and `path_legs` and the
drawing both read it.
