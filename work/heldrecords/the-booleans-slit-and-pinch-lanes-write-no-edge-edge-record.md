---
id: the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record
kind: issue
title: The Boolean's slit and pinch lanes build two coincident edges and write no edge-edge record, so the at-rest gate reads the slit as a crossing
status: closed
opened: 2026-12-06
priority: P0
cost: M
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate, a-curved-slit-fails-tier-3-prime-on-its-two-coincident-arcs]
closed: 2026-12-07
---


Filed by the EMBEDGATE orchestrator on Ev's answer to PR 8574.

## Finding

PR 5967 decision 2: two edges an op decides lie on one line get an
edge–edge record. Decision 3: the census's shared-bounds exemption
(`ee_collinear_lane`, `crates/topo/src/census.rs:6662`: two straight
edges whose both ends share point keys owe no record) comes out once the
split and the Boolean's pinch and slit lanes record. HELDRECORDS step 3
covers the split (PR 7481). Nothing tracks the Boolean's lanes.

Today the Boolean's `gate` builds a slit or keel (two distinct
coincident edges sharing their end vertices) and writes no record.
Tier 3′ passes it on the exemption. The at-rest gate on `embedgate/gate`
reads the two walls as meeting off every shared cell and refuses
`BoundaryMeetsItself`. Under PR 8574 (`[topology.tiers]`, ties rule) the
gate infers no tie, so a door that makes the meeting must say so.

On `embedgate/gate`, 84 tests go red this way. Among them:
`a_keel_on_the_floor_subtracts_as_a_slit` (11 of 17 rows),
`three_solids_on_one_line`, `name_invariance`,
`a_ring_crossed_along_its_line_places_its_germs_apart`,
`a_keel_tree_in_the_plane`, `a_keel_ring_in_an_elliptic_section` and
`a_slit_tip_at_a_cone_apex_reads_its_full_turn`. Some are the split's
(PR 7481); the rest are the Boolean's. The list is in
`work/embedgate/a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate.md`.

## What done looks like

The Boolean's slit and pinch lanes write the edge–edge record PR 5967
decision 2 owes, straight or curved alike. With the split's (PR 7481),
the census exemption comes out (HELDRECORDS step 3). The gate then
reads the slit as a tie (`work/embedgate/the-gate-reads-a-confirmed-contact-record-as-a-tie.md`).

This blocks the at-rest gate (P0 there): until it lands, the gate
refuses every Boolean-built slit.

## 2026-12-06 — PR 8628

`heldrecords/slit-pinch-records` writes the record at the Boolean's
parting (`crates/topo/src/boolean/slit.rs` `part_riders`), merged with
PR 7481's arc parting and split by the floor's kind:

- a line on a plane cites its edge-on-face record or both ends'
  placements (`line_backing`), and refuses `Unbacked` where neither
  decides it;
- a line on a curved floor, or an arc, cites the parting's own row
  (`LineOnCurvedFace`, `ArcOnFace`).

The census exemption stays (step 3). The site list, the measurement
with the exemption off, and the `embedgate/gate` count are in the PR
body. The three_solids gate refusals are filed as
`three-solids-on-one-line-leaves-two-vertices-a-hair-apart-unrecorded`.

Review finding A (every parting cites its own row, a plane line too)
waits on editor-core naming a result cell:
`editor-core-cannot-name-a-partings-result-cell-row` (P1, design) and
`plane-lines-cite-the-partings-own-row` (P2, parked on it).

## 2026-12-07 — closed by PR 8628

The slit and pinch lanes write the edge–edge pair: arcs and curved-floor lines cite the parting's own row, and plane lines cite their deciding records through `line_backing`. The exemption removal (step 3) still waits on `the-notched-cone-fixture-holds-its-ruling-slit-unrecorded`. Citing the parting's own row from plane lines waits on `plane-lines-cite-the-partings-own-row`, which is blocked on the editor-core design row `editor-core-cannot-name-a-partings-result-cell-row`. (HELDRECORDS orchestrator)
