---
id: the-endpoint-census-reads-eight-undispositioned-reads-in-the-quadrature-lane
kind: issue
title: The certified-endpoint census reads eight new undispositioned endpoint reads in props/quad (net.rs +3, rotational.rs +2, trimmed.rs +3)
status: closed
opened: 2026-12-03
closed: 2026-12-15
branch: quad/endpoint-census
pr: 9364
priority: P1
cost: E
---

Filed by GREEN (lane `green-p1-batch-a`, PR 8086) from
`work/green/main-red-the-endpoint-census-misses-ssi-certify-and-spline-compose-reads`.

`geom-core` `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`, slow set) measured on
GREEN's probe run 47051226843 (main `d3109c20d6`). The census asks that each new
read either ask `is_certified()` by name, or be argued safe at its site with
the file's remainder note extended.

## Measured

- `crates/geom-brep/src/props/quad/net.rs`: 7 reads, 2 asking, against 4 and 2 (PR 7881, `quad/rational-trimmed-arm`).
- `crates/geom-brep/src/props/quad/rotational.rs`: 22 and 19, against 20 and 19 (PRs 7873 and 7884).
- `crates/geom-brep/src/props/quad/trimmed.rs`: 9 and 3, against 6 and 3 (PRs 7881 and 7884).
- `crates/geom-brep/src/props/quad/rational.rs` reads none now, so its line (3 and 3) is gone, and so is `curve_face/composite.rs`'s (12 and 12, after GERM's PR 8019).

## Held by

The roster line is pinned at main's count, with a "pinned red" note citing
this row. The census goes red again on the next move in either direction.

## Done when

Each read is dispositioned and the line's note says how, without the pin.

## Closed

Re-measured on main `a6e4606b58`, after PR 9339: the three lines read as
the row says (`net.rs` 7 and 2, `rotational.rs` 22 and 19, `trimmed.rs`
9 and 3), so the counts stand and only the dispositions were missing.
All eight are argued safe at their sites, and the pins are gone.

- `net.rs`, `weights_positive`'s 1 and `weights_constant_along_v`'s 2:
  they read the weight channel through `with_weights`, as `at` and
  `is_rational` do. `PatchNet::new` fills that channel with `pt` of
  weights it has checked finite, and `transposed` copies it, so every
  bracket there is a certified point.
- `rotational.rs`, `RoundZero::same`'s 2: the bits of a chart radius,
  compared only inside `projected_at`'s assertion. They decide whether
  the lane panics, never an enclosure.
- `trimmed.rs`, `Quotient::of`'s 3: the trim box's ends, clamped to the
  domain, decide where the hull blocks lie. Each block is read over its
  own cell, and `QuotientBlocks::area_over` refuses a region the blocks
  do not cover. So a refused box moves coverage, never what a block
  encloses.

None of the eight was unsound.
