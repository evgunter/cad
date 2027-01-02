---
id: main-red-every-edge-of-a-rounded-pocket-escalates-its-face-trims-at-interval
kind: issue
title: "main red: every edge of a rounded pocket, filleted at the interval scalar, escalates on FaceTrims where it used to build"
status: open
opened: 2026-12-29
priority: P1
cost: E
refs: [11205]
---

The slow row
`sweep::all band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`
fails on main at `8190c71aa1` (ε 1e-9, about 32 s), and alike on the branch of
PR 11184 with that main merged in:

    every edge of the rounded pocket on the grid, at Interval: every edge
    fillets, got BlendRefusal { verb: Fillet, error: Escalated { site: Chain,
    decision: FaceTrims, source: Indeterminate { margin: Enclosure
    { lo: -0.10000000000001646, hi: 0.9174122298434175, .. } .. } } }

At `f64` the same request passes. It passed at `Interval` too when it was last
run on 2026-12-26, with PR 11205 on main (`FaceTrims` is its decision). So a
later merge widened what the decision reads, and which one is not known. The
row is in the slow set, so no hosted run of a PR sees it.

What a user meets: nothing at `f64`. At the interval scalar the fillet of
every edge of such a pocket refuses for a margin a metre wide.

**What would close it**: the enclosure of the reading is as narrow as the
sizes it is made of, or the decision reads a form that keeps it so. Bisect the
merges between the two dates first.
