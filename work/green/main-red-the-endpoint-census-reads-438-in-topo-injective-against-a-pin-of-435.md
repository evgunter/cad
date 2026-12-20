---
id: main-red-the-endpoint-census-reads-438-in-topo-injective-against-a-pin-of-435
kind: issue
title: Main red (slow set): the endpoint census reads 438/183 in topo/src/injective.rs against a pin of 435/181
status: open
opened: 2026-12-20
priority: P2
cost: E
---

Filed by BOXFINISH's form-remainder-bound lane, running `geom-core`'s
whole suite on `boxfinish/form-remainder-bound` off main `d86c590da1`.

`geom-core`'s
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(slow set) reads `crates/topo/src/injective.rs` at `(438, 183)`
against the pin `(435, 181)`. That branch does not touch
`injective.rs`; the file's last change on main is PR 9617's merge
(`7163545f3d`, embedcorner/horns-tip-to-tip), after the census's last
edit. The three new reads need a disposition (the census's file docs
say how) and the pin moved with it.
