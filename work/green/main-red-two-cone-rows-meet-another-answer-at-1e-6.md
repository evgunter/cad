---
id: main-red-two-cone-rows-meet-another-answer-at-1e-6
kind: issue
title: Main red at 1e-6: the cone less a ball ten microns from its apex refuses at another reading, and the 25ε flat cone builds where its pin wants a refusal
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Two slow rows of `sweep` are red on main `bbff9690f1` at
`CAD_TOLERANCE_EPS=1e-6` and green there at the default ε (test profile
at opt-level 1, `--profile ci --ignore-default-filter`). Found by
ONEROUND's `oneround/conic-root-slacks` (PR 11711), where both fail with
the same messages.

## The cone less a ball ten microns from its apex

`a_ball_cut_from_a_cone_beside_its_apex::a_cone_less_a_ball_ten_microns_from_its_apex`
(`crates/sweep/tests/a_ball_cut_from_a_cone_beside_its_apex.rs:258`)
pins `VertexNearConeAxis` at 1e-6. The cut refuses at the end rule
instead:

```text
d 1e-5: another refusal: CurvedPierceEscalated { operand: A, face: FaceKey(2v1), edge: EdgeKey(1v1), asked: AskedReading { decision: EdgeEnd(EndAtFace { … read: Curved }), diag: Indeterminate { margin: 9.999999999836529e-6, band: { zero: 1e-6, escalate: 9.999999999999999e-6 }, predicate: "geom_brep::EndRunRead::Off" } } }
```

Main and PR 11711 refuse with this one margin, so that PR's cone ends
do not move it. The row's `d` is ten times ε, the escalate bound
itself, and the margin is `1.6e-16` short of it. Not traced: which
change put the end rule in front of the axis reading.

## The flat cone thinner than the contact reader reads

`self_intersection_proves_injectivity::a_flat_cone_thinner_than_the_contact_reader_reads_is_refused_at_interval_turned`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs:876`) pins
a `SliverJoin` at `k = 25`, and at 1e-6 the cone builds. The fixture's
height is `k·ε`, and the refusal it pins was measured over `k` at
ε 1e-9 alone
(`work/embedsmooth/a-turned-flat-cone-at-interval-is-refused-sliverjoin-by-the-contact-readers-touch.md`).
A build is the better answer, so what is to be read again is the pin.

## Done when

Each row states its answer at 1e-6 and is green there.
