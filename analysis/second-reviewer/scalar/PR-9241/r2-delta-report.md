# R2's delta report: PR 9241 at `2b60f270a450512ab44b7dc79f9c28ec99ff33f1`

Received 2026-12-14T10:57:21Z from `session_013mPGJ4EVVTKzkn3XTYTNQM`, copied verbatim below.

---

# Delta review (label r2) — PR 9241 at 2b60f270, read against 7c3afa6d

**Verdict: APPROVE-WITH-FIXES.** Both MAJOR items are fixed and hold under an exact-oracle scan. What remains is three unpinned guarantees on the new joined-end reader (one row supplied), and the item 7 fallback, which is honest in its text but keeps a class its own doc contradicts and has no dated schedule.

Rows and probes: `scalar/review-kept-crossing-r2` @ `72200493` (the fix-pass head merged in, then one commit; no trailers). I read nothing of the other label's branch, no PR comment, no `analysis/` branch. The fix brief carries the other first-round report verbatim, which I read there.

## Findings

1. **MINOR · DEMONSTRATED (mutants green) — the joined end's reader is pinned for "some reach", not for which reach or where it is read.** On the 192 touched rows:
   - `n21`: `on_surface.rs:1497`, a joined end's section side read with `None`. Green. At the head the reader is right: my row `r2_delta_a_joined_ends_section_side_is_read_with_its_reach` (crossing `1e-6` on the mirror half, edge end `8e-6` on, on the ruling's half) reads in band on the section's row, and under `n21` returns a sided landing at the end. The row is on my branch for the fix pass to keep.
   - `n20`: `on_surface.rs:1239`, the several-roots arm taking the single run instead of the whole span. Green; no row joins several roots.
   - `n14`: `reach_of` ignoring `joined` and returning the place's own bracket length. Green: the row asserts `reach >= tail` and the bracket's length passes it too. The body's mutant (reach `None`) is red, as stated.
   - `n15a`, `n15c`: the walk's `BRACKET_SIDE` and stretch arcs zeroed. Green, as the body discloses. Neither site says why no row reaches it, and no row is filed for the residue.

2. **MINOR · BY-INSPECTION, count DEMONSTRATED — item 7's fallback is not better than the item's letter, and is not scheduled.**
   - The three bounded-reach producers are still filed `RayFault::Blocked(CrossingUnread)` (`region.rs:467-478`). `RayFault::Blocked`'s doc (`ray_walk.rs:111`) says "a limit… that no tolerance moves"; the variant now says "Unsettled… the band may move it" (`solid_contain.rs`), and stands `Refusal::Unsettled`. One fault, two statements.
   - `Blocked` still ranks ahead of an in-band reading with a margin, so a walk with both shows the user the one with no margin.
   - The count is as the body gives it. My probe `r2_delta_the_span_end_scan_counts`: 5,000 `Blocked(CrossingUnread)`, 4,505 in band, 30,495 landings of 40,000.
   - The text is now true of every producer, and the reason (`Along::decide_every` is shared with the booleans and the store door) is sound. What is owed is a dated note or row: `the-crossing-reach-left-second-homes` carries only the first round's evidence bullet, nothing saying the fix pass fell back.

3. **NOTE · BY-INSPECTION — the stretch arm's arc covers inward only.** `walk.rs:1290-1295` (`f`'s sign at the end not proved, an enclosure scalar's case): the arc is `speed × |until − end|`, the run inside the span. A root on the continuation is not covered. I think that is right, since the meeting is then the end's own point, but the site does not say so and no row reaches the arm. *unsure*

4. **NOTE — costs not measured by me.** Item 15's 1,452 against 1,592 needs the author's temporary switch; the tour was not measured (disclosed). A several-roots joined end reads the whole span's length as its reach, and a single run's reach measured `1.08e-4` for an `8e-6` run; neither cost is counted.

5. **NOTE — the PR body's upper half is stale against its own fix pass.** "`None` for a solved root and a joined end", the first mutant table (`a_windows_middle_…` for the window), and "the open question below" describe the first head.

## Claims

1. **Held, 15 of 17 confirmed by evidence; items 7 and 15 as findings 2 and 4.** Mine first:
   - End-read reach (item 1): fixed, see claim 2.
   - Window chord (5): `window_middle` is an arc bound; my first-round probe is now a green row.
   - Antipode (4): fixed; `n13` red.
   - Where-read pins (8): `n1`, `n1b`, `n2`, `n8`, `n4`, `n11` all red on the rows the body names.
   - `unreachable!` (3): gone; the point-sized circle grazes.
   - `CrossingUnread` (7): fallback.
   - Skipped CI steps: now run.
   The other report's: window section side (2) fixed, `n1b` red; `InBand` class (6) fixed, `n18` red; `m12` in geom-core red (`n12`); style items 9–14 and 16 as built; item 17's red row passes here.
2. **Held on what is built; unpinned in part (finding 1, finding 3).**
   - Exact-oracle scan `r2_delta_an_end_scan_against_the_exact_crossing`: bands `(1e-12, 1e-11)`, `(1e-9, 1e-8)`, `(1e-6, 1e-5)`; sines `0.3`, `1e-2`, `1e-3`, `1e-4`, `1e-5`; 120 end offsets from a hundredth of the zero band to a hundred escalations, short of the end and past it. About 1,750 readings, 730 of them landings. No reach short of the distance to the model's crossing; no corner read on the side the model contradicts.
   - Every `End` site hands on `None` or an arc. `past_the_end` covers outward; `near_end`'s two crossing arms have the crossing proved inside.
   - No reader takes an end's zero `Encloses` length as a place: the solid's ray reader grazes on `End | Joined` (`solid_contain.rs:3965`).
3. **Held.** `section_of` takes the reach; `section_reaching` is gone; the three sphere-cut calls pass `None`. I found no reader the body's list misses.
4. **Held.** No `unreachable!` on a decided outcome in `spread`. The antipode holds by a Lipschitz argument: `ahead` moves by at most the reach, so past `|ahead| > reach` the point and its true place take one way round. The window's reach is an arc.
5. **`InBand` only where a tighter tolerance cures: held** (the hull test, `n18` red). **Text true of every producer: held. Class: finding 2.** Count reproduced exactly.
6. **Falsified in part** (finding 1). Eleven of my eighteen mutants red, the body's joined-reach mutant red; five green.
7. **Held.** One store in `Crossings`; `reached` the one filing site; `Placing::place` is `spread(y, None)`; the third in-band kind has one home. Hosted on the head: `gates`, `rustfmt`, `clippy`, `rustdoc` all success by step; test (kernel), slow set, corrupt input, mesh budget, closure, `gate ok` success.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6. Q7 lightly. Q8 not: I read the delta and the new rows, not a whole file.

- **`on_surface.rs:1229-1252`** — `reach_of` is "the one site", and now holds two rules (a place's reach, a run's length) chosen by an `Option<(T, bool)>`. The bool's meaning is in the doc only. *likely*
- **`walk.rs:1543`** — a touch becomes `Bracket::End(t, None)` with no reason at the site, where every other `End` site got one. *unsure*
- **`ruled_region_rows.rs:1393-1422`** — `reach >= tail` cannot go red when the reach is the wrong one of two that both exceed it (`n14`). *sure*
- **`region.rs` tests, `a_windows_middle_is_read_with_its_reach`** — the window's reach size is pinned at the helper only. *likely*
- **`ray_walk.rs:111` against `solid_contain.rs`'s variant doc** — see finding 2; a sentence another variant now contradicts. *sure*
- **`region.rs:988-998`** — the open end reads its far bound through a bare `decide` before the door reads both; a second spelling of one bound of the door's reading. *unsure*
- **The body** says two arms are "unpinned" and stops; under Q6 that is disclosed and unscheduled. *sure*

## What I executed

- Built the head. Touched rows (192, and 200 with the composite rows) green at ε `1e-9`, `1e-6`, `1e-12`.
- Nineteen mutants; three probes (the end scan, the span-end count, the joined section row, the last also run under its mutant).
- Hosted check runs and lint step conclusions on the head.
- **Not executed:** full fast sets locally (hosted green); `sweep`, `editor-core`; an `Interval` lane of the scan; the whole-turn cost switch; the reds the body attributes to main, at main.
