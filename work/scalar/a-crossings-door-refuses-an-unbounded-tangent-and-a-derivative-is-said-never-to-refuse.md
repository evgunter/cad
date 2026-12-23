---
id: a-crossings-door-refuses-an-unbounded-tangent-and-a-derivative-is-said-never-to-refuse
kind: issue
title: At a dual, the door that stores a crossing refuses a tangent with no bound, where ERROR-DESIGN E9 says that a derivative never refuses
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found while the touch of two curves was being settled (`a-stored-meeting-keeps-its-tangent`).

**Two ratified pages disagree.**

- `crates/geom-core/README.md`, DL5.2: of a crossing's door at a dual: "Where the tangent has no bound it refuses (DL3)". `StoreRefusal::FlatSlope` is that refusal (`crates/geom-brep/src/curve_face/store.rs`), and four readers in `topo` pass it on (`splitting/classify.rs`, `boolean/reduce.rs` twice, `boolean/trace.rs`).
- `docs/ERROR-DESIGN.md`, E9: "Refusal is decided by values alone, since a derivative decides no topology. Where a derivative has no bound, as `sqrt` has none at 0, it loses exactly its uses." `docs/DUAL-DESIGN.md` DL6 ends the same way: "A tangent that goes non-real forfeits its uses and refuses nothing".

**What it costs.** A sensitivity request is one build at a dual, and the base body is copied out of it (DUAL-DESIGN DL3). So a refusal for one parameter's tangent loses the body and every other parameter's derivative, where the plain build succeeds. How often a slope that the band read as a crossing has a tangent with no bound was not measured.

**What would fix it.** E9 is the older text and the general one, and says what the user is told (`UnavailableBecause`). Under it the door hands on a tangent that is not real, and `FlatSlope` goes. Before that, check that no such tangent reaches a value or a decision. The other way is an exception to E9, stated there with its reason. Changing DL5.2's sentence changes a ratified decision, so it goes to Ev with the measurement.
