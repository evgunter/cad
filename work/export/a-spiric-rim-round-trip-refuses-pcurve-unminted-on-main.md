---
id: a-spiric-rim-round-trip-refuses-pcurve-unminted-on-main
kind: issue
title: spiric_roundtrip's spline re-import refuses Pcurve Unminted on three faces of the native cavity on main
status: closed
opened: 2026-12-06
priority: P2
cost: M
closed: 2026-12-26
---


Filed by the SHELL orchestrator, from a measurement by SHELL's `shell/section-reads-route` lane (2026-12-06).

`crates/step-import/tests/spiric_roundtrip.rs` `a_spiric_rim_exports_as_a_spline_and_reimports_at_its_volume` (slow set) fails on main at `58b3cb05`. It was run locally in a clean worktree, with no SHELL change applied, at the default ε. The native cavity's faces 4, 6 and 8 refuse with Pcurve `Unminted`. The same failure appears on the lane's branch, which does not touch the export or the pcurve lanes.

The row is not in the 2026-12-06 nightly's failure list, so main probably went red after `bc14d9ff`. It was not bisected. It was not confirmed on hosted CI either: a `probe.yml` run (`-f package=step-import -f filter='test(a_spiric_rim_exports_as_a_spline_and_reimports_at_its_volume)' -f slow=true`) settles that.

Owners by territory: ciw, exch, export, green, importgate. It is filed on EXPORT because the row's subject is the spline export's round trip; re-home it if the bisection names another program's merge.

## Closed (2026-12-26): green on main

Run on main at `53ceeca607d`, with no change applied, at the default ε
(1e-9), in a fresh build:

    cargo nextest run -p step-import --run-ignored default -E 'test(a_spiric_rim_exports_as_a_spline_and_reimports_at_its_volume)'

1 passed. No face refuses `Unminted`. What fixed it was not bisected.

At ε = 1e-6 the same row was red there for another reason: it pinned a
refusal of the census that import no longer meets
(`the-census-meeting-read-exhausts-on-an-imported-spiric-rim-at-a-coarse-band`).
The least ε was not run on main. The branch that closes this row
(`export/spiric-fourth-order`) exports at the kernel's ε and passes at
1e-9, 1e-6 and 1.37e-12.
