---
id: a-reading-dropped-by-detached-stays-on-the-symbolic-layers-decision-log
kind: issue
title: A reading dropped by detached or unlogged stays on the symbolic layer's decision log, and the sites that drop one do not say so
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found in PR 10148's fix pass (2026-12-23), where it kept `revalue_boss_union`
and `revalue_plate_param` red.

A node's decisions reach five records. Which door drops which:

| record | `k_stats::unlogged` | `k_stats::detached`, dropped | `k_stats::trial` |
|---|---|---|---|
| verdicts | dropped | dropped | dropped |
| escalations | dropped | dropped | dropped |
| marks | dropped | dropped | dropped |
| K samples | kept | dropped | dropped |
| the symbolic layer's (its decision logs, its node state's registrations and counts) | kept | kept | dropped |

So a search whose probes are argued to be no question of the body, and which
is run under either of the first two, still leaves them on the symbolic log.
`editor-core`'s `revalue_corpus` reads that log and holds that no decision on
it escalated.

`curve_face/store.rs`'s `Stored::part_about` was the one PR 10148 mended.
These production sites run a reading under `detached` and drop its recording.
**Read off the code; whether any leaves an undecided reading on a document is
not measured**, and after that PR no `revalue` row shows one:

- `geom-brep/src/contact.rs`, about 1226 to 1250: a queue of pieces,
  classified and halved. The nearest in shape to the one mended.
- `topo/src/cell_region.rs`, `derived`, and `topo/src/offset_axial.rs`, the
  supports of a cap: one reading each, its outcome used.
- `geom-brep/src/locus.rs`, about 380: a reading asked again for what it
  decided.
- `geom-brep/src/edge_nurbs.rs`, about 2775 and 2788: ends read again to name
  a refusal or its margin.
- `geom-brep/src/pcurve_cache/projected.rs`, about 4328: which piece is named
  as the lowest.
- `editor-core/src/eval/wire.rs`, `written_loops`, and `eval/mod.rs`, about
  7509: loops drawn for a refusal's payload.

The `unlogged` sites are the ledger's (`docs/predicate-dimension-audit.md`).
F37's (`Span::pieces_near`) is a search too. They are not gone through here.

**What closes it.** For each site, whether the reading is the node's. Where
it is not, `trial`, with nothing symbolic made inside it getting out; a trial
copies the open node's registry, so a hot site owes its cost. And a sentence
in the docs of `detached` and `unlogged` that says the symbolic log is not
theirs.
