---
id: the-path-sweeps-loop-slab-twins-the-legs-minted
kind: issue
title: path_sweep's LoopSlab and the legs' two Minted types are near twins of one record
status: open
opened: 2026-12-06
priority: P4
cost: E
---


## Finding

The same record of one loop swept across one slab is held three times:
- `crates/sweep/src/extrude.rs` `Minted`: struts as `MevCreated`, walls
  as `swept::Walls`;
- `crates/sweep/src/revolve/partial.rs` `Minted`: struts as
  `Option<MevCreated>`, since a pinned vertex has none;
- `crates/sweep/src/path_sweep.rs` `LoopSlab`: strut edges, faces, tops.

`path_sweep` converts each leg's `Minted` into a `LoopSlab`. One record
in `swept`, with the strut optional, would serve all three and drop the
conversion.

Found by the dual review of PR 8475 and filed rather than fixed there.

Signed (PYDOOR chain-sweep lane, PR 8475).

- 2026-12-24, tracker clean-up: P4, from P3: it improves the code or its own guards, and no caller meets it.
