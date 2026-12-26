---
id: shell-rekey-and-scope-walks-read-a-loop-by-an-unproven-cycle-walk
kind: issue
title: shell's loop re-key, offset_together's scope and replace_face's boundary take a loop's edges from a next walk no plan proves claims the loop
status: closed
opened: 2026-10-04
closed: 2026-12-24
priority: P4
cost: E
---


## What

Found by the receipt of TOPO's row-walk unit (PR 4016), which routed
the pcurve rows walk and the Euler site-row walks through
`Body::loop_cycle_of` (`crates/topo/src/body.rs`). That walk refuses a
member that does not claim the loop, so a torn `next` cannot hand
another loop's half-edges to a reader. Three of this program's
readers take a loop's edges from `Body::loop_cycle` with no
`parent_loop` proof. Each decides a write on a staged clone of an
operand that no entry gate validates:

- `shell::loop_rekeyed` (`crates/topo/src/shell.rs:2344`, the walk
  at `:2360`): the walked
  edges' specs go to `Body::kfmrh_describing` (the rim glue) and to
  `Body::set_face_surfaces_describing`.
- `offset_together::Scope::walk`
  (`crates/topo/src/offset_together.rs:807`, the walk at `:822`): the
  walked starts and edges
  decide which vertices `offset_planes_together` moves and which
  edges it re-describes (reached from `shell` too).
- `replace_face::boundary_edges_into`
  (`crates/topo/src/replace_face.rs:1635`, the walk at `:1645`):
  `group_boundary` decides which
  edges get re-derived curves.

A diverted walk re-describes or moves another face's records. Each
door's closing tier check (`validate_geometric` in `shell`,
`validate_closed` in `offset_together` and `replace_face`) refuses
most such results after the fact, so the expected outcome is a
refusal that names the result rather than the torn input. Not
measured.

## The shape to give

`Body::loop_cycle_of(first, loop)` in place of `loop_cycle(first)` at
the three sites, refusing each door's corrupt-input variant where it
answers `None`.

- 2026-11-02 — moved from SHELF to SHELL by `git mv` when SHELF merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SHELF had fallen far under it).

## Closed (2026-12-24, tracker clean-up): fixed

`offset_together`'s `Scope::walk` reads a face's boundary through
`linked_face(..).boundary()`, and `replace_face::group_boundary` through
`proven_face(face).half_edges()`; a miss in either panics naming the
record. `boundary_edges_into` is gone. The one `loop_walk(..).closed(..)`
left, in `shell::loop_rekeyed`, walks a loop that an Euler door has just
returned.
