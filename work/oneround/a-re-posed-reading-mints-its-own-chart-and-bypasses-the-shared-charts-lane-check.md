---
id: a-re-posed-reading-mints-its-own-chart-and-bypasses-the-shared-charts-lane-check
kind: issue
title: a re-posed reading mints its own chart and bypasses the shared chart's lane check
status: open
opened: 2026-12-19
---


PR 9607 (U15, deviation 8). `ImplicitSection::read_about`
(`crates/geom-brep/src/ssi/implicit_chart.rs:490`, the mint at `:516`)
and `Section::branch_about` (`crates/geom-brep/src/ssi/pair.rs`) mint a
fresh chart of the re-posed wall whenever the anchor is not the world's.
On that path topo's shared chart (the one `offset_derive` hands in) and
its `SsiError::WrongLane` pairing check
(`crates/geom-brep/src/ssi/implicit_chart.rs:242`, `:398`) are not used.
The shared chart is minted on the wall's world coordinates, and a reading
about the anchor has to read a chart of the posed wall. With the world
anchor the shared chart is used as before.

Costs: a chart minted per far read (the first review's S6, not
measured), and a far reading that never meets the lane check.

**Schedule**: after PR 9607 merges, oneround: a shared chart keyed by
its anchor (minted once per wall and anchor), so the lane check holds on
both paths.
