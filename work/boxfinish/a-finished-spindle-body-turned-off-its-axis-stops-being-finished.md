---
id: a-finished-spindle-body-turned-off-its-axis-stops-being-finished
kind: issue
title: A finished spindle body turned rigidly stops being finished: tier 3 refuses the image with VolumeUncomputable or SheetApexReached
status: closed
opened: 2026-11-21
priority: P1
cost: M
closed: 2026-12-06
pr: 8396
---

Found by the r2 review of PR 7225 (`oneround/box-region`, NOTE 11) and reproduced by that PR's lane at its merge base and its head. Not that PR's: no session-box verdict is involved.

**What.** A spindle body that is finished where it was built is refused by tier 3 once a rigid motion turns it, for most turns (three of the four tried below). A finished body moved by an isometry must stay finished: the move door keeps every family but the session box up to isometry (`finish::FindingFamily::under_isometry`), so the moved value is held finished while a fresh gate on the same image refuses it.

**Reproduction** (`sweep::test_support::try_revolved_about_y_at`, `Revolution::Full`, ε = 1e-9, at the origin, `topo::transform_rigid` then `topo::validate_geometric`):
- the apple, profile `[(0, −200) bulge 1.6, (0, 200) bulge 0]` (a spindle's outer sheet): finished at home; turned 0.7 rad about `(1, 2, 3)`, 0.5 rad about `x`, or 2 rad about `(0.3, −0.8, 0.5)`, refused `VolumeUncomputable { solid, source: Face { face: 1v1, source: Escalated { cause: Indeterminate { margin: Enclosure { lo: −1005.31, hi: 1005.31 } } } } }`; turned 1 rad about `z` it is still finished (a turn the quadrature happens to read). The lemon `[(0, −300) bulge 0.5, (0, 300) bulge 0]` the same, with `±471.24`.
- the frustum with a spindle cap `[(0, −100), (300, −100), (200, 200) bulge 0.8·tan(π/8), (0, 320)]`: the same turns refuse `SheetApexReached { face, point: SheetApexDown }`.

The volume enclosure is symmetric about zero and as wide as the face's whole volume term, so the spindle face's quadrature is not reading the turned frame. The sheet-apex check reads the apex reached where the unturned body's check does not.

r2's differential (756 placements of 14 revolved profiles under random turns): 32 such refusals at PR 7225's merge base, 17 at its head (where the box's refusal now comes first on the rest).

## Dispatched (2026-12-05)

Implementer on Opus 5.5, branch `boxfinish/spindle-turn`, brief `probe/briefs/spindle-turn.md` on `boxfinish/briefs`. Letter M. It re-takes the reproduction on today's main first (every arc's radius is stored signed since PR 7686), traces each refusal to the first reading that differs between the body at home and turned, and counts the class over random turns before building.

**Tier:** single FULL review on Fable 5.2: a certified reading's repair, where believing it takes more than reading it.

## The premise is gone on main (2026-12-05, the lane's first measurement)

On `origin/main` `533ea02208`, `f64`: the row's three bodies under its four turns all finish at ε 1e-9, and under 60 random turns each; r2's differential rebuilt (756 bodies, 1,512 placements, session-box findings filtered out) has 0 non-box refusals at ε 1e-9 and at 1e-6. Something merged since 11-21 cured it.

At ε 1e-12 (154 of the 756 finish at home) ring tori refuse once turned, on `props_chart_loop_whole` with an enclosure `[0, ~1e-11]` (about 50 placements) and twice on `pcurve_envelope`. No spindle face is among them, and the shape is not this row's (a sign margin just past the band, not a symmetric whole-volume enclosure). It matches `work/spiricarm/tier-3-refuses-a-major-1300-torus-tube-at-1e-12-…`, except that here home finishes and the turned image does not.

**Re-scoped (orchestrator):** the lane names the curing merge by testing the candidates directly (PRs 7370, 7393, 7414, 7884; about an hour, no full bisect), adds a row that goes red if the refusals return if main has none (a static table of the three bodies under the four turns; test-only, merges on the orchestrator's read), and traces one 1e-12 ring torus to the first reading that differs between home and turned. A turn-widened reading becomes a new row with its own tier; an ε-floor tip is evidence added to the SPIRICARM row. This row closes with the test PR.

**Tier, re-stated:** the orchestrator's read (test-only), unless the trace leads to a `src` change, which is a new row.
## Measured on main `533ea02208` (2026-12-05, branch `boxfinish/spindle-turn`)

**The reproduction above is right, at the origin too, but only before
PR 7414.** At `1abeb839d6` (the parent of PR 7414's merge):
- the three bodies refuse at the origin under the three off-axis turns,
  with the payloads above;
- the turn about `z` finishes;
- shifts of 1 to 500 m along any axis change nothing.

**r2's differential with its own seed (756 placements), counting
refusals other than the session box's:**

| tree | refusals |
|---|---|
| main `a3d5ce89c1` | 32 |
| PR 7225's head `1e81f303` | 17 |
| `1abeb839d6` | 32 |
| `8b164f8e9c` (PR 7414's merge) | 0 |
| main `533ea02208` | 0 |

A first-parent bisect of main names **PR 7414** (a full revolve's curved
wall is one band) as the cure.

**The reading.** Before PR 7414 a full revolve's spindle wall was two
half-turn bands meeting at each apex.
`geom_brep::props::curved::sheet_apex_jumps` read the turn between the
two meridians' half-planes there as `turn_about(axis, d_in, d_out)`.
That turn is exactly ±π, the branch cut of the `atan2` inside it.
- At home, and turned about `z`, the meridians and the axis stay in the
  sketch plane, so the cross term is an exact zero and the read is π.
- Any other turn leaves rounding in the cross term on either side of
  zero. At the interval scalar the enclosure is then [−π, π]·lever:
  π·320 = 1005.31 for the apple and π·150 = 471.24 for the lemon,
  under `props_sheet_apex_turn`.

The one band has no such junction, and `props_sheet_apex_turn` is gone
from main. The frustum's `SheetApexReached` went at the same merge; its
reading was not traced.

**For whoever adds a door that builds a two-band or trimmed spindle
face.** No door on main builds one: PR 7414's wrap tip replaces the
half-turn pair, and booleans and splits refuse spindles
(`work/tesslane/no-door-builds-a-trimmed-spindle-face.md`).
- A spindle face whose loop meets the other band at an apex across a
  half-plane turn of π meets this reading's shape again.
- Start from `1abeb839d6`, the three profiles above, turned 0.5 rad
  about `x` through the origin.
- The rows that pin it are `crates/sweep/tests/a_turned_spindle_body_stays_finished.rs`
  (the static table) and
  `a_finished_revolved_body_moved_rigidly_stays_finished.rs` (the
  seeded search, in the slow set). Both are red at `1abeb839d6` and
  green on main.

## Closed

Cured by PR 7414 (a full revolve's curved wall is one band, so no apex
junction reads a half-turn across the branch cut). Pinned by
`crates/sweep/tests/a_turned_spindle_body_stays_finished.rs`, the row's
three bodies under its four turns, and by
`crates/sweep/tests/a_finished_revolved_body_moved_rigidly_stays_finished.rs`,
the seeded search in the slow set. Both are red at `1abeb839d6` and
green on main. The frustum's partial-revolve refusal at home is re-homed
to `work/ovoid/a-partial-revolve-of-a-spindle-capped-frustum-refuses-its-own-sheet-apex.md`.
