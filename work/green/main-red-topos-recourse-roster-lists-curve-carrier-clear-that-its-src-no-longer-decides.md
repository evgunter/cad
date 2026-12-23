---
id: main-red-topos-recourse-roster-lists-curve-carrier-clear-that-its-src-no-longer-decides
kind: issue
title: Main red: topo's recourse roster lists curve_carrier_clear, which nothing in topo's src decides
status: open
opened: 2026-12-23
priority: P1
---


Read on a branch that changes no decision of topo's, at merge base
`2ae3bc967f`: `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
fails with "`curve_carrier_clear` is listed as
topo::boolean::BooleanError's, but nothing in the crate's src decides it
— a stale entry" (`crates/topo/tests/recourse_roster.rs:198`).

## Done when

The entry goes, or moves to the door that decides the name now.
