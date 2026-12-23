---
id: the-graze-window-row-judges-a-found-meeting-by-arc-length
kind: issue
title: the graze-window fuzz row judges a found meeting by its arc to the crossing, which the kernel does not promise at a shallow one
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-23
pr: 9846
branch: sectarms/graze-row-reference
---

`curve_face::window_rows::graze_windows_hold_every_crossing_the_answer_does_not_find` failed now and then on pull requests, and on every run at `CAD_FUZZ_EFFORT=200`. Each failure was its assertion that a found meeting is within 10 ε of arc of a true crossing. The kernel promises no such thing: at `f64` the search proves which root a number stands for, and the curve between the two stays within the band of the surface (`crates/geom-core/README.md`, DL5.2). At a crossing of sine 1e-6 that stretch can be many ε long.

Six seeds were taken apart. In every one the kernel was right and the row's reference wrong:

| seed | what broke the old rule |
|---|---|
| `0xb87b2380248c35b7` | a meeting joined to the span's start, its root 1.7e-4 m of arc before it, in band all the way (ε 1e-6) |
| `0x862d75ed06a66601` | a crossing at 5.6e-6 rad, its point 1e-16 m from the surface and 11.65 ε of arc from the root (ε 1e-12) |
| `0x51dc6fff92ad2005` | one crossing of a wall, 74 ε of arc from its root |
| `0xa8b5fd29a020c5fb` | six crossings, 13.9 to 147 ε |
| `0x4ee123f0a62ab892` | one crossing of a torus, 10.3 ε |
| `0x52856e4991311277` | five crossings of walls, 10.1 to 16.5 ε |

The last four rows' 13 readings are all at ε 1e-12 and sines of 1.0e-6 to 1.4e-5. The surface is within 1.7e-4 ε of the curve from each number to its root. A separate 60-digit computation agrees on all 13.

## Closed (2026-12-23)

The row now holds its answers to the settled standard (`conic_oracle::settled_outside`): each true root outside every window is met by a meeting of its own, and each found meeting's point and the curve from it to its root are within ε of the surface. The standard also gained a check its doc stated and its code did not make: a meeting at an end is joined in band to some true root.
