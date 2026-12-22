---
id: a-moving-face-whose-normal-has-no-zero-component-reads-its-side-only-over-a-narrow-box
kind: issue
title: A moving face whose normal has no zero component reads its side only over a box about a twentieth of its height wide
status: closed
opened: 2026-11-23
priority: P1
cost: M
closed: 2026-12-20
---


Found by the review of the ray-readings unit (PR 7480), on a brick
whose top cap is `z = h + s·x + r·y` with `h` a box (`Sym<Interval>`):
`side_reader::boxed_brick_rows::tilted_cap_rows`.

**What is there.** The unit re-posed the loops' turn so that a part
along the face's normal, shared by two points' enclosures, is not
squared into the dot (`solid_contain::planar_cross_dot`). That cancels
the box on a cap that moves along its own normal with exact zeros in
it. A tilted cap moves along `z`, not along its normal: the height its
vertices share has a part IN the cap's plane, and no reading across the
normal drops it.

**Measured** (the turn about a point inside the cap, enclosure width;
members' turn is `2π`):

| tilt `(s, r)` | box | three-component dot (the merge base) | across the normal (the head) | on the plane's stored frame |
|---|---|---|---|---|
| `(0, 0)` | ± 0.05 | 0.160 | 1.2e-14 | 1.2e-14 |
| `(0, 0)` | ± 0.25 | 3.72 | 1.2e-14 | 1.2e-14 |
| `(0.3, 0.2)` | ± 0.05 | 0.678 | 0.852 | 0.868 |
| `(0.3, 0.2)` | ± 0.25 | 6.98 | 5.17 | 5.00 |
| `(−0.45, 0.6)` | ± 0.05 | 1.026 | 1.326 | 1.451 |
| `(−0.45, 0.6)` | ± 0.25 | 9.43 | 8.98 | 8.79 |

No spelling is narrower than the three-component one at every width,
and none reads. The reader's reach is the same before and after the
unit: one of six aims reads at ± 0.05, none from ± 0.1. Every read at
every width sampled is the members' side (five members across each
box).

**Why it matters to this track.** It stands before the switch's
deletion beside
`the-aimed-faces-advance-is-zero-only-through-its-first-edges-incidence`
and
`a-walls-aim-hangs-from-its-moving-edge-so-its-ray-reads-a-box-a-tenth-as-wide`:
a body none of whose faces is square to the direction it moves in
reads by no ray over a wide box, and falls to the volume.

**What would lift it.** The same two ways as the wall row: the
symbolic tier valuing a form that is constant in the parameters, or the
readings posed on stored data that does not carry the box (a loop's
vertices in its face's own chart, where the cap's corners are
constants).

**The test that says it is closed.**
`tilted_cap_rows::a_tilted_boxed_cap_reads_only_its_members_side` reads
the tilted brick by rays at ± 0.25, and
`tilted_cap_rows::a_tilted_moving_caps_turn_holds_its_members` holds
the turn within a stated width there.

**Re-parked 2026-12-05.** The fixed ray this row waited on is not built
(`the-side-readers-ray-rides-the-body-it-reads-over-a-box`, "Closed"):
a first-order reading of the same asks reaches every width the fixed
ray did and more, with no mechanism for the ray. The row now waits on
the read door (`[ev]` PR 7852); when that is built, re-measure this
row's fixture and close it or say what is left.

## 2026-12-20: re-taken after the two doors

**CLOSED** by the two doors (read door PR 8459, reader door PR 8457): the tilted brick reads its side
by its caps' rays at `± 0.25`, the reach the row asked for. The turn's
enclosure is as wide as the row measured, and no longer stops a ray,
because the turn is read on its expression, not its enclosure.

Measured on main `3cee88e99a`, ε 1e-9, `Sym<Interval>`
(`tilted_cap_rows::a_tilted_boxed_cap_reads_only_its_members_side`,
`a_tilted_moving_caps_turn_holds_its_members`, and the per-face aims
of `side_reader_remeasure_rows.rs`, `#[ignore]`d, added by this re-take):

| tilt `(s, r)` | box | aims that read (the row) | aims that read (main) | reader (main) |
|---|---|---|---|---|
| `(0.3, 0.2)` | ± 0.05 | 1 of 6 | 6 of 6 | `Side(Out)` |
| `(0.3, 0.2)` | ± 0.1 | none | 3 (both caps, one wall) | `Side(Out)` |
| `(0.3, 0.2)` | ± 0.25 | none | 2 (both caps) | `Side(Out)` |
| `(0.3, 0.2)` | ± 0.45 | none | 1 (top cap) | `Side(Out)` |
| `(−0.45, 0.6)` | ± 0.05 | 1 of 6 | 6 of 6 | `Side(Out)` |
| `(−0.45, 0.6)` | ± 0.1 | none | 4 (both caps, two walls) | `Side(Out)` |
| `(−0.45, 0.6)` | ± 0.25 | none | 2 (both caps) | `Side(Out)` |
| `(−0.45, 0.6)` | ± 0.45 | none | 1 (top cap) | `Side(Out)` |

No aim reads `In`, and every sampled member (five per box) reads `Out`.

The turn about a point inside the cap is as the row's head measured:
width `0.852` at `± 0.05` and `5.17` at `± 0.25` for `(0.3, 0.2)`, and
`1.33` and `8.98` for `(−0.45, 0.6)`; the enclosure holds `2π` at every
width. The closing test's second half asked that the turn be held
"within a stated width"; no spelling narrows it, and none needs to now:
the winding is decided on the expression. The turn row stays as what
it is, a pin that the enclosure holds the members' turn.

What stops the walls past `± 0.1` is the edge gap of
`a-walls-aim-hangs-from-its-moving-edge-so-its-ray-reads-a-box-a-tenth-as-wide`
(re-taken the same day), on tilted bricks as on square ones.

**What closed it, measured.** The same measurement rows were run at
`38b58a5266^1`, main just before the read door. No code landed
between the two doors (`38b58a5266`, `c038b6a58b`) but those two
merges. That tree gives the row's own numbers back: both tilts read 1 of 6 aims at `± 0.05` and none from `± 0.1`, and the reader is `Unread` from `± 0.1`. Main gives
the numbers above. The two doors were not taken apart, so which of
the two lifts the row is inferred from what each does: the read door
reads a sign on the margin's expression.
