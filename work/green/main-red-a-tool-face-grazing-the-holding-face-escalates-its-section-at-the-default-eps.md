---
id: main-red-a-tool-face-grazing-the-holding-face-escalates-its-section-at-the-default-eps
kind: issue
title: Main red: a tool face grazing the holding face escalates its section coincidence at the default ε, where the row wants it built
status: open
opened: 2026-12-23
priority: P2
cost: E
---

## Finding

`sweep::all a_pierce_held_in_a_curved_face::a_tool_face_grazing_the_holding_face_decides_or_refuses_and_never_ships_a_wrong_body`
(slow set) fails at the default ε on main `d21f3d54a0` (2026-12-23), at its
pose `β = 79.9°, φ = 89.9°`, the union with the held operand first. The row
wants the body built with no finding; the op refuses

```text
Escalated { decision: Coincidence(Section, Moot), diag: Indeterminate { margin:
Enclosure { lo: 4.31e-14, hi: 2.456e-8 }, band: { zero: 1e-9, .. } } }
```

Which commit turned it is not traced.

## Reproduce

```
cargo test -p sweep --test all -- --exact \
  a_pierce_held_in_a_curved_face::a_tool_face_grazing_the_holding_face_decides_or_refuses_and_never_ships_a_wrong_body
```
