---
id: a-loop-that-meets-itself-where-no-normal-is-read-is-undecided
kind: issue
title: a loop that meets itself on a spheroid or a spindle, or at a cone's apex, is undecided for want of a normal
status: open
opened: 2026-12-26
priority: P3
cost: E
refs: [a-curved-faces-loop-that-crosses-itself-passes-tier-3]
---

Where two parts of one loop meet off a shared vertex, tier 3 reads whether
they cross or touch by the face's sectors about its outward normal there
(`crates/topo/src/loop_crossing.rs`, `normal_at`). A spheroid's and a
spindle's normal is not read (`crates/topo/src/face_normal.rs`,
`NoNormalAt::UnreadKind`), and a cone has none at its apex. The loop is then
refused undecided, `SelfMeetingUnread::NoNormal`, never passed.

So a crossing there is refused by a finding that does not name it a
crossing, and a loop that only touches itself is refused by tier 3 where on
another surface the at-rest gate would. No verb makes either.

What would close it: the closed-form normal of the two kinds. At an apex,
the order of the edges round the cone, which is a question of the chart.
