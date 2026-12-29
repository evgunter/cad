---
id: main-red-a-carried-nodes-chord-is-undecided-at-1e-6
kind: issue
title: main-red: a carried node's arc is not certified at rest at ε 1e-6, its transversality margin in the band
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11095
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

## Closed, 2026-12-25

The row asked at a size that this ε does not decide. The surfaces cross at an
angle that falls to nothing at the node, and the tenth's sample nearest it has
a margin of about 3e-4 of the wall whatever the scale, so a wall of 0.01 reads
in the 1e-6 band. The smallest wall is now `max(0.01, 5e4 ε)` across.

It came in with PR 10717 because the crossing is asked over the edge's own
span since. Before, the row handed the door the section's whole net for the
tenth, and the door sampled the whole net. No body held such an edge: the
Boolean stored the net cut to the chord. On that PR's first parent the cut net
of the same tenth refuses at 1e-6 with the same margin, 9.373352485e-6 at
sample 29, so no chord of a body reads worse than it did.
