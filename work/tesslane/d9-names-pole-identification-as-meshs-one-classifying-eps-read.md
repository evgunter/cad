---
id: d9-names-pole-identification-as-meshs-one-classifying-eps-read
kind: issue
title: D9 names pole identification as mesh's one classifying ε read; the read it means is a door's, and mesh's own is tie_chains_apart
status: open
opened: 2026-12-16
priority: P4
cost: E
---


Found while converting the mesh ε inventory to site markers (PR 9505's
point 4), 2026-12-17. Both of 9505's designers read the sentence as stale.

## What

`docs/DESIGN.md:726` (D9, `[tolerance.chordal]`): "the one ε read that is a
classification — pole identification — owes a guard so an ε flip can never
move emitted coordinates with δ held fixed (#896)."

Two things in that sentence no longer describe the tree:

- **Pole identification is not one of mesh's ε reads.** It is
  `chart_table::AnalyticRow::is_singular` (`crates/mesh/src/chart_table.rs:630`),
  which hands `SizingTols::band`, props' `Band` (ε and K), to
  `geom_brep::chart_singularity::vertex_at_singular_point`
  (`chart_table.rs:720`). The decision is that door's, and mesh's
  `sizing::Eps` does not take part in it. `scripts/gates/mesh-eps-reads.sh`
  marks mesh's own ε reads, so it does not see this one.
- **It is not the only classifying read.** Mesh's own read of class
  `classify` is `tessellate::tie_chains_apart`'s `Eps::dominates`
  (`crates/mesh/src/tessellate.rs:1283`). That read chooses between a typed
  refusal and a panic, and cannot move an emitted coordinate. The collapsed
  sides of a spline chart are a second reader of the band's singular-point
  classification (`trimmed::CollapsedSides::holds`). The issue
  `pole-identification-lets-eps-choose-between-two-meshes-of-a-cone-face`
  records that reader.

The promise still holds as written: a classification that can move emitted
coordinates owes the guard, and that guard is still unbuilt
(`pole-identification-lets-eps-choose-between-two-meshes-of-a-cone-face`,
P2). What is stale is the claim about where the reads are and how many
there are.

## Why it was not re-worded with the gate

The parenthetical before it named the deleted test, and it was re-worded with
the change because only its mechanism moved. This sentence is different.
A rewording has to decide what D9 promises about a classification made
through the band at a door rather than through mesh's ε, for example
"every classification against the run's band, at a door or in mesh". That is
a change to what the ratified clause decides, so it waits for Ev.

## What closing it takes

An `[ev]` PR that re-words the sentence. It could land together with the
guard in `pole-identification-lets-eps-choose-between-two-meshes-of-a-cone-face`,
which is the row that changes what the sentence has to promise.
