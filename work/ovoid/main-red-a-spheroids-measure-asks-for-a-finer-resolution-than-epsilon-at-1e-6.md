---
id: main-red-a-spheroids-measure-asks-for-a-finer-resolution-than-epsilon-at-1e-6
kind: issue
title: Main red at 1e-6: a spheroid's body is measured to 1e-9 whatever epsilon is
status: closed
opened: 2026-12-26
priority: P2
cost: E
closed: 2026-12-27
---


`a_spheroid_face_refuses_by_its_kind_at_rest::a_spheroids_body_is_crossed_and_compared_by_no_door_yet`
is red at ε 1e-6 (hosted run 51992622532, topo and sweep's fast set, one red of 10,367):

    crates/sweep/tests/a_spheroid_face_refuses_by_its_kind_at_rest.rs:266:61:
    the closed forms read it: "ResolutionFinerThanEps { resolution: 1e-9, eps: 1e-6 }"

The row measures the body to a fixed resolution of 1e-9 m, and the door refuses one finer than ε. It
passes at the default ε and at the least.

**Closes when** the row measures to a resolution that ε allows.

**Closed 2026-12-27** (PR 10460): the row measures to the larger of 1e-9 m and ε.
