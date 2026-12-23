---
id: main-red-topos-recourse-roster-lists-a-composite-window-topo-no-longer-decides
kind: issue
title: Main red: topo's recourse roster lists spline_composite_root_on, which topo no longer decides
status: open
opened: 2026-12-23
---


`crates/topo/tests/recourse_roster.rs`
`recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` (slow set) fails:

    `spline_composite_root_on` is listed as topo::boolean::BooleanError's, but nothing in the crate's src decides it — a stale entry

Found on PR 10060's branch at `15f62e537a`, which holds main `1838512f8d` and touches neither file. It was not run on a bare main; the text is the evidence.

## Cause

`93b54b7baf` ("topo: a crossing's trim side is asked of its curve against the edge") deleted `crates/topo/src/contain/reach_rows.rs`, whose `decide_admit("spline_composite_root_on", …)` was the last site in topo's `src` that decides the name. The roster still lists it (`("spline_composite_root_on", &BOOLEAN)`). The composite's walk in geom-brep decides it (`ROOT_ON`, `crates/geom-brep/src/curve_face/composite/walk.rs`), and topo's `boolean/mod.rs` still words its subject.

## Done when

The entry is gone, or placed with the names that reach topo from geom-brep, and the row is green on main.
