---
id: main-red-the-collapsed-class-digest-moved-on-2026-12-24
kind: issue
title: main red: the collapsed class's mesh digests are not the pinned ones
status: open
opened: 2026-12-24
priority: P1
cost: E
---


`mesh trimmed::collapsed_rows::the_class_meshes_to_one_digest_at_every_eps`
(`crates/mesh/src/trimmed_collapsed_rows.rs:595`) fails on main at
`52da9c6e1b`, at the default ε and δ = 1e-2. The eleven digests that it reads:

    7280b0aaa2c6f48a 31e986332feeb8c4 8dae5c35b89e6abb 83bdf2fa2ba6b96a
    a81221f718fce776 5a194c219b1636bd 2c6f7c0d2fd566bf ae226cab820ab8a4
    964397bd4052f0d0 758d081e2182e9dd 7905cf3cf8213d2f

PR 10211's hosted slow set (job 159136080962) is red on the same row with the
same first six digests, so that PR does not move them. The test is in the ci
slow set, so no gate ran it on the merge that did. That merge is not traced,
nor whether the triangles moved for a reason that the pin should follow.
