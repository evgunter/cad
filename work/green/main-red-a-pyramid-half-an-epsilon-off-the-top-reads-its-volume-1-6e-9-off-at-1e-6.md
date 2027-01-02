---
id: main-red-a-pyramid-half-an-epsilon-off-the-top-reads-its-volume-1-6e-9-off-at-1e-6
kind: issue
title: A pyramid half an ε off the top reads |y − x| + |x ∩ y| 1.6e-9 off |y| at ε 1e-6, past its row's bound
status: open
opened: 2027-01-02
priority: P2
cost: E
---

`crates/topo/tests/a_vertex_read_by_two_sector_passes.rs`
`a_partner_tipped_off_the_face_builds_sound_or_refuses_typed_at_every_pose`
(topo's slow set) panics at `CAD_TOLERANCE_EPS=1e-6`, in `builds_or_refuses`:

```
continuing the lying pyramid's face, the pyramid lying 0.5ε off the top, at rest:
|y − x| + |x ∩ y| 6.01140066123199, want 6.011400662873688
```

It passes at the default ε. It is main's: with the Boolean's pairing by the
material switched off and main's own version of the file, the row gives the same
number to the last digit (CLEAVETAIL, 2027-01-02, on main at
`1968fa25bf7`).

The likely cause, not traced: the scene's faces stand 0.5ε = 5e-7 apart, and the
operation reads them as one, so a volume may move by that times a face's area.
The row allows `1e-9` at every ε. If so the bound is what is wrong, and it should
be derived from ε and the faces' areas.

## Done when

The row passes at 1e-6 with a bound that is derived, or the 1.6e-9 is traced to
something else and filed as that.
