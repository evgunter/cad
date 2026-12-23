---
id: main-red-four-rows-red-before-the-nightly-1220-window-that-no-open-row-names
kind: issue
title: Main red: four slow rows red at both ends of the 2026-12-20 nightly window that no open row names (fillet spine mint and two interval corpus rows at 1e-12, an SSI branch row at 1e-6)
status: closed
opened: 2026-12-20
priority: P1
closed: 2026-12-23
---


## Finding

Found by BOXFINISH's nightly-1220 lane (`boxfinish/nightly-1220`),
triaging nightly run 50585610945 on `3cee88e99a` against 50448586029
on `819bd42a26`. These four rows are red at the same ε rows in both
nightlies. So they are not reds of the 61 merges between the two, and
no merge in that window can be bisected for them. No open row in
`work/` names them (a grep of each test name over every row not
`closed`). Red on main `984fda1259` too (hosted `probe.yml`, slow
set; runs 50615666361 at 1e-12 and 50615686050 at 1e-6).

- `editor-core::all`
  `a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair`,
  ε 1e-12:
  `left: Some("tangent_gap_hull_sup")` on `Indeterminate { margin: Enclosure { lo: -6.78e-11, hi: 6.78e-11 }, band: 1e-12 … }`.
- `editor-core::all`
  `m10_p_fence::the_corpus_evaluation_at_interval_has_the_f64_outcomes`,
  ε 1e-12: "a node of the corpus comes out differently at Interval
  than at f64" (`die` nodes 10, 18, 29, …).
- `editor-core::all`
  `m4_pr8_corpus_interval::every_document_evaluates_green_at_interval`,
  ε 1e-12: "path_sweeps: 3 node(s) did not evaluate green under
  Interval" (node 72, `PathSweep(Build { place: Leg 2 … DescriptionUncertified`).
- `geom-brep::all`
  `m5_pr7_ssi::a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature`,
  ε 1e-6: "gap 1e-4 at ε 1e-6: ssi: at 14 rungs the uniqueness tube
  was a graph but not proved one arc; at the narrowest, a box of the
  chain holds 4 boundary solutions, not two".

Each needs bisecting before 2026-12-19 to name its merge and owner.

## Reproduce

```
CAD_TOLERANCE_EPS=1e-12 cargo nextest run --profile ci -p editor-core --ignore-default-filter \
  -E 'binary_id(editor-core::all) & (test(=a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair) | test(=m10_p_fence::the_corpus_evaluation_at_interval_has_the_f64_outcomes) | test(=m4_pr8_corpus_interval::every_document_evaluates_green_at_interval))'
CAD_TOLERANCE_EPS=1e-6 cargo nextest run --profile ci -p geom-brep --ignore-default-filter \
  -E 'test(=m5_pr7_ssi::a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature)'
```

## Closed (2026-12-23): all four pinned, each filed on its owner

Closed by GREEN's lane A (PR 9883). Each row is pinned red at main's
reading at the ε it fails (`pinned_red::row`). The pins are green at
default, 1e-6 and 1e-12 on probes 51224177523, 51224191972 and
51224204397.

- The SSI branch (1e-6): since SECTARMS's PR 9418;
  `work/sectarms/a-branch-beside-a-close-crossing-refuses-its-uniqueness-tube-at-1e-6-since-pr-9418.md`.
- The lantern's fillet over a box (1e-12): red since BOXFINISH's PR 8496
  landed it; its stop has since moved to the contact edge's touch hull;
  `work/boxfinish/a-fillet-over-a-box-on-its-radius-escalates-its-contact-edge-on-the-touch-hull-at-1e-12.md`.
- Both corpus rows (1e-12): `path_sweeps`'s node 72 at Interval, since
  PYDOOR's PR 8577 added the document;
  `work/pydoor/path-sweeps-leg-two-turn-escalates-its-mapped-source-at-interval-at-1e-12.md`.
