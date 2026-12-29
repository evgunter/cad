---
id: trig-over-builds-the-half-angle-cosine-bracket-beside-spread-cos
kind: issue
title: trig_over builds the [1 − d²/2, 1] cosine bracket inline beside spread_cos, with a different cutoff
status: open
opened: 2026-12-13
priority: P4
cost: E
---

`crates/geom-brep/src/props/trig.rs`: `trig_over` builds its range cosine `[1 − d²/2, 1]` inline (whole circle past `d = 3`), while `spread_cos` builds the same bracket with a cutoff at `h = 1.5`. One builder would serve both. Found by PR 8835's reviewer R2; it predates that PR.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
