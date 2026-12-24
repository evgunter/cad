---
id: the-footballs-crossing-pin-finds-its-witness-before-any-cell-is-signed
kind: issue
title: footballs_crossing_beside_an_apex_never_read_embedded reads its crossing at the walk's root, so it guards no certificate arm beside the apex
status: closed
opened: 2026-12-09
closed: 2026-12-24
priority: P3
cost: C
---

## Finding

Filed by lane `embedcone/apex-planes` (2026-12-09, PR 8840's fix pass).
`footballs_crossing_beside_an_apex_never_read_embedded`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`) grafts a
copy as a second shell; its eight asks each read `Crosses` at the walk's
root, splits 0, no cell certified (hosted `probe.yml` run `48485327670`).
A wrong certificate beside the apex cannot hide that crossing, so the
row guards only that two shells are never read embedded. The class, with
the other grafted-copy pins measured:
`work/embed/grafted-copy-crossing-pins-find-their-witness-before-any-cell-is-signed.md`.

## What is needed

A crossing on faces that share a cell near the apex, or a doc that says
what the row reads.

## Closed (2026-12-24, tracker clean-up): merged into `grafted-copy-crossing-pins-find-their-witness-before-any-cell-is-signed`

The survivor's table lists this pin with its measured receipt (0 splits, 0 cells certified),
says it is EMBEDWALK's, and asks for the same two outcomes: a crossing the arm decides, or a
doc that says what the row reads.
