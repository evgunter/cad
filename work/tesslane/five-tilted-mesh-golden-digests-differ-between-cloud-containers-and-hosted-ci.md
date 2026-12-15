---
id: five-tilted-mesh-golden-digests-differ-between-cloud-containers-and-hosted-ci
kind: issue
title: Five tilted-cylinder mesh golden digests are red in two cloud containers and green on hosted CI at the same commits; [determinism] says same build and inputs give the same bytes, and the cause is not traced
status: open
opened: 2026-12-15
priority: P1
cost: M
refs: [an-inherent-f64-transcendental-has-no-gate]
---


Found on 2026-12-15 by two lanes in two cloud containers, on two branches, independently. Neither found the cause, and none is offered here.

## What

`crates/mesh/tests/d9_mesh_goldens.rs` pins a digest of the mesh of each corpus body at each δ (`every_corpus_body_meshes_to_its_committed_digest`) and digests the same bytes at one and four threads (`the_corpus_digests_the_same_bytes_at_one_and_four_threads`). Five body/δ pairs are red in both rows in a cloud container: `tilted_above` at δ 0.1 and 0.01, `tilted_below` at δ 0.1 and 0.01, and `wide_tilted_above` at δ 0.0393. Hosted CI and the nightly are green on the same commits.

`docs/DESIGN.md` `[determinism]`: "Same build + same inputs → bit-identical outputs", with transcendentals through the pure-Rust `libm` crate because "system libm differs across platforms in the last ulp — enough to flip a marginal predicate". Either the two builds are not the same build in a way that is allowed to matter, or something on the path to these five meshes reads the machine.

## Evidence

- **The reviewer of PR 9312** (its report, claim 11): the five pairs are red with the SAME digests at that PR's frozen head `2eaba27a07`, at its base `671265c43b` and at main's merge-base `adb627477f`, at ε 1e-9, in a debug build. So no change on that branch moves them, and main's code is red in that container.
- **The implementer of PR 9299** (its report of 2026-12-15 01:30Z): the same test fails in its container on `232429d94a` with no edits applied, where hosted CI's `test (kernel)` passed it on that head. It notes that its container's host changed when its worker restarted. Its earlier run of the `mesh` `ci` profile in the same session, before the restart, reported no failure (its report of 00:25Z: 3540 of 3540 on mesh, stl and sweep).
- Hosted CI on `1121ca3005` (PR 9299), read by the orchestrator from the job log: `test (kernel)` passes 14,972 rows at the default ε and at 1e-6, the goldens among them.

Not established: whether the two containers produce the same wrong digests as each other; which positions or triangles differ; whether a release build differs too; what differs between the hosts (CPU features, the C library's version).

## Where to look first

The five are the bodies cut by a tilted plane, whose section edges are ellipses. `an-inherent-f64-transcendental-has-no-gate` (P3) records that only `atan2` is held to the pure-Rust `libm` by a gate, and that an inherent `f64` call (`x.sin()`) compiles silently and goes to the platform's library. A C library may choose such a routine by the CPU it finds, which would fit a container whose host changed. Whether any such call is on this path is not known. A first experiment that needs only a failing container: break on the platform library's `sin`, `cos`, `atan2`, `fma` and their kin while the `tilted_above` row runs, and re-run with the C library's CPU dispatch masked to see whether the committed digest comes back.

## Done when

The cause is named from a trace, the read that depends on the machine is gone or the difference between the builds is shown to be one `[determinism]` allows and the test says which builds it pins, and the five pairs are green in a cloud container and on hosted CI.
