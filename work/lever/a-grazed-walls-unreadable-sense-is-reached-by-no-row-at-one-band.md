---
id: a-grazed-walls-unreadable-sense-is-reached-by-no-row-at-one-band
kind: issue
title: split: wall_graze's escalation of a grazed wall's unreadable sense is reached by no row at one band, and no fixture shows a production path to it
status: closed
opened: 2026-12-05
priority: P3
cost: M
closed: 2026-12-23
---


Filed by PR 8242's second fix pass (ONEROUND, `oneround/verdict-use`), from its delta review.

## What

`splitting/rules.rs` `wall_graze` reads a grazed wall's material side (`Graze::material_side`, the sense `ParallelNormal::sense` reads through the nonzero gate) and escalates where it does not read: `map_err(|diag| refuse(SectorReading::Escalated(diag)))`. Since PR 8242 no row reaches that arm. With it replaced by `unreachable!`, or with the escalation reported as `GrazeAgainstNeighbours`, topo's whole `ci` profile is green. Before PR 8242, one case of `a_grazed_walls_reading_refuses_by_how_it_stands` reached it. That case read a cube corner's wall at a band of 1.1 and 1.3 against a star walked at the witness band (two bands), and handed a plane face as a grazed wall, which rule (a) mints only for a curved wall or an apex ruling. PR 8242's split mint (`SectorReach::of(body, star, k, band)`) takes the star and the band apart and does not hold them to one band; the test helper walks its star at the band it reads at, and at that coarse band the cube's star does not walk. `a_plane_face_too_short_to_read_its_sense_escalates_its_zero` pins rule (a)'s own sense arm (`goes_with_its_material`), which a plane face lying in the plane refuses through before any reading reaches `wall_graze`.

## What reaching it takes

A `Grazed` reading's sense escalates only where its arm `r` passes the arm gate (`r > Kε`, `enters_material_arm`). At the same time the sine `sin θ · r` must be decided zero (parallel), and `cos θ · r` must land inside the band. Together these put `r` between `Kε` and about `√(1 + K²)·ε`. In other words, the bound or face the reading is levered at reaches only just past the escalation threshold. A cone apex's ruling (`Graze::Ruling`, levered at the ruling's reach) is the plausible site: rule (a) reads no bend there before minting the graze.

The one fixture with a short apex ruling is `stepped_cone_sector` (`parallel_face_rows.rs`), whose ruling is 1 long. Walked at the bands that put 1 in that window (zero 0.2 to 0.8, escalation 0.9 to 0.995), its star refuses at the walk. The cone's `Straight` rung reads 0.707, inside each band. So no fixture shows the arm reached, and the derivation does not show it unreachable: a body whose short ruling's neighbours all read past the band is not ruled out.

## The fix

Either a row through `apply_rule_a` and `wall_graze` on a body whose star walks at a band that leaves one ruling's sense unread, or a derivation that a walked star leaves no such ruling. In the second case the arm becomes `unreachable!`, with the reason in the type where it can carry it (a `Graze` minted with its sense read, if rule (b)'s readers of it move nothing).

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

Closed 2026-12-23: `wall_graze`, `Graze` and the sense it read are gone. The
split reads no wall by its tangent plane (`crates/topo/README.md`,
`[topo.split-face]`), so there is no arm left to reach.
