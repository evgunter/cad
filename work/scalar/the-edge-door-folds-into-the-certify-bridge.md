---
id: the-edge-door-folds-into-the-certify-bridge
kind: issue
title: The edge door folds into the certify bridge: one mint, then Real::certified, with no dual body and no second derivation
status: closed
opened: 2026-12-03
closed: 2026-12-13
priority: P1
parent: from-computed-claims-a-zero-tangent-at-a-dual
cost: M
---



From the design fork ruled on `[ev]` PR 8100 (2026-12-03, `crates/geom-core/README.md` DL5.3): both designers recommend it as its own unit, and the pcurve-door unit's resumed brief names it as not that unit's. Read from the designers' reports and the tree; nothing run.

The edge door (PR 5689) is a per-scalar method on `topo::AtRestPolicy` (`attach_edge`, `reattach_edge`) with a certifying body and a dual body per door in `crates/topo/src/policy_lane.rs`: `certifying_attach` / `certifying_reattach`, `minting_attach` / `minting_reattach`. Since PR 8100 the scalar itself carries the dual side of every certify half (`geom_core::Real::certified`, with `geom_core::CertifyHalf`), so the dual bodies are the shape DL5.3 now says no door has.

What the designers found, in `policy_lane.rs` and `crates/geom-brep/src/certify.rs`:

- **Two derivations of one edge's stored data.** The certifying path (`EdgeCurve::certify_carrying` → `run_checks`) derives the read spec, check 2's turn and the canonical description itself; the dual path (`EdgeCurve::mint` → `mint_checks`) derives them again. They agree by hand.
- **`minting_reattach` runs the mint again and keeps only its refusal**: a dual making a finding the base evaluation made.
- **`EdgeCurve`'s `locus: Option<LocusCertificate<T>>` is `None` both "on other descriptions" and "at a scalar that does not certify"**: a certificate held as an `Option` a dual answers `None` to.

Asks: attach becomes `EdgeCurve::mint` followed by `T::certified(<the edge's checks over the minted edge>)?`, the minted edge the one source; the locus certificate moves inside the held record; a dual's reattach runs nothing; `minting_attach`, `minting_reattach` and `EdgeCurve::uncertified` go.

What moves, to be measured and stated before it lands: at a certifying scalar the mint's refusals come before the endpoint pins (check 3) and the stated image's bound, so an input that fails both kinds of check reports a different first refusal (find who matches on the kind first); a dual loses the re-mint refusal. `geom_core::Real::Carries` takes `Copy` records and `LocusCertificate` holds an `Arc`, so the fold needs `Carries` to take `Clone` records, as the pcurve row's support does (`the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal`, "What is left"). The edge-door paragraph of `crates/geom-brep/README.md` ("the scalar's policy names what its edges carry") changes with it.

## Closed, 2026-12-13 (PR 9142)

Landed by PR 9142: one mint (`MintedEdge`) derives the read spec, the turn and the canonical description once; the certify half runs through `Real::certified` after the pins, so a dual runs nothing past the mint at the door or at rest, and an edge's locus is held inside its certificate. The first refusal's order is the base's (the closure row's box recourse holds). Left open elsewhere: BOXFINISH's `a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six` (what a dual's door owes the base's checks 3–6), the P2 copy-out row, and the P3 four-entries row.
