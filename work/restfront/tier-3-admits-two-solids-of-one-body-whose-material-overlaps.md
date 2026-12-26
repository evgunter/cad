---
id: tier-3-admits-two-solids-of-one-body-whose-material-overlaps
kind: issue
title: Tier 3 admits two solids of one body whose material overlaps; only tier 3' census refuses it
status: closed
opened: 2026-10-03
priority: P1
cost: M
closed: 2026-12-21
---

Filed by FUSE's PR 3891 (the piece rule's sort), from its dual
review's NOTE-2.

Under Ev's ruling (PR 3901, `docs/DESIGN.md` "A solid is one piece of
material") the pieces of one body never overlap. Tier 3 does not check
it: check 10 (`crates/topo/src/validate.rs`, `shell_winding_errors`)
reads windings within ONE solid, and nothing in tier 3 reads across
solids. Measured on PR 3891's branch: `cube(0..6)` with `cube(2..4)`
grafted beside it as a second solid (`graft_disjoint_all_keyed`), and
the same with `brick((4,8),(2,4),(2,4))` overlapping it partly, are
both two solids, and `validate_geometric` returns `Ok(())` on both.
`validate_pseudomanifold` (tier 3′) refuses both: the nested pair with
`InstanceInterference`, the partial pair with `EdgeFacePierce` findings
and `InstanceInterference`.

Why it matters now: booleans, `shell` and `split` take bodies, and a
multi-solid operand enters their pipelines as one multi-shell solid
(`Body::merge_all_solids`), so an overlapping pair there is winding-2
material. The result sort refuses an `Outer` straight inside another
(`PieceSortError::Overlapping`), but a partly overlapping pair is two
crossing shells, which only the reduction's own crossing probes or the
census see.

The fix is the owner's: a cross-solid overlap check in tier 3 (check
10 widened over a body's solids, or the census's interference arm
lifted into tier 3), or a ruling that tier 3 certifies per solid and
tier 3′ owns the whole body.

**A blend now builds one** (2026-10-06): with the blend carving each
chain inside its own shell, filleting a sealed cavity's edges past an
island solid inside it builds two overlapping solids that tier 3 admits.
`validate_pseudomanifold` refuses it with `InstanceInterference`. The
witness is in
`work/band/blend-material-is-never-checked-against-faces-that-are-not-its-supports.md`.
The same row's one-shell witness, a fillet grown into an island of its
own shell, passes tier 3′ too.


- 2026-11-02 — moved from RESTSHELL to RESTFRONT by `git mv` when RESTSHELL merged into RESTFRONT, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and RESTSHELL had fallen far under it).

## Closed

2026-12-21: superseded, measured on main `73c398b400` (lane `restfront/two-solids-measure`).

- **Tier 3 is local by design.** `validate_geometric`'s banner ("Tier 3 is local") gives any check across two solids to the census.
- **An overlap between pieces is reported, not refused.** Ev's ruling on PR 7068 (DESIGN `[operations.operators]`, `[topology.tiers]`; fork-log row 287) supersedes this row's premise ("the pieces of one body never overlap"). The `⊔` gate (`finish_assembled`) finishes both witnesses and reports `InstanceInterference` (and `UnrecordedContact` ×4 for the crossing pair).
- **The blend witness no longer builds.** It refuses `BlendError::FaceClearance` (PR 4143). The behaviour Ev ruled for, a fillet reaching a neighbouring piece building with a finding, is `work/bypiece/a-fillet-reaching-a-neighbouring-piece-refuses-its-face-clearance.md` (parked).

Pins: `crates/topo/tests/two_solids_whose_material_overlaps.rs`.

**Residue.** A bare `topo::finish(Built::of(b))` of a grafted body whose solids overlap finishes silently at `Bar::Tier3`, with no record and no finding. It is filed as a section on HELDRECORDS's `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build` ("2026-12-21 — from RESTFRONT"), because variant (ii) of that flip exempts every finding between two solids and so would not catch it. Two rows pin that residue and flip with it: `a_cube_nested_in_a_cube_as_a_second_solid_finishes_bare` and `a_brick_crossing_a_cube_as_a_second_solid_finishes_bare`. (RESTFRONT orchestrator)
