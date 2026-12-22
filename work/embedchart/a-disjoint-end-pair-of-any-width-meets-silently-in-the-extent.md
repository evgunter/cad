---
id: a-disjoint-end-pair-of-any-width-meets-silently-in-the-extent
kind: issue
title: A disjoint pair of end readings of any width is not met and is silent in the extent; PR 8266's detector for turn-shifted copies is gone
status: open
opened: 2026-12-05
priority: P3
cost: E
---


## Finding

From review A of PR 8306
(<https://github.com/evgunter/cad/pull/8306#issuecomment-7436126334>), by
inspection. After PR 8306, `Meet::Enclosed` does not meet a disjoint
pair of end readings, whatever the gap: the mover keeps its own end. The
PR's own row pins a pair a whole turn apart as accepted
(`crates/topo/src/clearance.rs:6537`, at merge `e4057bb32`).

On a periodic chart whose rows are all held lines, `extent_of` skips its
wrap guard, so a turn-shifted copy now reads silently as `Wraps`. That
costs a refusal, so it is not unsound. But PR 8266's loud meet was the
only detector for a turn-shifted copy, and it is gone.

## Suggested fix

Stay silent on a disjoint pair within some multiple of the body
tolerance (the trace's 1.5e-14 case). Be loud past that bound, and add a
row for an ε-sized disjoint pair under mutant M2 (the holder's end
taken), which review A found unpinned.
