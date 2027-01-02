---
id: an-elbow-tube-is-sized-in-torus-words
kind: issue
title: a new elbow tube is sized as 'tube major radius', 'tube minor radius', 'tube window start' and 'end' in pi rad, and 'tube wall', in metres, where a person sizes a bend by its radius, the pipe's diameter and the angle
status: open
opened: 2026-12-30
priority: P2
cost: M
---


Found by the daily UX drive of 2026-12-30 (a pipe elbow: a 90° hollow bend of 30 mm radius in a 20 mm pipe with a 2 mm wall, and a 20 mm straight run united onto one end), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `7c27c45210`.

## Finding

`click "Add"`, `click "New hollow elbow tube"` makes `Hollow tube 1`,
whose Properties read:

- `tube major radius = 0.01 m`
- `tube minor radius = 0.002 m`
- `tube window start = 0 pi rad`, `tube window end = 0.5 pi rad`
- `tube wall = 0.0005 m`

These are a torus's words. A person making an elbow thinks of the bend
radius (to the pipe's centre line), the pipe's outside diameter, the wall,
and the bend's angle (90°); "major", "minor" and "window" have to be
decoded, the angle is a start and an end in fractions of pi, and the
sizes are in metres because no step before the tube offered a unit (the
`written in` row lives in the profile editor). Once typed (`30 mm`,
`10 mm`, `2 mm`) the elbow builds as asked; the words and the defaults
(a 4 mm pipe bent at 10 mm) are the friction. The menu's own names
("New elbow tube", "New hollow elbow tube") are the pipe's words; the
rows could be too, and the angle could be one row.

Filed by the daily UX drive.
