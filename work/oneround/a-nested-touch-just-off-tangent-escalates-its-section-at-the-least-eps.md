---
id: a-nested-touch-just-off-tangent-escalates-its-section-at-the-least-eps
kind: issue
title: At the least ε the outward nested touch just off tangent escalates its section's gap, since PR 11711's conic root slacks
status: open
opened: 2026-12-28
priority: P2
---

`sweep::all review_4831_probes::p3_a_nested_touch_just_off_tangent` turned
red at ε 1.37e-12 with **ONEROUND's PR 11711** (`bd5841b8f6a`,
`oneround/conic-root-slacks`): it passes on the merge before (`d235debbe93`,
#11765) and fails on the merge,
run alone (GREEN, lane A, round 13). Main `8f146354bcb` reads:

    p3 outward B ∖ A: Err(Escalated(AskedReading { decision: Coincidence(Section, Moot),
    diag: Indeterminate { margin: MarginDiag(Value(2.0778850763956546e-12, ..)),
    band: Band { zero: 1.37e-12, escalate: 1.37e-11 }, predicate: "geom::CarrierRead::Gap" } }))

The row allows an outward op to refuse `CurvedPierceUnsupported` past f64's
headroom, not this escalation. At the default ε and 1e-6 it passes. Not
traced: which root slack widens the gap's reading here.

GREEN pins the row at that stop at the least ε
(`work/green/main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa.md`).

**Done when** the outward difference builds or refuses as the row allows at
the least ε, or the escalation is shown right and the row says so, and the
pin comes out.

**Band.** P2: a refusal at the least ε on a probe row.
