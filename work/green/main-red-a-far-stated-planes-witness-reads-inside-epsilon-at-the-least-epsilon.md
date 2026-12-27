---
id: main-red-a-far-stated-planes-witness-reads-inside-epsilon-at-the-least-epsilon
kind: issue
title: Main red (ε 1.37e-12): a_far_stated_planes_in_band_reading_refuses_on_its_section's first witness reads inside ε, so the row stops on its own premise
status: closed
priority: P2
cost: C
opened: 2026-12-27
refs: [11713, 11758]
closed: 2026-12-27
---


`crates/sweep/tests/a_vertex_on_a_grazing_plane.rs:529`,
`a_far_stated_planes_in_band_reading_refuses_on_its_section`, first asserts
that its witness's reading lies between ε and Kε. At ε = 1.37e-12 the witness
`(ψ 3e-5, l 1)` reads `-8.82e-13`, inside ε, so the row fails there and says
nothing of the refusal that it is about. The reading is a few ulps of rounding
over `sin ψ`, so any change to how the plane's normal is rounded can move it.
At 1e-9 the row passes, and at 1e-6 it lists no witness.

Found by the gate of PR 11758 (run 52043713279). It is not that PR's: run on
main at `e7b0488063c` it is red with the same reading to the last digit, and the
gates of PR 11699, which changes no Rust (run 52032992201), and of
`lathe/elliptic-cylinder` (run 52036875639) are red on it with the same two
other rows, both filed (`main-red-a-chord-sites-fixed-offset-is-inside-the-band-at-1e-6`,
`main-red-a-spheroids-measure-asks-for-a-finer-resolution-than-epsilon-at-1e-6`).

**The likely cause, not bisected**: PR 11713 (`57c015e2e1b`) rewrote how a unit
direction is stored, and touched `split_plane`'s fixture, which states this
plane.

**Done** when the least ε's witnesses read in the band again, picked so that
one more ulp does not move them out of it.

## Resolution (2026-12-27)

The least ε's witnesses are `(ψ 5e-4, l 23)` and `(1e-2, 482)`. They read
-6.4e-12 and -6.7e-12, and stay between ε and Kε when any one stored number
of the plane moves by an ulp. Both refuse on their section with that reading.

PR 11713 made the failing reading better. The plane as stated passes the
vertex by -8.82e-13 over `sin ψ`, worked at 60 digits, and that is what its
stored normal reads now. The normal divided by its rounded length, as before,
reads -1.70e-12. At the other old witness, `(3e-4, 30)`, it is the other way
round: -2.2e-12 as stated and before, -8.7e-12 now. Each is one ulp's
rounding of the normal, over 30 m.
