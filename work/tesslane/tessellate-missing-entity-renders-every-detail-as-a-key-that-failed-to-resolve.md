---
id: tessellate-missing-entity-renders-every-detail-as-a-key-that-failed-to-resolve
kind: issue
title: mesh: TessellateError::MissingEntity and ::Triangulation each render unlike causes with one sentence
status: open
opened: 2026-10-13
priority: P3
cost: M
---


## Finding

`TessellateError::MissingEntity`'s `Display` (`crates/mesh/src/types.rs`) renders every `what` as "a key the body's own topology references failed to resolve ({what}) — ... the input is corrupt". Its raise sites cover other causes: a polygon of fewer than three points (`curved.rs` "degenerate curved boundary", `trimmed.rs` "degenerate trimmed boundary"), router defects that are kernel bugs (`walk.rs` "non-iso trim carrier reached the iso-rectangle walk (router defect)", `trimmed.rs` "trimmed router fired without a trim carrier"), a chart that does not exist (`curved.rs` "curved chart"), memo/cache misses (`memo.rs`, `tessellate.rs` "edge chords", `nurbs_cert.rs`), and `LoopEdgesError::Corrupt` forwarded from `topo::props::loop_edges` ("empty loop", "broken half-edge cycle" — walks that did not close).

Same shape as band's `BodyNotIntact` (fixed by PR 5021 with a typed `Breach`): give the variant a typed cause and render by it, or split the sites to the variants that state their cause. Found by that PR's §5 sweep.

## Moved to TESSWORD (tessellation refusal words, mesh docs and contract hygiene) (2026-10-28)

Cut out of TESS by its semantic-seam split (`work/README.md`, Track size) when TESS measured 146 budget points against 30. Moved by `git mv`; the id and body are unchanged.

Moved from TESSWORD to TESSLIE on 2026-11-20, by `git mv`, when TESSWORD merged into TESSLIE: TESSWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one TESSLIE carries.

2026-11-20 (`tesslie/empty-patch`, PR 7196): `trimmed.rs`'s two "degenerate trimmed boundary" sites are gone. A loop of fewer than three points cannot occur any more: the chord pass's short-loop floor raises a short loop's edges until it has three. A loop of no signed area is decided by the constraint pass's parities: `BoundaryBoundsNoRegion` if the loops bound nothing, else `TrimLoopOrientation`.

## Merged from `triangulation-names-nine-raising-sites-with-one-sentence` (2026-12-24)

`TessellateError::Triangulation { face }` has the same shape. Its sentence was widened since to list every cause at once ("a point or a boundary constraint", or a placed point landing on a vertex, a side or a crease), so it is no longer false, but a refusal still cannot say which fired. The kinds, at sites in `trimmed.rs`, `planar.rs` and `join.rs`:

- spade refused a point (NaN, or past `MAX_ALLOWED_VALUE`);
- a boundary constraint would cross another;
- the lane's own rules: a crease through a boundary point, a placed point on an existing one.

Done when each kind is its own typed cause and its sentence says what that site decided.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
