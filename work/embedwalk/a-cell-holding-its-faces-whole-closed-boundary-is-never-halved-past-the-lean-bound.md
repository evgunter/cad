---
id: a-cell-holding-its-faces-whole-closed-boundary-is-never-halved-past-the-lean-bound
kind: issue
title: A cell holding its face's whole closed boundary is never halved past the lean bound, so its partner is halved to the pair budget (the cut funnels)
status: open
opened: 2026-12-11
priority: P1
cost: M
refs: [a-needle-funnel-cut-at-its-apex-runs-out-of-pairs-between-a-cone-stuck-at-an-edge-and-a-plane-local-beside-the-apex, lean-is-re-derived-under-the-per-cell-depth-floor]
---



## Finding

Filed by EMBEDCONE (lane `embedcone/apex-funnel`, 2026-12-11). Traced in
`work/embedcone/a-needle-funnel-cut-at-its-apex-runs-out-of-pairs-between-a-cone-stuck-at-an-edge-and-a-plane-local-beside-the-apex.md`,
dated section of 2026-12-11, with run ids.

A plane cut close to a cone's apex leaves a small disc as the cut face.
The disc's whole closed boundary (the section ellipse) lies in its cell,
so `injective`'s `runs` reads no run on either axis and the plane is
`Local` in every pair. Its split names the plane as the one side a smaller
cell would help (`Refine { side: Second }`). But `split_by` (`clearance.rs`)
leans to that side only when its cell is within `LEAN = 2` of the larger
cell's diameter. The cone's cells are 10 to 10⁵ times the disc's, so every
split halves the cone and the plane's cell is never halved. The ask spends
the pair budget: `Budget(Pairs)` on cone `1v3` / plane `5v1` after 65,531
splits.

Witnesses (all refuse `Budget(Pairs)` at every ε measured):
- `mesh` `reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta`
  (4 asks at the default ε);
- `mesh` `reach_probes::the_unit_funnel_cut_near_its_apex_meshes_at_every_delta`
  (6);
- `sweep` `a_plane_near_a_needle_cones_apex::a_needle_cone_cut_off_its_apex_lands_its_closed_forms`
  (`2v1`/`4v3`, 1 at the default ε, 7 at 1e-12).

**Candidates, not chosen here.**
- (a) Lean without the bound where the leaned side's reading failed on a
  closed boundary wholly within its cell. No halving of the partner can
  change that reading. This needs the reason carried on `Refine`, which is
  `injective`'s type, so EMBEDCONE would add the field.
- (b) Lean without the bound wherever the other side needs no smaller cell
  (it is presented, or `Structural`). That is a wider change of `LEAN`'s
  rule, and its guards are the rows `LEAN`'s doc names.
- (c) Re-derive `LEAN` (`lean-is-re-derived-under-the-per-cell-depth-floor`).
  No bound under the 10⁵ ratio here is safe for the guards LEAN names.

Unchecked: whether the halved disc then certifies against the cone at the
shared ellipse, or meets the stuck-pair class
(`work/embedcone/a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget.md`).
