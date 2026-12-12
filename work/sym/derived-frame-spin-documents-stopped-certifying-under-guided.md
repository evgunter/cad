---
id: derived-frame-spin-documents-stopped-certifying-under-guided
kind: issue
title: The in-plane spin and half-spin derived-frame documents certified under Guided at SYM-5 and refuse on main at the wall join, unattributed: the rows are evidence-only, so nothing went red
status: closed
opened: 2026-10-13
priority: P1
cost: M
branch: sym/spin-bisect
closed: 2026-12-10
---


## What

SYM-5's PR-2 fix pass (2026-09-14) measured two derived-frame
documents whose frame turns in its own plane. Each is a `FaceFrame` on
the cap of a cube extruded from an authored frame, with a boss on that
frame (`m10_derived_frame_tilted_interval`'s
`sym5_the_reach_on_documents_the_unit_did_not_build`, half `1e-3`).
With rule E on, under `ProfileLift::Guided`:

| document | 2026-09-14 (SYM-5's table) | `main` at `621e036e19` (2026-10-13) |
| --- | --- | --- |
| in-plane spin, `u=(1,t,0)`, `v=(−t,1,0)` | certifies | **1 refusal**, frozen 756, symbolic 693 |
| half spin, `u=(1,t,0)`, `v=(0,1,0)` | certifies, frozen 1467 | **1 refusal**, frozen 756, symbolic 692 |

Both now refuse at the boss's extrude: "the wall join at loop 0
vertex 0 is neither a definite corner nor definitely smooth". The
enclosures are `[0, 1.359e3]` for the spin and `[0, 4.150e1]` for the
half spin. Under `Pinned` both still certify, and with rule E off both
refuse once, as they did on 2026-09-14.

**Nothing went red**, because the row that measures them is
`#[ignore]`d evidence and asserts nothing. The gating rows in that
file (`m10_the_tilted_derived_boss_certifies_where_its_authored_twin_does`,
`m10_the_tilt_u_derived_boss_certifies_once_the_read_settles_its_frame`,
`m10_the_start_cap_and_flip_z_certify_as_the_end_cap_does_and_rule_f_is_inert`)
pass on `main`, and none of them builds a spin document.

## Attribution

**PR #2468 (`props/sign-hull`, merged `dc39bce95d`, 2026-10-01)
moved both documents.** It respelled `orthonormal_basis` to cross the
normal with a world axis, with no sign transfer, and deleted the stored
chart-axis fields. The likely route is that a `FaceFrame` on the
turned cube's cap now takes its in-plane basis from that crossing, not
from the cube. That route is inferred from the diff and was not traced
through the tier. The change
was not recorded: its re-measurement of this file covered the gating
rows and not the `#[ignore]`d reach row.

Bisected on hosted CI. A throwaway probe ran
`sym5_the_reach_on_documents_the_unit_did_not_build` with
`CAD_SYM5_CASES="spin derived,half-spin derived"` at first-parent
commits of `main`. The `Guided` column, rule E on / off:

| main first-parent | spin | half spin |
| --- | --- | --- |
| `d4027805a6` (SYM-5's merge, #2589) | certifies, frozen 1467 / certifies | certifies, frozen 1467 / 1 refusal |
| `30a3b01c15`, `b98ffec261`, `5ad73b8447`, `9ccc893463`, `993456137f` | certifies (frozen 1467, then 1419) / certifies | certifies / 1 refusal |
| `27909f83f4` (#3667) | certifies | certifies |
| `59b9776412`, `be4ee7203a` (#3655) | certifies | certifies |
| `dc39bce95d` (#2468) | **1 refusal**, frozen 741 / 1 refusal (frozen 18) | **1 refusal**, frozen 741 / 1 refusal |
| `14f614394d` … `621e036e19` | 1 refusal, frozen 741 → 756 | 1 refusal, frozen 741 → 756 |

Between `be4ee7203a` and `dc39bce95d` there is only `f497cf22eb`, a
board render that touches `work/` alone, so the move is #2468's own. Both refusals are the boss
extrude's wall join at loop 0 vertex 0, with the same enclosures as on
`621e036e19`: `[0, 1.359e3]` for the spin and `[0, 4.150e1]` for the
half spin.

Two corrections to the table above. The **spin with rule E off
certified at SYM-5**, so it did not "refuse once as it did on
2026-09-14": it also moved at #2468. And the 741 → 756 frozen step
is a later, separate change inside an already refusing document.

**The old certification was sound.** The boss's join at vertex 0 is
the 90° corner of a square profile on a planar cap, for every `t` in
the box. "Corner" is the true answer, and the refusal after #2468 is
the tier losing the enclosure (fail-loud incompleteness), not a
contradiction that the old reading hid.

## Not fixed: the documents no longer exist

INTENT stage 3 (`ac1c2847ad`, after this row was filed) deleted
`Datum::Frame`, `Datum::FaceFrame` and `ProfileLift`. The reach row,
its `Base::Spin`/`Base::HalfSpin` documents and the gating tilt-`u`
and start-cap rows went with them. Neither document can be written on
`main`, so a defect that lives only in how they reach the tier has no
reproduction to fix. The half spin's one distinction was a
non-orthogonal authored axis pair, and nothing on `main` spells that.

## The gating row

`m10_derived_frame_tilted_interval`'s
`m10_the_spun_boss_certifies_on_the_symbolic_lane` restates the
in-plane spin in today's spelling: a unit cube and a boss resting on
its top cap, at half-width `1e-3`, with the turn `atan2(t, 1)` about
the cap's normal written in one of two places:

- **on the boss's mate onto the cap.** This is the spelling that turns
  the boss in the cap's plane. It certifies with rule E on and with it
  off, and its f64 corners differ from the unturned document's.
- **on the cube's copy** (a spin about world `z` with no mate). It
  certifies. The turn reaches the cube, whose corners move, but it does
  not reach the boss: a cap read as a plane carries no direction in
  it, so the boss's corners are the unturned document's. Under the
  datum this was the derived-frame case. On `main` a turned derived
  plane does not hand its turn on, so the row asserts that as well.

On `main` both spellings certify (frozen 0, symbolic 880 when
measured). The row is in the fast set.
