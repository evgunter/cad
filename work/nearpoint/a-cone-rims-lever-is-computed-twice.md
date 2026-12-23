---
id: a-cone-rims-lever-is-computed-twice
kind: issue
title: A cone rim's lever is computed twice
status: open
opened: 2026-12-23
priority: P2
cost: E
---

`props/curved.rs`: `require_cone_circle` forms the lever of its circle's
cover, and the boundary walk that calls it forms the same one again for the same
edge. PR 9823 binds it once on the cylinder, sphere and torus arms, where it
was 11% to 17% of `revolve` and `validate`; the cone arm was left because its
two readings are in two functions. The daily counts have no cone body, so
the gain is not measured.
