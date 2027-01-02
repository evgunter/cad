---
id: plane-lines-cite-the-partings-own-row
kind: issue
title: A line parted on a plane cites its deciding records, not the parting's own row, until a minted edge has an input spelling
status: open
opened: 2026-12-07
priority: P2
cost: M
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
The parting's own row is now spelled in input cells (PR 8687), so
editor-core names it; what keeps a plane line off it is a line the op
minted (a section edge), which the own row refuses `MintedEdge` and
`line_backing` backs by its records. That waits on a minted edge's
input spelling (`a-join-onto-an-op-minted-edge-records-no-row`). This
row stays open rather than parked on that one: the tracker refuses a P2
parked on a P3 blocker, and whether to re-band the pcert row is its
program's call.

## Owed

Once a minted edge has an input spelling, every parting cites its own row:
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
- `crates/topo/src/census.rs:6677` `ee_collinear_lane`, the exemption.

## 2026-12-07 — unblocked, not folded into `heldrecords/spell-parting`

The parting's own row is now spelled in the op's input cells
(`crates/topo/src/boolean/slit.rs` `part_riders`, the `own` reading
before `part`, through `crate::boolean::ops::spell`), and an operation's
rows cannot hold a result cell by type (`topo::Coincidence<RowCell>`),
so editor-core names it and this row is no longer blocked on naming.
It was left out of that PR as not cheap:

- **A plane line can be an edge the op minted.** `line_backing` backs a
  section edge lying in a third face by the records it finds; the own
  row's spelling reads a minted edge as no input edge and refuses
  `EdgeInFaceGap::MintedEdge`. Moving plane lines onto the own row turns
  every such build into that refusal until a minted edge has an input
  spelling, the one `work/pcert/a-join-onto-an-op-minted-edge-records-no-row.md`
  asks for. How many suite cases reach it is not measured.
- The site rename (`LineOnCurvedFace` → one line site) moves pncad-py's
  tag `line_on_curved_face` (`crates/pncad-py/src/tags.rs`).

**The open item: a `Structure` chord whose edge and face are one
operand's owes no Boolean row.** `[coincidence.booleans]`: "Each
operator decides every meeting between its operands at the coincidence
door; a meeting inside one operand is that operand's decision,
carried." On a plane the line's residual is affine, so its two ends
decide it, and an end that is a vertex of the face's own loops lies
there by that operand's structure: nothing is decided for a Boolean row
to record. The census-exemption question this row raises for
`Structure` is unchanged: such a chord's two edges still have no
decision to cite. That differs from an operand's edge read on its own
operand's face only through the op (a face a coplanar merge kept on
that operand's key, holding the other operand's region): the op decided
that one, and owes the row.

## 2026-12-27 — a line that nothing cites takes the parting's own row (PR 11874)

`line_backing` no longer leaves a chord unrecorded. Where both ends are the face's own
vertices and no record cites a decision of the line, the parting cites its own row of it, at
the margin that `holding` read, under one line site for both floors, `DecisionSite::LineOnFace`
(`LineOnCurvedFace` until then, and the Python tag `line_on_face`). Such a line comes with an operand that holds no
record of its own touch, a solid read from a STEP file: the operand carries no decision, so
the operation that acts on the reading states it. `LineBacking::Structure` is gone.

**What is left here**: a plane line that has records still cites them and not the parting's own row,
until a minted edge has an input spelling. `EdgeInFaceGap::Unbacked` stays for a line with an
end that nothing decides.
