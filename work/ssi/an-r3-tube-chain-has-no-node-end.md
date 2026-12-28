---
id: an-r3-tube-chain-has-no-node-end
kind: issue
title: An ℝ³ tube chain has no node end at a cone's apex on a torus, so the cone × torus door refuses that pose
status: open
opened: 2026-11-21
priority: P2
cost: M
---

Trimmed 2026-12-24. An ℝ³ tube chain now ends at a node for a cone pair's apex on the partner (PR 9527) and for a crossing tangency (PR 9559), in `crates/geom-brep/src/ssi/certify.rs`.

What remains is the cone × torus door (`crates/geom-brep/src/pair_section/cone_torus.rs`). It classifies an apex on the torus as a node or a touch and refuses it typed, `ConeTorusPose::unmarched` answering `Unmarched::Apex`. It should march such a pose and end its arcs at the apex as the cone pairs do.

`ssi::certify`'s `a_tube_whose_enclosures_are_refused_answers_no_rung` still pins a refused tube, on a carrier whose one span into the apex is wider than the apex's widest cube.
