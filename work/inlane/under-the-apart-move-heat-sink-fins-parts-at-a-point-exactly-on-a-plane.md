---
id: under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane
kind: issue
title: Under the apart move, two revalue documents (plate_param, face_sketch) part at a margin that is exactly zero at the nominal
status: open
opened: 2026-10-28
priority: P3
cost: M
---

Found in INTENT stage 3 G (PR 5954) by `revalue_corpus::revalue_heat_sink_fins`.

**What happens.** `heat_sink_fins` is a `Union` of one family: five fins, one placement over `k = index(fins)`. On main the document was a `PlacedUnion`, which grafted the fins without judging them: 3170 decisions, compared whole under `Move::Apart` (`crates/editor-core/tests/revalue_corpus.rs:134`), red only on four `segment_gap` flips at decisions 32, 33, 58 and 59. Those flips are main's, from #5542 (`work/green/main-reds-editor-core-slow-set-and-the-k-probe-sweep.md`).

Under G the union decides 22250, among them the n-ary pass's reads of each pair of fins. The `p0` and `p1` builds part after decision 6956, at `point_in_loop_segment`. The decision there is a `bool_point_in_solid_plane` whose margin is exactly `0.0` at the nominal and `-1.08e-7` at `p1`. Before it the same four `segment_gap` flips stand. In step the builds part nowhere: 22250 compared, 10450 moved, no flip.

So the parting is new with G. The row stays pinned at main's move (`Apart`), and reds with "compared under another move" until this closes.

**What closing it takes.** Find the point and plane the zero-margin decision reads: a fin's vertex on a neighbour's coplanar cap is the likely pair, since every member is a copy of one fin. Decide whether a pair the separation certificate holds apart should reach a point-in-solid test at all. If it should, the decision must not branch on an exact tie at the nominal. Then the row compares under `Apart` again, red on main's `segment_gap` flips alone until that item closes.

**2026-10-30, nightly triage** (nightly [41008276467](https://github.com/evgunter/cad/actions/runs/41008276467), main `39bbdfc777`): `revalue_corpus::revalue_heat_sink_fins` (`crates/editor-core/tests/revalue_corpus.rs:393`) is still red at every ε: it compares `InStep` against the pinned `Apart`, with 22242 compared. The message is unchanged from 2026-10-29.

## 2026-10-30 (GREEN, lane `green/nightly-77-pins`)

Pinned: `revalue_heat_sink_fins` leaves the `rows!` macro for an explicit test under `pinned_red::row` at every ε. It must stop on `heat_sink_fins: the row compared under another move than its pin` with `flips: [], mode: Some(InStep)`, which is main `2e1c1bff`'s stop: 22242 compared, `Apart` pinned. Un-pinning owes a re-measure of what `holds` asserts after the move check: the floor (1353), owed flips, after-flip predicates. These have not run since INTENT stage 3 G.

## Merged from `under-the-apart-move-loft-prism-parts-at-an-exactly-parallel-edge-pair`

`loft_prism` parts at decision 242 of 1539, `pm_census_ee_parallel`: a pair of the prism's edges reads as exactly parallel at the nominal (margin `0.0`) and `2.02e-8` at `p1`. In step nothing flips (1539 compared, 857 moved). Which edge pair it is is not known. Pinned by `revalue_corpus::revalue_loft_prism`, a `pinned_red::row` at every ε; un-pinning re-measures its floor (259). **Closed 2026-12-26: see the last entry.**

## Merged from `under-the-apart-move-plate-param-parts-at-a-side-exactly-zero-at-the-nominal`

`plate_param` takes 4,415 decisions in step at every ε, and parts at an `EntersRead::Enters` reading exactly `0.0` at `p0` and `-1.387e-7` at `p1`; `p0` then reads its tie by the second order (`SectorOrder2Arm`) and `p1` does not. Not traced: which vertex and bound the zero is read at. Pinned by `revalue_plate_param_apart_to_its_parting`; the gating row `revalue_plate_param` runs in step.

## Merged from `a-rest-contacts-volume-backstop-decides-its-equality-by-rounding`

`face_sketch` is not a row of `revalue_corpus` yet. The volume backstop that first parted it left the operation path (PR 5842). Re-measured then: in step the builds never part (7,861 compared, 4,513 moved); apart they part on `segment_gap` flips at decisions 32 and 33 (`-7.1e-15` and `-1.2e-14` against `-2.96e-7`). Owed: `face_sketch` back as an in-step row, if a debug build replays it in seconds, and the flips traced with the others.

**2026-12-24 (tracker clean-up):** Retitled for the documents it now holds, and re-banded. What is wrong is the reach of a test instrument: each document is compared in step, or up to its parting, and no wrong answer is known.

**2026-12-24 (PR 10657): `heat_sink_fins` compares apart, and its row gates.** The margin that was exactly zero is how far a point asked of a fin stands off the plane of a face of it. A boolean now asks that only of a face whose padded box holds the point, and it keeps those readings off the record and records the side alone. So the builds do not part: 2,790 decisions compared, 2,001 of them moved, no flip. The row left `pinned_red` and gates at a floor of half the moved margins. The steps it leaves unread stand past exact ties that the move turns. The other three documents stand as they were.

**2026-12-26 (PR 11208): `loft_prism` compares apart, and its row gates.** Whether two straight edges meet is one question with one answer on the record, and how it was read (whether they are parallel, the run they share, or where they cross) is its steps. The two edges that are exactly parallel at the nominal have the same answer once the move tilts them, so the builds do not part: 1,549 decisions compared, 609 of them moved, no flip. The row left `pinned_red` and gates at a floor of half the moved margins. It leaves 32 steps of that question unread under this move, and says why; in step, where both builds read a run, none is left. The other two documents stand as they were.
