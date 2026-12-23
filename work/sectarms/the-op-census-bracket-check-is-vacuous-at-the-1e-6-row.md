---
id: the-op-census-bracket-check-is-vacuous-at-the-1e-6-row
kind: issue
title: The op census's bracket check is vacuous at the 1e-6 row, where main's was strict
status: open
opened: 2026-12-15
priority: P3
cost: E
---


PR 9303 re-measures a body whose volume bracket misses `band(V)` at
`RESOLUTION`, and asserts `pad ≤ max(band, resolution × area)` after it
(`crates/sweep/tests/common/op_census.rs:41-48`). At the default and
1e-12 rows that check is strict: the two flush bodies first measure
`pad = 2.93e-5` against bands of `2.23e-5` and `2.57e-5`, so without the
re-measure it goes red, and afterwards they read `7.31e-6`.

At ε = 1e-6 no re-measure happens, and `max(band, 1e-6 × area)` is what
a met measure already guarantees, so the assert cannot fail for any
body. Main asserted `pad ≤ band(V)` at that row. After a re-measure the
final assert is also nearly unreachable at the finer rows: met gives
`pad ≤ 2.5e-7 × area`, so it can fail only where `area > 4 × max(V, 1)`.
The two re-measured bodies sit at 2.72 and 2.73, and 39 bodies in the
full review's logs top out at 3.30.

Wanted: a bracket check at the 1e-6 row that a met measure does not
satisfy by construction. Either restore `pad ≤ band(V)` there, with a
re-measure as at the finer rows, or state the bound the row actually
proves and pin it. The doc at `op_census.rs:13-16` ("within `band` of
most volumes") should carry its count, and `:27-29`'s "about 64 m² over
22 m³" reads 60.5 over 22.28 measured.

Found by PR 9303's delta re-review (F1).
