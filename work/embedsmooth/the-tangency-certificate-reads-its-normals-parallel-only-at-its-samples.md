---
id: the-tangency-certificate-reads-its-normals-parallel-only-at-its-samples
kind: issue
title: The TangentIntersection certificate reads the faces' normals parallel only at its samples, so a small-angle crossing between them passes
status: closed
opened: 2026-12-15
priority: P1
cost: M
closed: 2026-12-20
---


## What

The `TangentIntersection` certificate (`crates/geom-brep/src/certify.rs`)
reads the faces' normal parallelism (`sin_theta`, `folded_parallelism`,
`named_by_parallelism`, around `certify.rs:6088`) only at its samples.
Between samples it reads the witness limb and the touch `r₁ − σr₂`, which
are incidence checks, and the κ_rel tube, which proves the contact is
unique, not that the normals stay parallel. Two faces that touch at the
samples and cross at a small angle between them pass all three. C7's
wording that the certificate holds tangency "with C2's hull bounds and
tube between samples" (`crates/geom-brep/README.md`) claims more than
this proves.

Found independently by both designers of the span fork (2026-12-15,
`work/embedsmooth/log.md`); read in `certify.rs`, not probed. The fork's
answer decides the remedy: both designers put the first-order contact
class over the span in one whole-edge reader the certificate would call.

## Owed

A probe (a tangency certificate passing a pair that crosses between its
samples), then a first-order argument over the span, or C7 narrowed to
what is proven.

**Closed 2026-12-20 by PR 9514.** The certificate's contact is now read
by the whole-edge reader (`certify::edge_contact`). What remains is an
unread edge, which still passes on its samples. That case moves into
`an-unread-edge-is-left-unmarked-not-refused-at-rest`, whose refusal
patch adds `CertifyError::ContactUnread`.
