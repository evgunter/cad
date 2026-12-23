---
id: a-turned-circles-axis-and-a-turned-chains-line-are-compared-by-their-lifts-alone
kind: issue
title: A sphere's poses and a chain of line edges compare lifted directions alone, and a turned body's are never one value
status: open
opened: 2026-12-23
---

## Finding

`injective::one_line` (`crates/topo/src/injective.rs`) says two directions are one only where each lifts to a point. A direction a rigid motion turned lifts to a bracket, so it is not one line with anything, itself included. `planes_through` had this fault with the planes of a rim's arcs and now asks the circles the body stores (`on_one_plane`). Two readers still ask the lifts alone:

- **`pose_circles`** groups a sphere face's circles by axis, one pose each. A turned circle cut into two arcs would get two poses about one axis. That costs a second lifted boundary and a second try per cell; it decides nothing wrongly.
- **`planes_through`'s chain of line edges** on one line asks `one_line` for each edge against the first, and has no `stated_parallel` beside it as the arm for two parallel lines does. A turned chain would not be read as one line, so a pair along it would be refused or split.

Both are read off the code. No body has been traced to either.

## Fix

Ask what the body stores first, exactly: the circles' axes for the poses, `stated_parallel` for the chain. The chain's arm then holds an edge that is not on the first's stored line to the band, as it does today (`one_stored_line`).
