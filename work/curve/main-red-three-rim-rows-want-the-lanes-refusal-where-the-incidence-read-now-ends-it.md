---
id: main-red-three-rim-rows-want-the-lanes-refusal-where-the-incidence-read-now-ends-it
kind: issue
title: Main red: three rows of a rim standing off its wall want the lane's refusal, and the edge now ends on its incidence read
status: open
opened: 2026-12-26
priority: P1
---

Red at ε 1e-9 on a tree with main merged at 2026-12-26 20:00 UTC, green on
the same rows before PR 11579 (`edge refusals end on the strongest thing a
wall shows`), whose change to `run_checks` (`crates/geom-brep/src/certify.rs`)
makes the refusal `CertifyError::Incidence`. Read from the refusals and the
two dates; main was not bisected.

| Row, in `crates/geom-brep/src/pair_section/spline_implicit/` | Pose | Read |
| --- | --- | --- |
| `rest_rows::a_carried_rim_arc_certifies_at_rest_and_refuses_once_a_surface_stands_off_it` | the sphere at s = 0.01, the wall a thousand ε off | `Incidence`, decided |
| `rest_rows::the_stand_off_is_decided_on_the_runs_band` | the cylinder, the partner 1.25 ε off | `Incidence`, undecided |
| `rim_rows::a_rim_within_eps_of_its_partner_certifies_on_either_side` | lean 0.06, 1.5 ε off | `Incidence`, undecided |

Each still refuses, and by the right side of the band; the rows match on the
lane's own words (`PlaneNurbsRefusal::Limb`, `WallImage`).

## Done when

The three rows pass at every ε of the run, reading the refusal an edge now
ends on.
