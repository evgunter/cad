---
id: the-tier-gates-xsplit-control-imports-with-four-faces-merged-since-7941
kind: issue
title: Since PR 7941 merges coplanar faces at import, tier_gate's iso-rect xsplit control ships 14 faces where its table says 18
status: open
opened: 2026-12-02
priority: P1
cost: E
---

Filed by GREEN U27 (PR 8085), from GREEN's main-red row for the tier
gate
(`main-red-tier-gate-halfcap-eps6-refuses-at-the-last-bit-of-its-recorded-margin`).

## Measured

At `CAD_TOLERANCE_EPS=1e-6`, `step-import`'s
`tier_gate::every_corpus_import_passes_the_shared_gate` (slow set) stops
on `iso-rect/xsplit.step`. Probe run 47049820759, on main `d21a7a0eb7`:

> tests/fixtures/iso-rect/xsplit.step @ eps file: census (solids, shells, faces, edges, vertices) — a shipped body missing entities the file states is a silent loss, and a missing SOLID is also a solid the per-solid gate never saw
>   left: (1, 1, 14, 36, 24)
>  right: (1, 1, 18, 40, 24)

The shipped body has `cross`'s census: xsplit's rectangular sub-faces
are merged. At the default ε the gate stops earlier, on `halfcap_eps6`
(IMPORTGATE's `the-tier-gates-table-quotes-float-digits-an-ulp-moves`),
so whether xsplit fails there too is not read.

## Cause: the merge, not bisected

The 12-02 nightly (46817639255, `0bc2bfd6e2`) passed xsplit at 1e-6 and
stopped later, on `poleband_eps12`. `641b6f38f1`, PR 7941 ("tier 3
checks maximal faces; the half revolve and the import merge to comply"),
landed after it. That PR changes `crates/step-import/src/assemble.rs`
so the import merges coplanar faces, and it re-took one census row in
`tier_gate.rs` but not xsplit's. The gate's slow row ran only at the
default ε on that PR, where it stops on halfcap first.

## Held

Since PR 8085 the row is `test_utils::pinned_red::row` at 1e-6 on this
census (and at the default ε on halfcap's margin).

## Owed

If the merged body is what the import should ship, re-take xsplit's
census (and the comment above it that calls xsplit "the same solid as
`cross` authored with rectangular sub-faces") and lift the 1e-6 pin.
