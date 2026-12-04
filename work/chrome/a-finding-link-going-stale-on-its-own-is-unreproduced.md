---
id: a-finding-link-going-stale-on-its-own-is-unreproduced
kind: issue
title: A check finding's face link was reported reading as stale with no edit between; never reproduced
status: open
opened: 2026-12-03
priority: P2
cost: M
---

Split from `a-findings-face-reference-reads-as-stale` when that row's
held-selection case closed. Ev (in chat, 2026-10-31) reported that
clicking a face an `unproven-coincidence` finding names reads in
Properties as "this face no longer resolves in this evaluation … (Assemble
2fb2165d1430's payload differs). Recourse: rebind it", with nothing
edited between the finding and the click. The `payload differs` clause
is the no-prior fallback (`Diagnosis::cause_not_in_evidence`, REFS'
`d-prime3-fallback-diagnosis-blames-the-sources-minting-node-for-a-re-pointed-copy`),
so it names the Assemble as the minting node and says nothing about the
cause.

**What was tried, and passes:**
- 2026-10-31, `examples/drive.rs`: two extruded rectangles overlapping
  in the product. The finding's one link selects the node; its faces
  had no link of their own.
- 2026-10-31, Ev's bracket script (in the parent row): each face link of
  the bracket's `unproven-coincidence` findings selected its face
  cleanly.
- 2026-12-03, `offers::a_face_a_coincidence_finding_names_selects_a_resolving_face`
  (`crates/viewer/tests/offers.rs`): two touching placed blocks. Each
  face cell `frame::check_rows` draws (`coincidence_cells`,
  `crates/viewer/src/frame.rs`) is selected through the session, and
  `DocSession::standing` resolves it.

**What was not tried:**
- A cell read at an `Assemble` output. `coincidence_cells` spells the
  pick as `(read_body(landed, input), name)`: the node that defines the
  read, with the name as the read's table carries it. Nothing checks
  that the Assemble's pick table resolves that name at that node. This
  is the shape Ev's message names, and none of the scenes above
  produces it.
- A cell clicked while a run is outstanding. The Checks window draws
  the cells from the landed document (`ViewerApp::checks_window`,
  `crates/viewer/src/app.rs`, which hands `landed` to `check_rows`). A
  takeover committed after that landing re-seats the held picks at its
  commit, but a cell clicked before the next landing selects the old
  name on the re-pointed copy. That is DOORS'
  `a-fresh-pick-off-the-older-picture-commits-a-stale-reference` class,
  reached through the Checks window.

The next step is Ev's document, or a scene whose coincidence cell is
read at an Assemble, run through the same row as the test above.
