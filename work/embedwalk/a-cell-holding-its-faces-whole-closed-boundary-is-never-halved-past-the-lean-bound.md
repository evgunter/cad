---
id: a-cell-holding-its-faces-whole-closed-boundary-is-never-halved-past-the-lean-bound
kind: issue
title: A cell holding its face's whole closed boundary is never halved past the lean bound, so its partner is halved to the pair budget (the cut funnels)
status: closed
opened: 2026-12-11
priority: P1
cost: M
refs: [a-needle-funnel-cut-at-its-apex-runs-out-of-pairs-between-a-cone-stuck-at-an-edge-and-a-plane-local-beside-the-apex, lean-is-re-derived-under-the-per-cell-depth-floor]
closed: 2026-12-15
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

## Leaned past the bound onto a disc (2026-12-11, PR 9027, `embedwalk/split-cuts`)

**Built.** `Refine` carries `disc`: the side's reading failed `Local` and
its face is bounded by one closed edge (`injective::bounded_by_one_curve`).
`split_by` halves such a side past `LEAN`. That is narrower than (a) as
written. Candidate (a) taken literally, "the cell holds the face's whole
boundary", was built twice and does not move the funnel. Read from the
loop's hull (`Boundary::extent`), it never fires: a plane stores no rows,
so its extent is `None`. Read from the edges' chart images across either
axis, it fires (58 leans), but the disc's halves and quarters still fail
`Local` and are starved again past `LEAN`. The walk refuses at 65,531
splits (run 48905376041). Leaning past the bound only onto the root
window's cell fails the same way (48903639546).

**(b) is out.** Leaning without a bound embeds the funnel pin in 301
splits (48903628694), but it turns
`a_notched_rod_holds_across_its_reflex_corners_in_every_pose` red at the
default ε and at `1e-6`: `Uncertified` departure on `4v1`/`6v5`, turned
(48905101017, 48905107693). The disc rule keeps all three of `LEAN`'s
guards green at both (48906799231, 48906807948).

**Witnesses** (gate-log harness, refused asks / asks; main `4e91ffa08a`
then this PR):

| witness | default | `1e-6` | `1e-12` |
|---|---|---|---|
| `mesh` needle funnel | 4/20 → **0/20** | 8/12 → 8/12 | 4/20 → **0/20** |
| `mesh` unit funnel | 6/84 → **0/84** | 12/78 → 12/78 | 6/84 → **0/84** |
| `sweep` cut needle cone | 2/18 → 2/18 | 1/18 → 1/18 | 10/12 → 11/13 |

Runs: main 48898885656, 48898912167, 48898671902 (`mesh`), 48898866282,
48898900026, 48898924470 (`sweep`); this PR 48908701811, 48908717836,
48908737980 (`mesh`), 48908693304, 48908708748, 48908727915 (`sweep`).
At `1e-12` the cut needle cone's test times out at the harness's 900 s
cap on both trees, so its asks are those that finished.

**What still refuses is not this row's class.** The cell-pair census
(`SEEN`, by the cells and the `Refine` side) of each refusal left:
- at `1e-6`, both funnels' pairs (`1v3`/`5v1` and `3v1`/`4v3`): every
  split is a departure with `refine` `None` (both sides or neither need
  a smaller cell), so no lean rule reaches them.
- the cut needle cone's `2v1`/`4v3` at the default ε: also `refine`
  `None`.
- its `Sliver` on `1v3`/`5v1`: no budget refusal.

The `1e-12` needle-cone asks were not traced. The row stays open on
those witnesses. The pinned instance is
`sweep` `the_walk_cuts_where_its_cells_read::a_needle_funnel_cut_at_its_apex_is_embedded`
(the needle funnel cut at `10⁻⁵`). It is red on main at the default ε and
at `1e-12`, green here at all three, and red under the mutant that drops
the disc lean (48908781880).

## How wide the disc rule reaches (2026-12-12, PR 9027 review)

`Refine::disc` reads the face, not the cell. `injective::bounded_by_one_curve`
holds on every cell of any face bounded by one closed edge: a cut disc, a
cylinder's cap, any one-rim cap. The lean passes its bound wherever such
a face's cell fails `Local`. Nothing narrower was built. Neither the slow
`topo` and `sweep` sets nor `LEAN`'s three guards move under it (PR 9027's
runs), but no row pins a cap paired with a much larger partner that a
starved cap would serve better.

The rationale is measured, not derived. No halving of the partner changes
a `Local` failure on any face. A disc differs only in that leaning past
the bound on it keeps the notched rod green, where leaning on every face
turns it red. A narrower rule, such as the cell holding the whole closed
edge, did not move the funnel (above).

## Closed (2026-12-15, `embedwalk/funnel-rest`)

The remaining refusals were traced on main `2bc8597ba0`. The harness was
the gate-log harness (EMBEDWALK's `embedwalk/budget-remeasure-instrument`,
cherry-picked) plus a census of every touching split: faces, arm,
`Refine`, both sides' readings, each cell's size against the band, and
the halved cell's reach and axis. Both ran on probe branches only. The
`1e-12` needle cone, which ran past the old 900 s cap, was traced in
full under a 3,000 s cap. Only one remainder is a choice of where the
walk splits. It is fixed here, and the rest is filed elsewhere.

**Fixed: the axis a long cone cell is halved on.** The cut needle cone's
part below the cut (`2v1`/`4v3`) refused `Budget(Pairs)`:
- at the default ε, at 3°, tilt 1.5, spin 0;
- at `1e-12`, on every pose.

Each such split had `refine` `None`, and its cone cell was 10² to 10⁸
times the disc's. Those cone cells ran 10⁴ to 10⁶ bands down the ruling
and one to a hundred round the cone. They were halved round the cone
about as often as down it. The cone's speed round the cell varies more
than eightfold along it, so `split_axis` took the axis of larger window
fraction, which reads nothing of the cell's metres. The walk now takes
the axis of greatest reach (its width times the most speed at the nine
stations). Effects:
- At the default ε, every part below the cut embeds. The pose that
  refused takes 7.4 s, against 185 s spent refusing. Most other cut
  halves cost less, by up to 15 times; one costs a little more, 5.7 s
  to 6.5 s (run 49703046433, against 49696768737).
- At `1e-6`, the verdicts are as on main (49708955153, against
  49708944118).
- At `1e-12`, 3°, tilt 1.5, spin 2 embeds. The other 7 refuse
  `Uncertified { Departure }` at the depth floor, in cells about ten
  bands across, in 17 to 85 s rather than about 190 s (49703053743,
  against 49694642374).

**Not this row's class, filed:**
- The cut tips (`1v3`/`5v1`) refuse `Budget(Pairs)`:
  - 3°, tilt 1.5, spin 0 at the default ε and `1e-6`;
  - 7 of 8 poses at `1e-12`.

  Their cells are one to ten bands across, both presented, and halved
  evenly. The `1e-12` below-cut refusals are the same reading's. Filed
  on EMBEDCONE:
  `a-needle-cone-cut-a-hundred-thousand-eps-from-its-apex-is-refused-against-its-cut-ellipse-in-cells-a-few-bands-across`.
- The needle funnel at `1e-6` (the unit funnel now embeds all 127 asks)
  is cut where the funnel is a few bands across. It refuses
  `Budget(Pairs)` under the disc lean, under a disc lean bounded at the
  band, and under the reach rule. A dated section is added to EMBEDCONE's
  `a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget`.
  The floor fallback that row's 2026-12-10 note raised is also measured
  there: it moves no verdict.
- PR 9027's `Sliver` on the tip (`1v3`/`5v1`) at the default ε now
  reads `Budget(Pairs)` on main. It is the tip row's pair.
