---
id: a-cone-wedges-departure-certificate-depends-on-where-its-angle-starts
kind: issue
title: The departure arm certifies a cone wedge or refuses it by where the wall's angle starts in its chart
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [the-departure-arm-refuses-valid-bodies-at-the-merged-gate, cone-nappe-is-decided-in-five-places]
---

Found by HONEONE's `honeone/one-nappe`, which turns a narrowing revolved wall's cone to run into the wall. A refusal, and no wrong answer.

`clearance::embedded` on the union of a cone's wedge (radius and height 1, revolved about `y` through `θ`) and the box `[−0.3, 0] × [0.95, 1.2] × [−0.3, 0.3]` at its tip (`crates/sweep/tests/a_cone_apex_on_a_plane_through_it.rs`, `a_wedge_cut_along_two_rulings_through_its_apex_refuses_two_apex_vertices`), and on the same body turned over in height, both ways round, at 1e-9. *Refused* is `Uncertified` at `CertificateArm::Departure`, 40 levels spent, on the wall and a plane that share the apex or an edge at it:

| `θ`, tip | before the turn (`a40d4481c5`) | after it (`e7fda7f1bf`) |
|---|---|---|
| 5.5, 5 and 6, tip up | embedded, both ways round | refused, both ways round |
| 5.5, 5 and 6, tip down | refused, both ways round | refused, both ways round |
| 4, tip up | embedded, both ways round | embedded one way, refused the other |
| 4, tip down | embedded one way, refused the other | embedded one way, refused the other |

Before the turn the wall with its tip up stood at `v < 0`, its angle starting at `u = π`; every other wall here stands at `v > 0` and starts at `u = 0`. So the certificate goes with the chart and not with the body. At `θ = 4` and `v > 0` it goes with the way round alone, so the angle's window matters and not only the side of the apex: a window that starts on the period's own seam is the first thing to look at. The refusing cell has not been traced.

The test pins the refusal until this closes. **What would close it:** the four bodies at each `θ` read alike, embedded, and the test asks for that again.
