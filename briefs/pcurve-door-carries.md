# Unit brief — the pcurve door, second slice: a row holds its certificate as the scalar's `Carries`

**Branch** `scalar/pcurve-door-carries`, from base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c` (origin/main).
**Row** `work/scalar/the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal.md`: read it whole, above all "First slice, 2026-12-03" and its "What is left of this unit", item 1.
**Ratified text** `crates/geom-core/README.md` DL5.3 (ruled on `[ev]` PRs 7719 and 8100), `docs/DUAL-DESIGN.md` DL3, `crates/geom-brep/README.md`'s edge-door paragraph.
**Precedent** PR 8168, the first slice (the bridge `geom_core::CertifyHalf` / `Real::certified` / `Real::Admits`, and tier 3's at-rest row door on it): read its body and diff first; this slice continues it in the same shape.

## Why now

Item 1 waited on the torus chart window, which read a certificate's envelope in construction. That row closed with PR 8186: the cover takes its allowance as an argument (`topo::cover::RowAllowance`) and names no certificate. Re-measure that no other construction-time reader of a pcurve certificate's fields is left (the row's "Certificate fields read outside certification"; `props/quad_lane.rs`'s reads are inside a lane).

## What this slice must make true (item 1)

1. `PcurveCache` holds its certificate as `T::Carries<record>` (the certificate with its support); `certificate()` is read only on a certifying trait.
2. Each certify door is a half: `certify`, `certify_projected`, `certify_fitted`, `certify_general`, `certify_stated_image`, `restated`. `certify_walked` and the other generic callers reach them through `T::certified(..)?` (the gate `scripts/gates/certify-half-refusals-propagate.sh`).
3. The certification a dual still runs goes: tier 3's `derive_face` → `certify_walked<T: Decide>` → `PcurveCache::certify` on a face missing rows, and the mint's own. `PcurveCache::recertify`'s `T: Decide` with an `Option` lane closes with this item.
4. `Real::Carries` takes `Clone` records (the support is an `Arc`).

Not this slice: items 2 (the derive doors take no incidence read), 3 (`Pcurve::Fitted`/`General` hold `T::Admits`), 4, 6, and the dual rows beyond those item 1 itself turns over. Item 5's rows that this slice turns over move with it, each stated in the PR body.

## Coupled lanes running now (announce the seams in your PR)

- `scalar/edge-door-folds-into-the-bridge` also changes `Real::Carries` to take `Clone` records (`LocusCertificate` holds an `Arc`). Make that change as one small separate commit early, push it, and keep it minimal (the bound on `Carries`, `CertifyHalf::Record`, `carried` / `held` / `uncertified`, the impls), so whichever lane lands second merges trivially.
- `scalar/a-pick-decides-what-is-built` rewrites the three sites where a certificate's verdict selects a construction (`topo` `pcurves/mint.rs` `nurbs_iso_derive`'s arc-rim fallback; `geom-brep` `pcurve_cache/certify.rs` `row_certifies` / `pair_row_certifies` / `side_row_certifies`; the iso schedule's measured step). In this slice spell those sites through the bridge with their behaviour at certifying scalars unchanged (at a dual the pick stands, as DL5.3 says) and do not redesign them; expect a conflict there, and the sibling's rewrite is the one that stands.
- `scalar/iso-reading-class-zero` changes `chart_iso_family`'s `IsoReading::zero` and `topo/src/boolean/edge_join.rs`.

## State in the PR body

What a dual holds and runs, before and after (as PR 8168 did); every row whose expectation moved and why; any construction-time reader of a certificate you found and what you did with it. Measurement 4 (the dual corpus, row for row) only if it is cheap here.

## Stop and report if

holding the certificate as `Carries` needs something the ruled text does not settle: a construction-time reader of a certificate's measured numbers other than the cover, or a door whose dual side is not "runs nothing, holds `Uncertified`".
