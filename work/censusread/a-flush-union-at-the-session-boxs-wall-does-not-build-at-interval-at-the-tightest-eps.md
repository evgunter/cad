---
id: a-flush-union-at-the-session-boxs-wall-does-not-build-at-interval-at-the-tightest-eps
kind: issue
title: A flush union of two cubes built 700 units out does not build at Interval at eps 1e-12: the Boolean escalates at bool_contact_edge on an enclosure 1.5e-12 wide
status: open
opened: 2026-11-23
priority: P2
cost: M
---


## Finding

From EMBED's lane `embed/corner-pieces`, 2026-11-23, on
`origin/embed/wave3-land` at `fdbcd20d8d`.

`topo::union` of two unit cubes, the lower with its low corner at
`(700.3, -600.7, 500.1)`, the upper standing on it moved over by
`(0.5, 0.25)`, built at `Interval` at `CAD_TOLERANCE_EPS=1e-12`:

```
Err(Escalated { decision: Containment { decision: Some(Loop(Boundary)),
escalation: Margin }, diag: Indeterminate { margin: MarginDiag(Enclosure
{ lo: 0.0, hi: 1.4779288903810084e-12, .. }), terminal_sliver: false,
band: Band { zero: 1e-12, escalate: 1e-11 },
predicate: Some("bool_contact_edge") } })
```

The same union builds at `f64` at that ε, and at `Interval` at the
default ε and at 1e-6. At the origin, at `(0.1, 0.2, 0.3)` and a hundred
units out it builds at `Interval` at every ε row. The enclosure is the
contact edge's own width at 700 units, about 13 ulps of a coordinate
there, against a band zero of 1e-12 m.

Not traced further: which reading at `bool_contact_edge` holds the
width, and whether it is an in-box coordinate chain the admission rule
covers.

## Where it shows

`crates/sweep/tests/self_intersection_proves_injectivity.rs`,
`a_flush_union_at_the_session_boxs_wall_holds`: at ε = 1e-12 the row
prints `SKIPPED` for its `Interval` half, tied to this predicate, and
asserts the `f64` body. It asserts both everywhere else.

## Red at 1e-12 since PR 7609 (ONEROUND's system-libm lane, 2026-12-05)

On main at `b7db460e6` (the merge of PR 7609, `onehome/skin-turn`) the
`Interval` union refuses at ε = 1e-12 at a different predicate, which
the row's skip does not name, so the row is red there:

```
Err(CrossingInsertion { operand: A, edge: EdgeKey(11v1), source:
DescriptionUncertified { edge: Keyed(EdgeKey(11v1)), error: Escalated {
check: EndpointEnd, sample: 8, cause: Indeterminate { margin:
MarginDiag(Enclosure { lo: 0.0, hi: 1.3642420526593924e-12, .. }),
band: Band { zero: 1e-12, escalate: 1e-11 }, predicate:
Some("carrier_endpoint_end") } } } })
```

Measured locally (CI's build shape: libraries at opt-level 1, tests at
0), one test, `CAD_TOLERANCE_EPS=1e-12`: `d196c12ea` (PR 7609's first
parent) builds; `b7db460e6` refuses as above; PR 8258's hosted kernel
job on a merge with `494f18f0b` refuses with the same bytes. PR 8258
itself moves nothing here: on its branch (merge base `d196c12ea`) the
row passes locally and on hosted `probe.yml` (run 47454104174), and
reverting its respellings in `geom-brep`, `geom`'s `about_middle` or
topo's `aim_turn` leaves the reading unchanged.

## Pinned at 1e-12 (GREEN, `green/flush-union-pin`, 2026-12-05)

The row now runs under `test_utils::pinned_red::row` at ε = 1e-12: it
must stop there on the `Interval` union's `CrossingInsertion` at
`EdgeKey(11v1)`, `check: EndpointEnd, sample: 8`, enclosure
`hi: 1.3642420526593924e-12`, `predicate: Some("carrier_endpoint_end")`
(the bytes above), and goes red if it passes or stops any other way. At
the default ε and 1e-6 it runs as written. Hosted `probe.yml` on main
`2155f5259d`: red at 1e-12 with those bytes (run 47604258521), green at
1e-6 (run 47604260948). A diagnostic probe printing both operations
(run 47604262928) reads the `f64` union building and the `Interval`
union refusing, so the refusal is `Interval`'s, as above. The bisect above holds on
hosted CI: `probe.yml` on `d196c12ea` (PR 7609's first parent) passes at
1e-12 (run 47604847059).
GREEN's row
`main-red-a-flush-union-at-the-session-boxs-wall-escalates-its-endpoint-end-check-at-1e-12`
closed onto this one. Lifting the pin is part of this row's fix: when
the `Interval` union builds at 1e-12 (or refuses at `bool_contact_edge`,
which the row's skip names), the pin reds and comes out.

Reproduce: `gh workflow run probe.yml --ref main -f package=sweep -f
filter='test(/a_flush_union_at_the_session_boxs_wall_holds$/)' -f
eps=1e-12` reads green while the stop holds; the same probe on a branch
that calls `a_flush_union_at_the_session_boxs_wall_holds_row` directly
prints the refusal.

## 2026-12-23: the stage moved with `newell_plane`'s tighter planes (PR 9759)

With `geom_brep::newell_plane`'s tighter normal (PR 9759), the
`Interval` union at ε = 1e-12 gets past the crossing's insertion,
where it escalated at `EndpointEnd` (`hi` 1.36e-12). It now escalates
the same check on the same predicate one stage on, in a minted edge's
description:

```
Err(Euler(DescriptionUncertified { edge: Minted, error: Escalated {
check: EndpointEnd, sample: 8, cause: Indeterminate { margin:
MarginDiag(Enclosure { lo: 0.0, hi: 1.0231815394945443e-12, .. }),
band: Band { zero: 1e-12, escalate: 1e-11 },
predicate: Some("carrier_endpoint_end") } } }))
```

It is still a refusal and closer to building: its enclosure narrowed
from 1.36e-12 to 1.02e-12 against a zero band of 1e-12. Why the
insertion passes was inferred from the planes, not traced. The row's
pin now names the check and its predicate, not the stage or the digits.

- 2026-12-24 — P2, cost M, where it had no band: a plain union that builds at `f64` refuses at `Interval` at the tightest ε, and a sweep row is pinned red on it.
- 2026-12-26 — ONEROUND's `oneround/stored-direction`: at the least ε
  (1.37e-12) the minted edge's description still escalates at
  `EndpointEnd`, sample 8, with `hi` 1.4779288903810084e-12 where it was
  2.8421709430404007e-12 (main `eeb68b9a32`, run side by side). The unit
  makes a line's direction unit once and reads it undivided; which reading
  narrowed was not traced. The pin holds the new number.
