---
id: main-red-a-slow-set-entry-names-the-extent-end-offset-row-that-was-split
kind: issue
title: Main red (kernel): the slow set names census's an_extent_end_offset_reads_in_closed_form, which PR 10294 split into other rows
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2027-01-02
---


Filed by SECTCONE's tangent-ruling-clear lane (PR 10545), which met it on its CI.

## Measured

`.config/nextest.toml` (~3184) lists `topo` `census::two_carrier_records::line_through_faces::an_extent_end_offset_reads_in_closed_form` in the slow set. `cb3815e224` ("The offset past a sheet's end is read in two tests of three", PR 10294, on main by `0b969fc281`) removed that test from `crates/topo/src/census.rs`. So `test (kernel)`'s step "the slow set names only tests that exist" fails: `slow-set entry matches no test`. PR 10545's CI (run 51584265830, head `03138974a7a`, main `52cec5bb21` merged in) met it. The branch does not touch `census.rs` or the slow set.

## Done when

The entry names the rows that replaced it, or goes if they are fast, and the step is green.

## Closed (GREEN, lane C, round 19)

Settled on main: `.config/nextest.toml` no longer names
`an_extent_end_offset_reads_in_closed_form` (dropped by commits `8cafb835038` and
`def9b9a840d`, 2026-12-24). No test of that name is left in `crates/`.
