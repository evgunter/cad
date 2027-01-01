---
id: a-through-hole-cut-to-the-walls-thickness-lights-six-cautions
kind: issue
title: an ordinary through hole, cut to the wall's typed thickness, lights six cautions that the cutter's caps line up with the wall's faces 'at the current values; not proven for others'
status: open
opened: 2026-12-25
priority: P1
cost: M
design: true
---


Found by the daily UX drive of 2026-12-25 (an L-bracket: an L profile 40 × 30 mm with 4 mm legs, extruded 20 mm, a 5 mm hole through the long leg, a 3 mm fillet in the inside corner), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `66cac6143c`. The L is a path loop (`start at` (0, 0), `line to` (40, 0), (40, 4), (4, 4), (4, 30), (0, 30), then **Start (close)**), extruded 20 mm; the hole is drawn on the long leg's outer wall: `clickat 400 600` on that wall, `click "Add"`, `click "New profile on a face…"`, `click "New profile on a face"`.

## Finding

The hole made as in `a-hole-in-a-face-is-a-boss-turned-inside-out-by-hand`
(a 2.5 mm radius circle on the wall, extruded `-4 mm`, subtracted) is
right, and the toolbar reads **checks: 6 cautions, 1 note**. The Checks
window (`click "checks: 6 cautions, 1 note"`):

> the side wall over loop 0 step 1 of Extrude 1 lines up with the end cap
> of Extrude 2 at the current values; not proven for others — Recourse:
> build them as one construction of the same variables

> the side wall over loop 0 step 3 of Extrude 1 lines up with the start
> cap of Extrude 2 at the current values; not proven for others

> the start cap vertex over the start of piece 0 of loop 0 step 0 of
> Extrude 2 lies on the side wall over loop 0 step 3 of Extrude 1 at the
> current values; not proven for others — Recourse: build them as one
> construction of the same variables

and three more of the same kind (`crates/editor-core/src/checks.rs:790`,
`coincide.rs:1029`). Each is the cutter's cap or rim lying in the wall's
face, which is what a through hole is.

The closed P1 `a-row-of-holes-lights-the-checks` (PR 9816) took the case
where the pins and the plate start on the one plane a free profile gets.
Here the cutter is drawn **on the wall's own face** and its depth is the
thickness typed again, so one coincidence is structural (the start cap is
on the face it was drawn on) and the other holds by value. A first-time
author sees six cautions on a correct bracket, worded in loops, steps and
caps, and the recourse ("one construction of the same variables") does
not say what to do in the GUI.

Filed at P1, the band of the row it follows. Design (COINCIDE's ground,
`crates/editor-core/src/checks.rs`): a profile drawn on a face could be
known structurally to lie in it, and a depth read from the body
(`a-hole-in-a-face-is-a-boss-turned-inside-out-by-hand`) would make the
far side structural too; or the caution could name the variable to share.

Filed by the daily UX drive.

## Seen again (daily UX drive, 2026-12-26)

A single 3 mm hole cut through a revolved bushing's 3 mm flange the same
way (a circle on the flange's face, extruded `-3 mm`, subtracted) lights
**checks: 6 cautions, 1 note** too.

On main `0f3f16624b` the four holes of that flange's bolt circle, cut by
one subtraction of a circular pattern of the cutter, light **9 cautions**.

A blind keyway, drawn on a shaft's end cap and extruded `-10 mm` into it,
lights **2 cautions** (daily UX drive, 2026-12-29): the cutter's start cap
lies in the end cap it was drawn on.

A union, too (daily UX drive, 2026-12-30): a straight pipe drawn on a
hollow elbow's end cap, extruded 20 mm and united with the elbow, lights
**12 cautions**.

The through hole under a counterbore, cut `-5 mm` from the bore's floor
through the rest of an 8 mm plate, lights **3 cautions** (daily UX drive,
2026-12-31; the 3 mm-deep bore alone lit none).

A boss **mirrored across a datum** (daily UX drive, 2027-01-01, a drawer
pull: a swept 4 mm bar with a 5 mm boss on each leg's end) lights
**3 cautions** when the bosses are united with the bar, though the boss
drawn on the cap itself lit none. The cautions name the copy by the
boss it was mirrored from ("the end cap of Sweep 1 rests against the
start cap of Extrude 1"), so they point at the boss that is fine. The
datum's place was typed (`slide along x = -40 mm`), which nothing ties
to the handle's span. The hole in the copy then lit 10 more, but that
hole stood in the wrong boss
(`a-circle-drawn-on-a-mirrored-bosss-cap-lands-on-the-boss-it-copies`).
