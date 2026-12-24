---
id: a-flush-pairs-union-over-a-box-reads-no-gap-under-the-row-it-is-held-to
kind: issue
title: a_flush_pair_unions_over_a_box_interval filters for CarrierRead::Gap, which no longer records the flush pair
status: open
opened: 2026-12-23
---

`crates/editor-core/tests/a_flush_pair_unions_over_a_box_interval.rs:38`
collects the signs a node's record holds under `geom::CarrierRead::Gap` and
fails, "the node read a gap" (line 41), because it finds none. The test is in
the slow set.

PR 9931 (2026-12-23, `f770efc109`) records a point against a span's carrier once,
under `CarrierRead::On`, and drops the `Gap` readings the test filters for. The
union itself still builds. So the test's own premise is stale: it should read the
rows the record now holds for this pair, or be retired if 9931's rows already
hold the claim.

Measured red at the default tolerance on a head that holds 9931 and the
decision-name conversion (run 51451591018, at `981284227d`). The conversion
changed this name's spelling one to one (`curve_carrier_gap` to `Gap`). Main
without the conversion fails the same way (run 51451508836, on the tree of
`6b0fa165f2`, which holds 9931), so the conversion is not the cause.
