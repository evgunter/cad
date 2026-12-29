---
id: a-bored-triangle-through-a-ball-refuses-its-sector-side-at-1e-6
kind: issue
title: At ε 1e-6 a bored triangle through a ball refuses CurvedSectorSideUnsupported, red since the row came (PR 11263)
status: open
opened: 2026-12-28
priority: P2
---

`sweep::all a_bored_prism_meets_a_round_body_in_every_order::a_bored_triangle_through_a_ball_is_one_solid_in_every_order`
refuses at ε 1e-6:

    CurvedSectorSideUnsupported { verdict: Zero(Classified { margin: MarginDiag(Value(2.1124422281718792e-7, ..)),
    band: Band { zero: 1e-6, escalate: 9.999999999999999e-6 }, .. } }

It is red on the merge that added it, **BOXFINISH's PR 11263** (`9ed4fcc26fc`,
"a ring whose corners all stand on the cut is still placed"), run alone (GREEN, lane A, round 13), and on main
`8f146354bcb`. So it has never been green on main at 1e-6; the nightly of
12-27 was its first. At the default ε and the least it passes.

GREEN pins it at that stop
(`work/green/main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa.md`).

**Done when** the triangle is one solid in every order at 1e-6, or the
refusal is shown right and the row says so, and the pin comes out.

**Band.** P2: a refusal at one ε of a row that builds at the others.
