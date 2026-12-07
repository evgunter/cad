---
id: plane-lines-cite-the-partings-own-row
kind: issue
title: A line parted on a plane cites its deciding records, not the parting's own row, until editor-core can name a result cell
status: parked
opened: 2026-12-07
priority: P2
cost: M
blocked_on: [editor-core-cannot-name-a-partings-result-cell-row]
refs: [the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record]
---

Found by PR 8628's review (finding A).

## What

A line the Boolean parts on a plane reaches the parting through its own
margin-backed decision. `holding` reads the carrier on the plane by the
curve × face pose (`Coincide::EdgeOnPlane`) and holds `Placed::On(lies)`,
the same kind of reading `edge_on_face` mints a row for on an arc or on
a curved floor. PR 8628 still records such a line's two edges citing its
deciding records instead (`crates/topo/src/boolean/slit.rs`
`line_backing`): its edge-on-face record, or both its ends decided ON.
That is because a row keyed in result cells panics editor-core
(`editor-core-cannot-name-a-partings-result-cell-row`).

## Owed

Once a result cell can be named, every parting cites its own row:
- a plane line gets a `LineOnFace`-style row, beside `ArcOnFace` (the
  curved-floor `LineOnCurvedFace` becomes that one site);
- the record cites that row plus any edge-on-face record;
- the pin checks that the row's margin is the reading's (PR 8628's WIP
  `d3ccd8ad61` had it: a mutant writing `MarginDiag::value(0.0)` went red
  on the keel's flipped-and-turned pose).

This retires `line_backing`, `LineBacking::Structure` and
`EdgeInFaceGap::Unbacked`.

`Structure` leaves the two edges of a chord with both ends on the face's
own loops, and no record of any kind, **unrecorded**. So the census
exemption's removal (HELDRECORDS step 3) needs this row, or another
answer for `Structure`, scheduled by then.

## Citations (at `ef2df52531`)

- `crates/topo/src/boolean/slit.rs:835` `line_backing`, `:822`
  `LineBacking::Unbacked` (with `Structure` beside it), `:289`
  `EdgeInFaceGap::Unbacked`.
- `slit.rs:1848` `holding`, its `Placed::On(lies)` arm at `:1877`.
- `slit.rs:3019` `edge_on_face`.
- `crates/topo/src/census.rs:6662` `ee_collinear_lane`, the exemption.
