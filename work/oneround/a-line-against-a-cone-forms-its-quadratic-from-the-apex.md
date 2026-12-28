---
id: a-line-against-a-cone-forms-its-quadratic-from-the-apex
kind: issue
title: a line against a cone forms its quadratic from the apex, which a narrow cone puts far from the run
status: parked
opened: 2026-12-12
priority: P1
cost: H
parent: site-rounding-charges-owed-a-re-posing
blocked_on: [a-cone-is-stored-in-steps-form-with-its-apex-derived]
---


Filed by the ONEROUND orchestrator, 2026-12-12, from the `line-foot` lane's final report on PR 9015 (its finding and figures; the review of that PR is asked to reproduce them).

## The finding

`geom_brep::curve_face::line_quadric`'s line × cone quadratic (`line_cone_quadratic`) is formed from `w = p − apex`: `C = (w·â)² − |w|² cos²α`, at `|w|²`. A narrow cone puts its apex `ρ/tan α` from the run the caller reads, so no datum on the line makes that form well conditioned, and the cone is the one quadric of PR 9015 that keeps main's rounding charge (`ConeCharge`: the depth's charge, the graze's bound, the root meter `line_quadric_cone_root_slack` with its windows, and the ray's cone slack in `topo::solid_contain`'s `RayHit::pair_as`).

Under Ev's answer on PR 8299 a charge goes with its formula's re-posing. The re-posing owed: read the cone about a point of its own beside the run, not about the apex.

## The pose that breaks the uncharged form

With the cone's charge deleted and the apex form kept, `sweep::revolve` of the profile (1,0), (1.0000001,1), (1,1) about y through `Partial(0.3)`, a cone wedge of half-angle 1e-7 with its apex about 1e7 m away, refuses `NotFinished{NegativeVolume}` on a body the base builds; `tools/tess-meter`'s `r1_mesh5_reach` holds it. On the lane's battery the uncharged apex form placed 368 of the 418 cone readings the base refuses, none wrong there.

## What a unit here does

Re-poses the cone's quadratic, deletes `ConeCharge` and the cone slack, counts what moves on the lane's battery (`analysis/oneround/line-foot/battery` on the PR's branch) with narrow cones added, and reports a class of valid bodies that newly refuses before it lands.

**Order, 2026-12-24 (orchestrator).** Parked on the cone's storage. A point of the cone's own beside the run, computed from a stored apex 1e7 m away, rounds at the apex's scale, so this re-posing is only as good as what is stored. A cone stored at the piece has that point.

## 2026-12-28: what stays wrong at `f64` until a cone is stored at its piece (BOXFINISH, PR 11982)

PR 11982 asks two things of a run ahead of this quadratic: whether it stands clear of the cone, and whether it goes one
way across it (`line_quadric::ConeRun`). They read the run's two ends by their offset across the axis and their height,
so nothing of the size of `h²` cancels, and they carry no charge. The offset itself still rounds at the apex's
distance, by about `2⁻⁵³ h`. The depth rung and the root meter keep `ConeCharge` and this quadratic.

**Where that is past the band, a crossing is read as a miss at `f64`, and main refuses it.** 300,000 drawn runs at a
narrow wall, judged in exact rationals: 41 dropped, each of a slope near 1e-6, its apex more than 10 km off, at the
least ε, at most 9.4e-11 m deep. None with the apex within 10 km. Drawn on purpose farther out (slopes 1e-5 to 1e-7,
apexes to a million kilometres), 8,966 of 1,500,000.

**Over a box none is certified.** Each of those 8,966, read at `Interval` over a box of no width, and of 1e-16 up to ε
either way, escalates or refuses.

One, 68 ε deep at ε 1.37e-12:
- the line from (119.47753992083226, -229.19374391576497, 162.6768465763871) along (0.49066798768581016,
  0.7794115308529052, -0.38956718474980456), from 0 to 0.24547857195180248;
- the cone of slope 6.116417621854647e-7 with its apex at (-791189.8141357951, -1257200.5123812712,
  628424.8433793044) and its axis (-0.4906683463431476, -0.7794111484626771, 0.3895674980654466).

A cone stored at its piece has a point of its own beside the run, and the offset from that rounds at the piece's size.
