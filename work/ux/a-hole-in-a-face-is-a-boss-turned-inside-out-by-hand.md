---
id: a-hole-in-a-face-is-a-boss-turned-inside-out-by-hand
kind: issue
title: a hole in a face is an extrude that goes outward 1 mm by default, so a person types minus the wall's thickness and subtracts it with the Boolean tool; nothing offers a cut into the body or through it
status: open
opened: 2026-12-25
priority: P2
cost: M
design: true
---


Found by the daily UX drive of 2026-12-25 (an L-bracket: an L profile 40 × 30 mm with 4 mm legs, extruded 20 mm, a 5 mm hole through the long leg, a 3 mm fillet in the inside corner), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `66cac6143c`. The L is a path loop (`start at` (0, 0), `line to` (40, 0), (40, 4), (4, 4), (4, 30), (0, 30), then **Start (close)**), extruded 20 mm; the hole is drawn on the long leg's outer wall: `clickat 400 600` on that wall, `click "Add"`, `click "New profile on a face…"`, `click "New profile on a face"`.

## Finding

The way to a hole, once the circle is placed (`x = 20 mm`, `y = 10 mm`,
`radius = 2.5 mm`):

1. `click "Extrude" 0`: a 1 mm boss stands **out** of the wall.
2. `type "-4 mm"`: minus the wall's thickness, which the person has to
   know and type; the cutter now sits inside the wall, where it cannot be
   seen (`a-body-inside-another-cannot-be-seen-or-picked`).
3. `click "Combine"`, `click "Boolean tool…"`: the tool opens on
   **union**.
4. `click "subtract"`, `click "Pick Extrude 1 too"`, `click "Commit
   boolean"`.

Two bodies and a boolean is the design (the closed row
`extrude-on-a-face-makes-a-separate-body` records Ev's word that it stays,
and that the GUI owes making it seamless). What a person meets here is
that the commonest feature on a face, a hole, is spelled as a boss turned
inside out by a typed negative number, and the depth that makes it a
through hole is a second copy of the wall's thickness with nothing tying
the two (the cautions that follows are
`a-through-hole-cut-to-the-walls-thickness-lights-six-cautions`).

Design: whether an extrude drawn on a face offers a direction into the
body and a depth "through" it (read from the body, so it follows the
wall), and whether choosing that opens the subtraction with the body
already seated, as the Boolean tool now offers it.

Filed by the daily UX drive.

## Seen again: a counterbore is the dance twice (daily UX drive, 2026-12-31)

A counterbored hole in an 8 mm plate (an 8 mm bore 3 mm deep, a 3.2 mm hole
through the rest) is two profiles, two extrudes typed `-3 mm` and `-5 mm`
(the second depth worked out by hand from the plate and the bore), and two
subtractions: six nodes and about forty steps for one hole. The floor of
the bore, the face the second circle goes on, is the shade of the top face
seen from above, and from the view the part opens in a click there takes
the bore's rim edge; it took an orbit and a zoom to pick.
