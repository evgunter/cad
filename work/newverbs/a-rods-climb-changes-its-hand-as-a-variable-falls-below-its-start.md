---
id: a-rods-climb-changes-its-hand-as-a-variable-falls-below-its-start
kind: issue
title: A rod's climb changes its hand as a variable falls below its outline's start, and nothing says so
status: open
opened: 2027-01-02
priority: P3
cost: E
---

The climb of a rod whose outline runs from `a` to `p` is written `p - a`
(`crates/viewer/src/climb.rs`, `written_rise`), and a climb's sign is the
screw's hand. Where `p` falls below `a` the outline runs down its axis, the
climb is negative, and the rod builds again, left-handed. Nothing in the
Properties or the picture's words says that it changed.

Either the climb's hand is a choice of its own beside its size, or
the change is said where a recompute turns a screw over.

P3: it takes an outline written by a variable that crosses its start.
