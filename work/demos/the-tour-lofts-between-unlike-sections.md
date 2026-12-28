---
id: the-tour-lofts-between-unlike-sections
kind: unit
title: Every loft in the tour matches its sections in order: no scene uses LoftMatch::Wrap or Struts
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). Going from a square to a round section is what a person most often lofts for (a hood, a hopper, a duct adapter), and the tour only lofts between sections of one kind. `LoftMatch::Wrap` and `LoftMatch::Struts` (`crates/sweep/src/strut.rs`) are used by no scene.

A square-to-round transition is a stop of its own, or a body of `lofts`.
