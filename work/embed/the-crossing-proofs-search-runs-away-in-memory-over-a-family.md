---
id: the-crossing-proofs-search-runs-away-in-memory-over-a-family
kind: issue
title: Over a family, the crossing proof's search halves a path to f64's floor and logs an escalation at every decide, so a refusing ask exhausts memory
status: closed
opened: 2026-12-20
closed: 2026-12-22
priority: P1
cost: M
branch: embed/crossing-search-ends
---


## Finding (2026-12-20)

From the moving-corner scope measure: branch
`embed/moving-corner-scope-measure` @ `436c2b93c9`,
`moving-corner-measure/` (README, `gdb-oom-backtrace.txt`, `peak-rss.log`,
`instrument5.patch`). Gate `test` env, ε 1e-9, budgets 40 / 65,536,
`Sym<Interval>`, each ask alone under a 10 GB address cap.

**The bodies.** The PR 9639 reviewer's V-notch plate
(`crates/sweep/tests/review_notch_over_a_box.rs` on
`embed/docbox-pair-chart-review-36451b`), clear at every member:
- tip `Right`, `t ∈ [0.45, 0.55]`, with the test-only order-zero switch on
  (`CAD_ORDER_ZERO`, `embed/round-hole-notch-measure`'s instrument4);
- tip `Corner`, `t ∈ [0.5, 0.501]`, with that switch off.

**What happens.** Neither ask ends. Its resident memory climbs to 8.4 GB,
then one 16 GiB allocation fails and the process aborts. The backtrace:
- `alloc::raw_vec::RawVec<geom_core::k_stats::Escalation>::grow_one`;
- `geom_core::k_stats::record_escalation`, from `geom_core::k_stats::decide`;
- `topo::injective::where_it_meets` (`crates/topo/src/injective.rs`), recursing
  more than 40 frames deep;
- reached from `shown_to_cross`.

Uncapped, the same run lost three more asks to the kernel's OOM killer.

**Why.** `where_it_meets` halves the path piece until it is decided past the
band, its value lies within the band, its value spans no more than the band,
or its parameters stop halving. Over a family, the value on a piece stays as
wide as the members' spread. So none of the first three holds, and the search
runs to `f64`'s parameter floor down every branch. Each `decide` it makes is
an undecided reading, and the open frame logs it as an escalation.

**What a probe cap showed.** A test-only switch on the measure branch,
`CAD_WIM_CAP`, gives up a search past 100,000 calls (counted). With it on:
- every ask of the measure ends, peak RSS 0.3–3.4 GB;
- the cap fired 4 to 509 times per ask;
- those asks then refuse at the pair budget.
The cap is an instrument, not the cure: it changes what the search answers.

**What this row asks.** A refusing ask refuses typed, within bounded memory
and time. The crossing proof's search has neither bound over a family whose
members' spread exceeds the band.

**One unit with `shown-to-cross-halves-a-path-without-end-where-a-familys-value-never-narrows`**: the same function and the same runaway, found twice. The rows that item owes are this unit's too.

**Review tier: single, FULL, letter M** (logged before any draw). The search's interval must hold every parameter where the path can meet the carrier: one too small tells a crossing that is not there, and the change is small enough for one reviewer to falsify. (EMBED orchestrator, 2026-12-22)

## Closed

The search reads only the two ends of its interval, one descent for each
(`met_from`, called by `where_it_meets`, `crates/topo/src/injective.rs`).

- **The family's width ends it.** A descent stops at a piece whose far
  side alone is undecided and wider than the band, once the piece's value
  is at most twice as wide as that parameter's. The width is then the
  family's, and no halving takes it to the band.
- **A piece is read along its segment** (`over_segment`): its box's value
  met with its value at one end plus its rate along the segment. Read over
  its box alone, a path at a shallow slope to the carrier is undecided over
  pieces far shorter than its slope asks. The tongue rows' dips took main
  over 200,000 readings to one search, and take 35.
- **The bound**: each descent reads at most `END_READINGS` = 1,024 pieces,
  and one parameter beside each. One that spends them answers the near
  side of the first part it has not read. The most one search was seen to
  read, both ends and the parameters beside them, was 157 (sweep's
  `self_intersection_proves_injectivity::a_long_helical_sweep_certifies_within_the_default_budget`,
  a spline against a plane; 139 in topo's lib).
- **Ends that cross** cannot come of sound values: the path's own ends are
  decided on opposite sides, so each descent passes one sign alone.
  `passes` asserts it, and in release answers no crossing.

**The bodies.** The two asks named above no longer reach the runaway:
since the moving corner's part 2 (PR 9706) both read `Embedded` on main.
The same plate over wider families aborted on main and ends now. The plate
is a `3 × 2` outline with a V to its tip, extruded by one at
`Sym<Interval>` (`sweep::extrude`), as
`crates/sweep/tests/a_notched_plate_over_a_wide_family_is_embedded.rs`
builds it (the four others are on `embed/crossing-search-table` at
`ff5d8d7d17`, with each run's cap); the tip is at `(3 − t, 1)` (`Right`) or `(1.5, t)` (`Down`).
Opt 1, ε 1e-9, budgets 40 / 65,536, each alone. "Main" was read at
`cf43dad81f`, "now" on PR 9857's branch merged with `a9be3432be`:

| tip, `t` | main | now |
|---|---|---|
| `Right`, `[0.45, 0.55]` | aborts (8.3 GB, 10 GB cap) | `Budget`, pairs, 5.8 s, 0.23 GB |
| `Right`, `[0.4, 0.5]`, `[0.45, 0.5]`, `[0.5, 0.6]` | aborts (3.5 GB cap) | `Budget`, pairs, 5.4 to 5.8 s, 0.23 GB |
| `Down`, `[0.4, 0.5]` | aborts (3.5 GB cap) | `Budget`, pairs, 5.8 s, 0.21 GB |

With main's search put back in that build and capped, each of the five
passes 3,000,000 readings in one search. The first was made the slow row
`a_notched_plate_over_a_tenth_is_embedded`, which watches the memory the
question holds: while it reached the search, under main's it failed at 1 GB, at
ε 1e-6, 1e-9 and 1e-12 (it no longer reaches it: the note at the end). The topo rows'
`notched` stands the same outline up by `prism_ops`; it is another body,
and over these five families it refuses without reaching this search.

**Rows**: topo's `injective::crossing_search_rows`, and the sweep row
above. Each mutant was run at ε 1e-9 against the topo rows, named here
without their `a_`:

| function | mutant | red |
|---|---|---|
| `met_from` | out of readings, the first unread piece dropped at both ends, at the low end alone, at the high end alone | `search_out_of_readings_holds…` |
| `met_from` | out of readings, answers `None` | `search_out_of_readings_holds…`, `…_answers…` |
| `met_from` | no bound on the readings | `search_out_of_readings_answers…` |
| `met_from` | an end takes the far half first (each end) | `value_that_narrows…`, `family_wider…`, `path_at_a_shallow_slope…`, `search_out_of_readings_holds…` |
| `met_from` | a kept piece answers its far side | `value_that_narrows…`, `family_wider…` |
| `met_from` | the width stop at two bands | `value_that_narrows…` |
| `met_from` | no family stop; its parameter the near side | `family_wider…`, `notched_plate_over_a_family…` |
| `met_from` | the family stop at 4 times | `family_wider…` |
| `met_from` | the family stop without `undecided` | `wide_family_clear…` |
| `met_from` | the family stop without `width(p) > past` | `value_that_narrows…` |
| `over_segment` | the box alone | `path_at_a_shallow_slope…`, `segments_reading…` |
| `over_segment` | the rate over half the segment; from the wrong end; reversed | the same two, `notched_plate_over_a_family…` |
| `over_segment` | the rate at the segment's middle | `segments_reading…` |
| `where_it_meets` | main's search, every undecided piece read | six of the eight, and the sweep row |
| `where_it_meets` | `l <= h` to `l < h`, or dropped | none: ends that cross or meet cannot come of sound values |

A second growth, in the distance ask and not this search, is
`a-faces-bracket-against-the-band-grows-the-symbolic-table-by-every-station-it-places`,
which also holds the bound on one ask's log.

**Since `embedgate/flat-wall-by-its-vertices` (2026-12-24)** the walk certifies
the sweep plate's pairs before the proof is asked, so that row reads
`Embedded` and no longer reaches the search. No body row reaches it over a
tenth: topo's own plate has no finite window that wide. The search is held by the
two rows that ask it directly,
`a_family_wider_than_the_band_ends_in_a_few_pieces` (values a tenth wide) and
`a_notched_plate_over_a_family_ends_at_its_verdict` (the plate over a hundredth).
With no stop at the family's width both are red at ε 1e-6, 1e-9 and 1e-12.
