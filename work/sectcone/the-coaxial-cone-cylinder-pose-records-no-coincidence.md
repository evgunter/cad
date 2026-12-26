---
id: the-coaxial-cone-cylinder-pose-records-no-coincidence
kind: issue
title: The coaxial cone × cylinder pose records no coincidence, so a countersink's coaxial decision is silent in the boolean's rows
status: open
opened: 2026-12-06
priority: P2
refs: [the-section-value-decides-coaxial-cone-cylinder]
cost: E
---


Filed by SHELL's coaxial cone × cylinder unit (PR 8639), from its review.

`geom_brep::PairSection::decided` promises every `Zero` verdict that chose the arm (`pair_section.rs` module docs, "`decided`"). Since PR 8639, the section value chooses the coaxial cone × cylinder arm on two `Zero` rows of `cone_cylinder_section`, `coc_axes_parallel` and `coc_coaxial` (`pair_section/cones.rs` `ConeRuledPose::coaxial_wall`), and records neither. cylinder × sphere records its coaxial pose (`Coincident::CylinderSphere`, `pair_section.rs` `cylinder_sphere`).

`topo` `boolean/glue.rs` reads `PairSection::coincidences()` into the boolean's coincidence rows (`coincidence_site`), so a countersink's in-band coaxial decision is silent in the operation's log. It was silent before PR 8639 too, when the sweep built the pose with no record, so nothing regressed.

## Why not done in PR 8639

The record needs a `Coincident` variant, which `glue.rs` `coincidence_site` must map to a `(Relation, DecisionSite)`. A coaxial cone × cylinder has no `topo::DecisionSite` today. A new one reaches `editor-core` (`coincide.rs`'s display, `checks/at_rest.rs`'s re-check table), `pncad-py` (`tags.rs`) and their rosters, and it adds rows to every countersink boolean's coincidence log.

## Done when

The coaxial pose's deciding `Zero`s are recorded in `decided`, and the boolean keeps them as rows with a site the at-rest checks re-read.
