---
id: a-zero-run-bound-holds-on-where-its-reader-cannot-reach-the-neighbouring-cell
kind: issue
title: A bound a true Zero run does not decide holds On where its reader cannot yet reach the other body's cell beside it
status: open
opened: 2026-12-18
---


Found in the fix pass of PR 9565 (`heldrecords/tangent-lump-shared-run`,
2026-12-18).

## What

Where two glued faces share a length of the locus and do not both run
off it on a bound's side (a true Zero run on that side), the touch does
not decide the bound (`sectors::SideRead::Abstains`, tier 3′: "a face
pair that does not both run there does not decide it"). The side comes
from the other body's cell that does lie beside the bound. The line
cone's membership (`recl.rs`, `resolve_edge_edge`) has that cell in hand
and hands the cone nothing for the abstaining sheet. If every sheet
abstains, it refuses `ClassificationInvariant`. It also takes the sheet as no parity reference.
It cannot drop the sheet from the cone: the parity reading crosses every
face of the cone, and a dropped face would change the count. An `On` or
in-band reading the cone leaves on an abstained sheet refuses, naming
the abstention.

Where the reader cannot yet reach that cell, the bound holds `On` as an
interim (`sectors::TouchSide::FirstOrder`'s doc). Its departure, read
after it, is a stand-in that holds in band:

- `sectors::side_read`, through `touch_or_departure`, at its callers:
  `sectors::pair_search` → `pair_codes`; `insert.rs` `across_tangent`;
  the folded germ in `recl.rs` (`resolve_edge_sector`'s single-on-edge
  germ); and `recl.rs` `flank_keys` (edge–sector site and bisector graze).
- `recl.rs` `recl_sectors`'s coincident-record descent, which holds the
  bound `On` and reads no departure.
- `sectors::tangent_lump` (at its three callers, `recl.rs` ×2 and
  `vtxfac.rs`). It holds one face, so it passes the bound as `On`: a
  sector whose bounds all abstain lumps on its senses, as an exact zero
  does (delta review of PR 9565, m4).

## Owed

At each, reach the other body's cell beside the bound and read the side
off it, or show that the caller's other readings already do. Then drop
the interim `On`. Not measured: on the designers' probe, with `On` held,
14 of the two rods' 16 true-Zero bounds were then decided `Out` by the
line cone's `departure_side`. That path now abstains, and no
interim-caller pose has been built to show what its stand-in reads.
