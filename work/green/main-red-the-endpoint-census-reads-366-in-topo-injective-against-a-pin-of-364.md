---
id: main-red-the-endpoint-census-reads-366-in-topo-injective-against-a-pin-of-364
kind: issue
title: Main red (slow set): the endpoint census reads 366 endpoint reads in topo/src/injective.rs against a pin of 364
status: closed
opened: 2026-12-13
priority: P2
cost: E
closed: 2026-12-22
---

Measured on main `41f63f7723` by BOXFINISH's slots lane (PR 8532's review fixes), 2026-12-12, CI's default eps: `geom-core` `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` (`crates/geom-core/tests/certified_endpoint_census.rs:1262`) reads `("crates/topo/src/injective.rs", 366, 141)` where the pin holds `364`; every other file matches. Two endpoint reads were added to `injective.rs` without the census's disposition (the row's message: a new read asks `is_certified()` by name or is argued safe at the site, with its file's remainder note extended). The last commits to the file on main are the embedsmooth/iso-mint merge and PR 8898's review fixes (`274c0dbd923`); which of them added the two is not bisected. A slow-set row: see `work/ciw/census-source-reading-tests-leave-the-slow-set.md`.

## 2026-12-15 — the premise moved (PICKUP)

PICKUP re-read the census on main 5e22e8186. **injective.rs now matches** its pin (366, 142), so the red this row names is fixed elsewhere. The census is still red on one other file: `crates/geom-brep/src/curve_face/spline_face.rs` reads (42, 41) against the pin (36, 35). It moved with PR 9288 (`sectarms/enclosure-leftovers`: `16c6131e3`, `eae0f61e3`, `ebdacbe67`), whose slow set did not draw the census.
- The six new reads are in `window_harmonics` (`spline_face.rs:297`). Four read the window `t` itself (`t.lo() < t.hi()`, and its ends into `ArcWindow`), and two rebuild the read from `lo.lo()` and `hi.hi()` behind `lo.is_certified() && hi.is_certified()`. The census counts all six as asking, because the body asks by name, but nothing there asks `t.is_certified()`. `Path::at` and `Path::tangent` (conic arm) hand `t` in unasked. The spline arm goes through `certified_window`, which does ask.
- The roster note's remainder, "`settle`'s 1", now lives in `MeetingBox::length` (`spline_face.rs:1193`).

The repair is the roster row: the counts, `window_harmonics` added to the functions that refuse by name, and the remainder's new home. It also needs a site argument for the unasked `t` reads: why an uncertified `t`'s ordinary endpoints cannot take a certifying branch there, given that the result is met with `c.point_at(t)`, which reads `t` whole. That argument is SECTARMS' (or CONIC's) to make. PICKUP did not take it.

## 2026-12-15 — injective.rs moved again (QUAD)

QUAD's census lane (PR 9364) found that hosted CI on its merge ref reads
`crates/topo/src/injective.rs` at (382, 152) against main's pin of
(372, 142). That is ten new reads, all counted as asking. The last
change to the file on main is PR 9317 (`embedchart/collinear-chain`,
merged at 75cd9f889d), which landed after the lane's base and after the
merge that set the pin (d9484560ad). The reads are not bisected or
dispositioned. `spline_face.rs` (42, 41 against 36, 35) is still red as
the note above says. QUAD's three `props/quad` lines are now
dispositioned (PR 9364), so these two are the census's only red lines.

## 2026-12-15 — three topo files moved since (PICKUP)

PICKUP ran the census on main `6adabc2cd44` while it fixed `spline_face.rs` (SECTARMS' P0, now on PICKUP's PR). Apart from that file, three topo files read off their pins:
- `crates/topo/src/injective.rs`: (393, 152) against (372, 142), 21 new reads, of which 11 are unasked. Its last change on main is PR 9356 (`embedchart/band-extent`, `4ddbb49d0b`), after QUAD's (382, 152).
- `crates/topo/src/clearance.rs`: (57, 14) against (63, 20), six asking reads gone. Its last change on main is PR 9030 (`oneround/chart-turns`, `c460cd0d68`).
- `crates/topo/src/separation.rs`: (4, 4), a file new to the population with no roster row. Its last change on main is PR 9030 too.

None of these is bisected or dispositioned. A removal needs only its re-pin and note, but `injective.rs`'s 11 unasked reads each need a site argument.

## 2026-12-15 — the cause, traced (EMBEDWALK)

The three moved files trace to PR 9030 (`oneround/chart-turns`, merged 2026-12-15T12:09Z at head `87d24e63fe`).

- Its commit `02c1dd87b3` ("chart-turns: the injective chart's ulp slack goes; turns moved by their enclosure; separation's image at Interval") changes the endpoint reads of `clearance.rs`, `injective.rs` and `separation.rs`.
- The branch's census file still pinned `clearance.rs` 63/20, `injective.rs` 366/142 and no `separation.rs` row.
- EMBEDWALK's PR 9027 merged after it and added its own six `injective.rs` reads, argued in its note (366 → 372).

On main `e3fe7d7602` the counts are `clearance.rs` 57/14, `injective.rs` 393/152 and `separation.rs` 4/4 (run 49554429212, `slow=true`). So the fix is to argue 9030's reads at their sites and re-pin; 9027's six are already argued. PR 9355 (EMBEDWALK) shows the same red on its head as on main (run 49560844710).

## Closed 2026-12-22

The census is deleted, with the reads it counted.
