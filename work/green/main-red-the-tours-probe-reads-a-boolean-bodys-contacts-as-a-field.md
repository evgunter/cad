---
id: main-red-the-tours-probe-reads-a-boolean-bodys-contacts-as-a-field
kind: issue
title: main red: demos/tour's probe reads a boolean body's contacts as a field, so the doc gate cannot document demo-tour
status: open
opened: 2026-12-01
priority: P2
cost: E
---


Found by GERM U4c (PR 7818) running `scripts/doc-gate.sh`. Read the same on
`origin/main` at `0acca4242b` (not rebuilt there), whose `demos/tour/src/probe.rs` is the
branch's.

`demos/tour/src/probe.rs:64` (`Some(bb.contacts)`) and `:267`
(`crate::declares_no_contacts(&bb.contacts)`) read `contacts` as a field
of `BooleanBody`, which has a method (`crates/topo/src/boolean/ops.rs:209`,
`pub fn contacts(&self) -> &ContactRecords`). The doc gate's
`demo-tour` pass fails `E0615: attempted to take value of method
contacts on type BooleanBody<pncad::geom_core::Probe>` and reports
`could not compile demo-tour (lib)`. Clippy on `demos/tour` passes, so
the module is compiled only under the doc gate's features.

## What is needed

The two reads moved onto the method, and the doc gate green on main.
