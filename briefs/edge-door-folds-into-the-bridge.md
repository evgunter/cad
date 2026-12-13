# Unit brief — the edge door folds into the certify bridge

**Branch** `scalar/edge-door-folds-into-the-bridge`, from base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c` (origin/main).
**Row** `work/scalar/the-edge-door-folds-into-the-certify-bridge.md`.
**Ratified text** `crates/geom-core/README.md` DL5.3 (as ruled on `[ev]` PR 8100); `crates/geom-brep/README.md`'s edge-door paragraph ("the scalar's policy names what its edges carry"), which you re-word with the change: it describes code that moves and decides nothing new, so quote it before and after in the PR body.
**Precedent** PR 8168 (the bridge `geom_core::CertifyHalf` / `Real::certified`, and tier 3's at-rest row door on it), PR 5689 (the edge door as a policy method).

## What must be true

Attach is `EdgeCurve::mint` followed by `T::certified(<the edge's checks over the minted edge>)?`, the minted edge the one source of the read spec, check 2's turn and the canonical description (no second derivation in `certify_carrying` → `run_checks`). The locus certificate moves inside the held record (no `Option` a dual answers `None` to). A dual's reattach runs nothing. `minting_attach`, `minting_reattach` and `EdgeCurve::uncertified` go, and with them the per-scalar bodies in `topo/src/policy_lane.rs` if nothing else needs the policy method.

## Measure and state in the PR body before it lands

- At a certifying scalar the mint's refusals now come before the endpoint pins (check 3) and the stated image's bound, so an input that fails both reports a different first refusal: find who matches on the kind (tests, `pncad-py` tags, recourse rosters, `Display`) and say what moved.
- A dual loses the re-mint refusal on reattach: say which rows pinned it.

## Coupled lanes running now

- `scalar/pcurve-door-carries` also changes `Real::Carries` to take `Clone` records (the pcurve record's support is an `Arc`, as `LocusCertificate` holds one). Make that change as one small separate commit early, push it, and keep it minimal (the bound on `Carries`, `CertifyHalf::Record`, `carried` / `held` / `uncertified`, the impls), so whichever lane lands second merges trivially.
- `scalar/a-pick-decides-what-is-built` edits `geom-brep/src/pcurve_cache/certify.rs`'s `row_certifies` family; you edit the edge's `certify.rs` checks. Mind the file names.
