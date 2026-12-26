---
id: the-implicit-modules-doc-omits-its-conic-forms-and-jets
kind: issue
title: geom-brep's implicit.rs module doc describes residuals and lever arms, and nothing of the conic forms and jets that are a third of the file
status: open
opened: 2026-12-13
priority: P3
cost: C
---


Filed by the CONIC orchestrator from PR 9167's review (FULL; style Q5),
pre-existing on main.

`crates/geom-brep/src/implicit.rs:1-58`: the module doc describes the
implicit residual, its gradient and the lever arms, but says nothing of
the conic forms (`conic_form_sup`, the torus form `F`) and the jets
(`conic_torus_jet`, `F.jet_at`), which are about a third of the file.
What is owed is a paragraph naming them and saying what each one states.
