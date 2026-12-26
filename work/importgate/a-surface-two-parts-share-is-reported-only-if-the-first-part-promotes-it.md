---
id: a-surface-two-parts-share-is-reported-only-if-the-first-part-promotes-it
kind: issue
title: step-import: a spline surface that two parts share is promoted without a record where only the later part's uncertainty promotes it
status: closed
opened: 2026-12-25
closed: 2026-12-26
pr: PRNUM
priority: P3
cost: E
---


Found by inspection in a code-quality scan; not run.

## What

Each part of a file is read at its own ε_in, and what a surface was read as
is dropped where the band moves (`Resolver::read_at`,
`crates/step-import/src/entities.rs`, clears `interpreted` and
`partial_promotions`). `promotions_reported` is not cleared there. It holds
every surface id whose reading was reported, and `Resolver::face` puts an id
in it at the first face citing the surface, whether or not that reading had
anything to report.

So where two parts with different uncertainties cite one spline surface, and
the first part's band is too fine to promote it, the first face marks it as
reported with nothing said. The second part reads it again, promotes it (or
heals a collapsed side), builds its faces on the analytic surface, and the
ledger has no `SurfacePromotion` or `CollapsedSideMadeOne` for it. The
ledger's rule is that a promotion is never silent.

The bodies are not affected.

Curves do not have this: `curve_promotions` is written wherever a reading
promotes, so a promotion by either part leaves its record, and
`promotion_carried` keeps it while any edge holds an analytic carrier.

## What would close it

Clear `promotions_reported` in `read_at` with the other two, so each band's
reading is reported against its own first face. A row: two parts citing one
near-planar spline surface, the finer first, the ledger naming the
promotion; and the same with the parts the other way round.

- 2026-12-26 — Closed by PR PRNUM: the same cause: what is kept of a reading is now dropped in one place (`Resolver::read_in`) where the unit or the band moves, what was reported of it included.
