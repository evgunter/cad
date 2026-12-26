---
id: non-manifold-result-calls-a-buildable-solid-permanently-unrepresentable
kind: issue
title: NonManifoldResult calls a solid with a manifold form permanently unrepresentable; after Ev's D1 ruling on PR 4795 it is a construction gap
status: open
opened: 2026-10-19
priority: P3
cost: M
---


## What

Ev's ruling on `[ev]` PR 4795 (2026-10-19) narrowed D1's
representability boundary. A single edge with more than two faces, or a
wedge fan sharing one entity, "assembles faces into something that is
not a solid". The clause "'Non-manifold' means non-representable" is
gone, and so is the principles line "Non-manifold boolean results are
typed errors". Ev's reason: "you can't use them to get a non-solid from
solids". The material-decides-the-edges sentence ratified on the same
PR gives every line or point where more than two sheets meet one edge
per creased material wedge and one vertex per piece of material.

`BooleanError::NonManifoldResult` (`crates/topo/src/boolean/mod.rs`
~2908–2925, `insert::reconcile_shared` at `insert.rs` ~1092) still
claims the old boundary:
- **Its doc** reads "That shared-entity wedge fan is unrepresentable
  (…"Representability boundary"), so this refusal is permanent at any
  tolerance".
- **Its `Display`** (~4481) reads "no boundary representation can hold
  that, at any tolerance".

The union of two pinches whose lines overlap is a solid. By the
ratified sentence it has a manifold form: coincident edges, and one
vertex per piece of material at the point. The refusal is therefore a
construction gap: the door does not yet build that form. It is not a
shape that cannot exist.

## Owed

- Rewrite the variant's doc and its `Display` as a kernel limitation
  that has not been built yet, ending in D4 ¶1(i)'s last resort. Keep
  the lever if it is still truthful ("meeting end to end at a point
  builds"), and drop "at any tolerance" and "no boundary representation".
- Check `union_flush_onto_edge_contact.rs` and any pin that asserts the
  old text or the word "permanent".
- Building the manifold form, i.e. the vertex split at the point, is a
  separate unit. File it when this lands.

## Slate triage (2026-10-26, CLEAVE)

- Re-banded P2 → P3: the refusal calls a construction gap permanent after Ev's PR 4795 ruling: library usability: the refusal names the wrong cause, recourse or payload, P3 by `work/README.md` Priority.
- Moved to HONEWORD (`work/honeword/`) by `git mv`, id and body unchanged: whose charter is split and boolean refusal text, payloads and endings. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

Moved from HONEWORD to CLEAVETAIL on 2026-11-20, by `git mv`, when HONEWORD merged into CLEAVETAIL: HONEWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CLEAVETAIL carries.

## Merged from two-crossing-pairs-sharing-both-vertices-refuse-non-manifold-result

Found by designer C on fork `shared-vertex-pairing` (2026-11-11), reading the code; not measured.

`crates/topo/src/boolean/insert.rs` refuses `NonManifoldResult` when two crossing vertex pairs share both their vertices. Its doc reasons from a single result vertex. Since `zip::split_cones` (a pinch is one vertex per cone, Ev on PR 4057), the result's vertices are read per cone downstream, so that premise may no longer hold. Under the fork's first ruling (pairing along the lead vertex's In arcs, since withdrawn; the row's `## Decided, revised` on `shared-vertex-crossings-that-tie-or-interleave-are-unprobed` replaced it with the kept-side start and a joint choice of starts at a shared vertex), C read this as the one place where pairs' runs could nest across pairs. Under the revised rule it is still the one place two pairs' runs share both vertices. `four_pairs_battery` does not reach it.

**Done when** a witness reaches it, and the refusal is either shown honest or retired with the shape built and pinned.

## 2026-12-26: a scene that reaches it

From the review of PR 11305, on its head and not on main, ε 1e-9. A block, two
posts, a slab and a bar refuse `NonManifoldResult` (one vertex of the first
operand, two of the second) in the union orders `[1, 2, 3, 4, 0]` and
`[3, 2, 4, 1, 0]`, the block joined last. Every piece but the bar has a corner
at the origin. Outlines are (x, y, bulge of the side that starts there); `z` last:

- 0, block: (-1.6, -2, 0), (1.4, -2, 0), (1.4, 0, 0), (0, 0, 0), (-1.6, 0, 0); 0 to 1; less, through its whole height, (0, 0, 0), (-0.37767722005004545, -0.13201952895871868, 0), (-0.022736301486054593, -0.39943998193213914, -0.3)
- 1, post: (0, 0, 0.3), (0.12870108494521287, -0.5551702850174964, 0.2), (0.29128700964793586, -0.48982639030869546, -0.3); 1 to 1.4
- 2, post: (0, 0, 0), (0.29528452648757325, -0.2097727560814355, 0.2), (0.3608337122598605, -0.03156885924071307, 0); 1 to 1.4
- 3, slab: (0, 0, 0.15), (-0.9, 0, 0), (-0.45, -0.7794228634059945, 0.3); 1 to 1.2
- 4, bar: (-1.2478890076489824, -1.2850565584573883, 0), (-0.34079243354687916, -0.2617330897502829, 0), (-0.46501441824891465, -0.15161997283550627, 0), (-1.3721109923510177, -1.1749434415426117, 0); 0.47 to 1.63

Which site raises it, and whether the solid has a manifold form, was not read.
