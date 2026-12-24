---
id: the-pair-section-placement-records-unnamed-samples-at-probe
kind: issue
title: A NO-DECISION read through sign_within records an <unnamed> sample at Probe (pair_section placement, props first_by_coordinates), so the K dumps fail their unnamed assertion
status: closed
opened: 2026-12-10
priority: P2
cost: E
closed: 2026-12-24
pr: 10746
---


Filed by GREEN (`green/main-reds-12-10`, 2026-12-10).

## Finding

Both K dumps assert that no sample reaches the funnel unnamed
(`geom_core::UNNAMED_PREDICATE`): the corpus dump
(`crates/editor-core/tests/m4_pr8_k_probe.rs` `dump_corpus_k_samples`,
16 unnamed at 1e-6 on nightly 48479865826) and the demo sweep
(`demos/tour/src/probe.rs` `run`, 104 unnamed at every ε, all in the
`tiltedcut` scene). A scratch probe (run 48501860841, a backtrace at
each unnamed `k_stats::record`) puts every one of them at one site:

```
<geom_core::k_stats::Probe as Decide>::sign_within
geom_brep::pair_section::cylinders::placement::{closure#0}
geom_brep::pair_section::cylinders::placement
geom_brep::pair_section::conic_pairs::plane_cylinder
geom_brep::pair_section::pair_section
topo::boolean::section_table::SectionReader::read
```

`placement` (`crates/geom-brep/src/pair_section/cylinders.rs`) reads
`m.sign_within(band)` under a `NO-DECISION` marker, and its doc says
it "reads the margins' signs without recording them". At `Probe`,
`sign_within` records a sample under whatever name `k_stats` holds,
which outside any `decide` is `<unnamed>`. So the marker's claim does
not hold at the recording scalar.

ONECOPY's because it owns the `NO-DECISION` marker and its gate
(`21c52bca27`, "raw sign_within reads that decide nothing say so at the
site"); the gate reads the marker, not whether the read records.

## Owed

Make a `NO-DECISION` read record nothing at `Probe` (or name it), and
sweep the other `NO-DECISION` sites for the same leak. Then un-pin:
`UNNAMED_PINNED` in `demos/tour/src/probe.rs` goes to 0 (that
assertion is red until it does) and the `pinned_red::row` around the
corpus dump's assertion in `m4_pr8_k_probe.rs` comes off (it goes red
by itself once the count is 0).

Unbisected: the corpus dump has been red on every `k-lint (dev-probe)`
nightly read back to 45117679717 (2026-11-23); the demo count was
hidden behind the lily's stops until this PR.

Reproduce: `CAD_TOLERANCE_EPS=1e-9 cargo test -p editor-core --features
probe --test all -- --ignored m4_pr8_k_probe::dump_corpus_k_samples`
(with the pin removed), or `cd demos/tour && CAD_TOLERANCE_EPS=1e-9
cargo run --features probe -- k-probe /tmp/k.csv`.

## Merged from `main-red-the-probe-records-unnamed-k-samples-since-pr-9529` (2026-12-24, tracker clean-up)

A second site leaks the same way. `first_by_coordinates` (`crates/topo/src/props.rs`, PR 9529) reads `sign_within` under a `NO-DECISION` marker. Since the nightly of 2026-12-20 (main `3cee88e99a`):

- the tour's `k_probe_brackets_*` rows count 757 `<unnamed>` samples, where `UNNAMED_PINNED` is 104;
- `sweep` `k_report::dump_k_samples` (`crates/sweep/tests/k_report.rs`) counts 51, where 0 are pinned. It panics before it writes its CSV, so the nightly's large-K lint reads nothing.

That PR 9529 is the cause is read from the code, not probed. The rows run in the `k-lint (dev-probe)` job of `.github/workflows/nightly.yml`.

**Done when** these rows are green too: a `NO-DECISION` read records nothing at `Probe`, at every site.

## Closed (PR 10746, 2026-12-24)

The diagnosis held. The `NO-DECISION` marker is retired, so no such read can be written again: `raw-sign-within.sh` refuses every raw `sign_within` outside the doors, and its register is empty. Each marked read went to a door that already existed:

- The section's picks (`placement`, and the sites the sweep found in `plane_cone.rs`, `cones.rs` and `intersect.rs`) are `geom_brep::SectionChoice`, read through `k_stats::choose` and `choose_at` (ledger row F72).
- `first_by_coordinates` (it is in `crates/geom-brep/src/props/mod.rs`) reads `PointOrder::Coordinate` through `prove`, inside `unlogged` (ledger row F73).
- The three surface fixtures run their own mint inside `detached`, so its samples are dropped.

The picks' samples now reach the dumps under their names. `UNNAMED_PINNED` and the corpus dump's `pinned_red::row` are gone, and all three dumps assert 0.
