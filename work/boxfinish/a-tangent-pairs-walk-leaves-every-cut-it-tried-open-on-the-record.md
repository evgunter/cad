---
id: a-tangent-pairs-walk-leaves-every-cut-it-tried-open-on-the-record
kind: issue
title: The subdivision about a tangency leaves each cut it tried open on the record, so a rod with a bell certifies over no box
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11011
priority: P1
cost: M
---

**The document.** A rod of radius 1 and length `L = 2 ± h`, unioned with a 60° flare of tube radius
0.5 on its rim, at `Sym<Interval>`, ε 1e-9. The union builds. A drive refuses its first leaf at once
at `h` = 1e-10, 1e-8 and 1e-6: `SliverTerminal` on `ConicQuadricRead::SubSide`. 28 readings of it are
left open at `f64` and over the box alike, so no split settles them.

**One engine, four sets of rows.** `half_angle::subdivision` decides `rows.side()` for the conic ×
quadric walk, `circle_torus`, `ellipse_torus` and the coplanar pair's walk (`EdgePairPose::CoplanarSubSide`).
Each `SubSide` is a name that the caller hands in.

**All 28 are cuts tried** (traced at 1e-10, 1e-8 and 1e-6, on main `a20b551eab`). The walk moves
each cut along a list of shares until the residual there reads a definite sign (`subdivision`'s
`side`). A share that reads in the gap is passed over and stays open. None of the 28 is the reading at a
root, or at a touch.

| walk | span | cuts open | the window it refuses | who asks, and what it does with that window |
|---|---|---|---|---|
| 1 | flare arc past its rim's window, `[0, 0.485]` | 10 | `[1.04695, 1.04740]`, off the span | `curved_face_arm`, through `wall_crossing`: the edge misses the cylinder |
| 2, 3 | the whole flare arc, `[0, π/3]` | 9 each | `[1.04696, 1.04742]`, on the arc's end at the rim | `sectors::departure_code`: `departure` starts past a touch window at the end it leaves from |

The wall is the rod's cylinder each time, and the arc is tangent to it at `π/3`. The walk goes round the
whole turn, so walk 1 meets that tangency although its span stops short of it.

**Does the answer rest on them?** Each piece outside the window is settled by a bound on the residual
over the piece, which holds for every member, wherever the cuts fell. So walk 1's answer rests on none.
Walks 2 and 3 are stepped over, and that answer does rest on the window: a member that tells the window's
roots apart reads its own first stretch inside it, and may leave to the other side. Here none can. The arc
goes nowhere past the band's zero to the wall's other side, and the window shows it.

**A refusal does rest on them.** `Touch` carries the first reading in the gap, and a reader that refuses
on a window refuses on that reading. The first cut finding no definite share
(`uncut`) refuses the whole turn the same way.

`ConicQuadricRead::SubClear` is open once in the same union. `clear`, `monotone` and `width` are
tests that only a positive answer uses, and each leaves an undecided one open the same way.

**What else stands between this document and a certified leaf**, on the same tree:

- `EdgeFacePose::Clearance`, open 3 times at `f64` and over the box
  (`a-ball-cull-stays-open-where-a-walk-finds-the-touch-it-could-not-clear`);
- 12 turned signs of `geom::ConicRead::HarmonicCrest`
  (`which-conic-is-read-across-the-other-parts-a-box-from-its-members`).

**The same reading at pierce roots over a boxed radius**:
`work/sectarms/a-donut-and-drum-document-certifies-no-leaf-over-a-box-in-the-drum.md`.

**Closes when** the document leaves no `SubSide` and no `SubClear` open, and a reader that refuses on a
walk's window still puts what the walk left undecided to rest.

## Closed (2026-12-25, PR 11011)

The walk leaves nothing of an answer on the record, decided readings among them. A refused window holds
what was left undecided on the way to it, from the first cut to its own piece, and that comes to rest
where a reader refuses on it, or steps over it without its showing that the curve keeps to the side
answered (`curve_face::cross::Unrested`). The document leaves no `SubSide` and no
`SubClear` open at `h` = 1e-10, 1e-6 and 1e-3, and its union records 5,619 verdicts where it had
6,182. It certifies no leaf yet, on the readings listed above.

**The readings at a root went too.** The walk goes round the whole turn, and past the span a box may
refuse a window where a member finds roots. The span has no meeting there in either, so neither
those roots' readings nor their places are the span's. The row found it in 16 draws.

**One thing it does not hold.** A member that cuts elsewhere may refuse a wider piece than the box did,
and one that reaches the span's end. The box then answers that there is no meeting, which is so of every
member, and that member alone refuses. Three draws in 64,000 near the band.
