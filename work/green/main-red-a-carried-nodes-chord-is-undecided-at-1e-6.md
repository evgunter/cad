---
id: main-red-a-carried-nodes-chord-is-undecided-at-1e-6
kind: issue
title: main-red: a carried node's arc is not certified at rest at ε 1e-6, its transversality margin in the band
status: open
opened: 2026-12-25
---

`pair_section::spline_implicit::node_rows::a_carried_node_arcs_chord_certifies_at_rest`
(`crates/geom-brep/src/pair_section/spline_implicit/node_rows.rs:1115`) fails at `CAD_TOLERANCE_EPS=1e-6` on main at
`a1af15a715a`, and passes at 1e-9 and 1.37e-12:

    the cross at 0.01, arc 0, the node's tenth: certifies at rest:
      Escalated { check: Transversality, sample: 29, margin 9.37e-6, band (1e-6, 1e-5),
                  predicate: geom_brep::NurbsTransversality::Plane }

The cross is drawn at a hundredth of its size, and there its margin is just inside this band. Whether the row should leave
that size out at 1e-6 or expect the refusal was not looked into.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p geom-brep -E 'test(a_carried_node_arcs_chord_certifies_at_rest)'`.
