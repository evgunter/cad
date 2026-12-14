# Review r1 — PR 9241 at `7c3afa6da6623c906ce55b15f2affe0c48f98ea5` (base `7a3fd5cdae8`)

(Received 2026-12-14 06:22:11Z from session_013mPGJ3fEW4uQ5LBAgz81tR, verbatim.)

## Verdict: APPROVE-WITH-FIXES

The door, the type, the section side, the spread and the span order are sound as built; I could not break claims 3–6, 8, 9. One reader in the unit's own list still decides at the point alone (F1, demonstrated, a red row is pushed), one new `unreachable!` is reachable at the reader (F2), and six of the guarantees have no row (F3). F1 and F2 should be fixed before merge; F3–F5 in the fix pass or scheduled.

Kept row, RED at the head: branch `scalar/review-kept-crossing-r1` (`67478ad2`), `ruled_region_rows::a_windows_section_side_is_read_with_its_reach`.

## Findings

**F1. MAJOR · DEMONSTRATED · sure — the in-band window's section side is read at its middle alone.** `crates/topo/src/region.rs:464`: `Ok(off_leg(y…, Some(reach)) || !on_leg(y)?)`. `window_middle` (`:555`) makes the reach, `off_leg` reads it, and `on_leg` (`:424`, `curve.section_of(y, …)`) drops it. A window whose middle reads the mirror half is skipped as no meeting, whatever its reach covers.
- Reproduce: `straight_spline(7, 0.0, -5e-7, 1e-3)` (sine 1e-3, 5e-7 on the mirror half, reach 2.0e-5), the edge's span ended at `t1 ∈ [0.3500100005, 0.35001000450]`, so the root stands in the band gap of the edge's end and arrives as a `MeetFault::Escalated` window. `landings` returns `Ok([])` at 9 consecutive span ends (0.5e-9 apart). At 23 990 of 40 000 other span ends the same crossing is `InBand` on `bool_ruled_region_component` (the straddle of the axis). With `x0 = +5e-7` the slot reads `InBand`.
- On this fixture the middle is the model's root, so "no meeting" is the model's answer; what is wrong is the decision at the candidate alone, which is the unit's defect (final state item 4 lists this window). Same reading as the base: not a regression, an unfinished reader. Falsifies claim 1 for the window. No mutant in the body covers it (their window mutant drops the reach from `off_leg`).
- `SurfaceCurve::section_reaching` is private (`on_surface.rs:1009`), so topo has no door to read a section with a reach outside `meet`.

**F2. MINOR · DEMONSTRATED at the reader · likely end to end — `Places::spread` panics where the base grazed.** `region.rs:1391–1397`: `decide_reaching_signed(at, radius, Some(reach), band)` returns `Ok(Zero)` where `radius ± reach` are both in the band's zero, and the arm is `unreachable!("a circle leg's radius is positive")`. A circle leg's radius is decided positive at `Band::least()` / `Size::new` only (`on_surface.rs:489–501`), not at ε.
- Reproduce: cone (`ALPHA = 0.5`), `region.parallel(foot(on_cone(0, v)))` with `v·sin α = 5e-10` builds; `leg.values().place(on_cone(1, v), Some(1e-15), AT, band(1e-9, 1e-8))` panics at `region.rs:1396`. Radius 5e-9 gives `InBand`, 1e-3 a place.
- The base's `Placing::place` reads `apart_as(|R·swept|)` there: a graze or a place. End to end I did not build it; an aimed path's second leg is the parallel through a target on an edge, so a spline edge with a point within 1e-9 of a cone's axis looks like the route.

**F3. MINOR · DEMONSTRATED (mutants green) · sure — six guarantees no row pins.** Each mutant alone is green on the 417 region/ray_walk/section/contain rows; all six together are green on the whole geom-brep + topo fast set (7881 passed) and on the diff's slow set (11 passed):
- M4 `region.rs:1398`: circle image `R·a/(R − a)` → `a`. The circle row's corners sit 5e-6 and 5e-5 off with `a ≈ 2e-5`, `R = 1`: the factor moves the bound by 4e-10. Claim 5's bound is unpinned.
- M5 `ray_walk.rs:325`: `push_reaching`'s span → `(at, at)`. No reader of `first_count_as` offers a reach, so the doc's "`first_count_as` reads its span `[at − reach, at + reach]`" is untested.
- M7 `region.rs:1275`: `offer` pushes `None` for `spread.image`. The order mutant in the body is pinned only on `Crossings::closest` in isolation; no built path has two crossings whose spans overlap.
- M8 `region.rs:523`: an unsided meeting's `off_leg(point, None)`.
- M9 `region.rs:464`: the window's `off_leg(y, None)`. The body's `off_leg` and window rows call the helpers, not `landings`.
- M10 `region.rs:468–479`: the `Unsettled::Reach` → `CrossingUnread` arm removed. 9176's "two halves blocks the path" row was the last built producer, and this PR moved it to in band: no row produces `CrossingUnread` or `SplineCrossingUnread` from a reading any more.

**F4. MINOR · DEMONSTRATED · sure — `CrossingUnread`'s narrowed text is false for three of its producers (claim 10 falsified in part).** The docs, `Display`, `summary` and `validate` text now say "no reach it could bound … no tolerance moves it" (`region.rs:75–78`, `solid_contain.rs:440–444, 641, 788`, `validate.rs:4721`). Producers of `Unsettled::Reach` that reach `landings`:
- `composite/walk.rs:276, 340, 880, 1046` (`sup_speed` none): a genuine limit.
- `cross.rs:962` (`clear_of_ends` false): the end rule's `Reads::Neither`. Disclosed and filed.
- `cross.rs:1800` (two roots apart at some candidates, one at others): not named in the body.
- `composite/walk.rs:1368` (a crossing against a crease, `Within | Neither`): not named in the body.
The last three have a bounded reach that straddles, and a looser band moves each. Measured: 10 000 of my 40 000 span ends give `Blocked(CrossingUnread)` for a crossing whose reach is 2.0e-5. The old text ("candidates on both sides, or along a stretch") described those three better than the new one.

**F5. MINOR · DEMONSTRATED · sure — `Unreached::InBand` is returned where only a straddle is possible.** `solved.rs:221–227`: a bound in the band's gap returns `InBand` before the other bound is read. `decide_reaching_signed(row, 2e-5 − 5e-9, Some(2e-5), band(1e-9, 1e-8))` → `InBand(−5e-9)`; at `band(1e-12, 1e-11)` → `Straddle([−5e-9, 4e-5])`. Mirrored likewise. The diag the user gets is a 5e-9 margin a tighter tolerance appears to cure and does not. topo files both classes as one value, so today only the diag differs. Claim 3's "a refusal class that is wrong": this one.

**F6. NOTE · BY-INSPECTION · likely — a shallow crossing read as the edge's end has reach zero.** `composite/walk.rs:1057–1064`: where `closed` refuses on `BRACKET_BAND` and the end reads ON, the meeting is `Meeting::End` → `Bracket::End` → `length() = 0` (`:968`) → `reach_of` gives `Some(0)`. The model's root can stand `zero ÷ sine` along the edge from that end (1e-6 m at sine 1e-3). The other three `End` sites are bounded by the zero band. Base code (9147), read by this unit's reach; claim 2's "a reach shorter than the arc it stands for".

**F7. NOTE · BY-INSPECTION · likely — reading the leg round its whole turn sets paths aside on what lies past the leg's end.** `region.rs:440`, `Course::span()`: a bounded circle leg is now crossed with the edge's plane round the whole circle, so `Met::Touch → Graze`, `MeetRefusal::Section/Place → in band`, and an unsided meeting's graze past the end now refuse a path the bounded span never read. Conservative; the body discloses the change but measures no cost.

**F8. NOTE · sure — two conservative or loosely worded points.** An open end reads `Negative` at one bound and `Zero` at the other as a straddle (`region.rs:985–989`) though both answer "off the leg". `window_middle`'s doc says "a piece of the edge a band wide": it is a band wide across the plane and `2Kε ÷ sine` along (2e-5 measured).

**F9. NOTE · sure — hosted fmt, clippy and rustdoc did not run on the head.** `lint`'s steps 13–17 are skipped behind the red gates step. Locally: `cargo fmt --check` clean; `cargo clippy -p geom-core -p geom-brep -p topo --all-features --all-targets -- -D warnings` clean. Rustdoc not run.

## Claims

1. **One value** — FALSIFIED for the window's section side (F1). Held for the rest: `Reached`'s fields are private, `into_parts` is the only exit; `landings` unsided, `offer`, `Leg::place` start and end, `closest` all read the reach. `Place::value()` and the `Hit`'s heading/normal are read at the candidate (claim 8).
2. **The reach is sound** — held, with F6. `reach_of` is `Some(arc)` for every `Proposed`; `arc = speed_hi·|hi − lo|` (`half_angle.rs:780`), an enclosure at `Interval`; `Solved` exists only where no `Held` was pushed (`cross.rs:1619–1627`).
3. **The signed door** — held on agreement and on `Zero` against a sign (lower `Positive` returns before the upper is read, which needs `reach ≥ 0`: it is). A wrong refusal class: F5.
4. **1-Lipschitz** — held by inspection, sure. `toward` is `(sin u, cos u)` or `(0, ±1)`; directions are raw `(y, x)`, `σ(y, x)`, `(h, ρ − R)`; the cone's `h`; `|y − c| − r`; `(y − foot)·side` with `side` a cross of two units. No scaled frame or squared distance found.
5. **Spread** — bound and wrap held by derivation (`asin(x) ≤ x/√(1 − x²) ≤ x/(1 − x)`; the start is decided on `shorter − image`). The bound's factor is unpinned (M4), and its radius guard panics (F2).
6. **Order** — held. `Positive` needs `gap − (r₁ + r₂)` past the band; `Zero`/`Negative` graze; a straddle goes to `escalate`. Unpinned through `offer` (M7).
7. **One site each** — held with two notes. `region::straddle` (`:226`) and `in_band` (`:217`) have identical bodies. `window_middle` makes a second reach (the chord), as disclosed.
8. **Face side** — held by inspection, likely. `h·(n × τ) = (N·τ)·(N·(h × n))`; the second factor is zero only where the leg's plane is tangent to the surface. `torus_region::tests::a_spline_patch_reaching_a_crest_reads_no_wrong_side` green in the slow set.
9. **The end read once** — held; cost in F7.
10. **Genuine limits** — FALSIFIED in part (F4).
11. **What moved** — held. Test-name diff over the touched files matches the body: one row deleted (`every_candidates_side_is_the_meetings`), four renamed, nine added. Fast sets 9381 passed (geom-core, geom-brep, topo; 9379 plus two probes). The diff's slow set 11 passed. ε 1e-6 and 1e-12: 330 passed each on the region/ray_walk/section/on_surface/solved/ladder/roster rows; the whole-package ε step I leave to the hosted run (success).
12. **Mutants** — the body's table re-run for four readers, each red on exactly the rows named: section side (3 geom-brep + 1 topo), order (1), end (6), start (3). Uncovered guarantees: F3.
13. **Deviations** — `Option<T>` reach adds no bound and reads the same (the `None` path is one `decide`). The chord argument: not falsified; a chord understates only past two thirds of a turn inside one window. Wording in F8.
14. **CI** — held. On the head: change filter, test (kernel), slow set, corrupt input, mesh budget, closure all success with every step green; `lint` red on step 12 only, the one gate `no-extra-real-bounds` at `within_band.rs:517`, the same line at `7a3fd5cd`. `argmin-folds.sh`: reverting the edit gives `FELL crates/topo/src/ray_walk.rs closest: 1 -> 0`. `sym/scalar.rs:603` holds `sign_within`; the roster row is green in the slow set. See F9.
15. **The sweep** — mine was shaped on who consumes `into_parts`, `Landing` and `CoMeeting` and on which composite windows reach each `landings` arm. It found F1, which the body's method-name pattern could not match (`on_leg` is a closure over `section_of`).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7; Q8 partly (`region.rs` read in most of its length, not end to end).

- **Q1 · `on_surface.rs:1234` vs `cross.rs:941–944` · sure.** `reach_of` is called "the one site a meeting's reach is made", and `cross.rs` already holds the same `Solved → None, Proposed → Some(found.along())` match for the end rule. Two spellings of which places have a reach.
- **Q1 · `region.rs:1376–1420` vs `:1426–1448` · likely.** `Places::spread`'s `Some(reach)` arms restate `Placing::place`'s start rule with a different door (`decide_reaching_signed` and a hand-mapped graze, against `advance_as`/`apart_as`). The door already takes `None`, so one of them could be the other.
- **Q1/Q7 · `ray_walk.rs:286–293` · sure.** `Crossings` now holds a span and a reach per crossing. `closest` reads only reaches, `first_count_as` only spans. A crossing offered by `push_span` and read by `closest` is ordered at `at` alone. No caller does that today.
- **Q1 · `region.rs:217–228` · sure.** `in_band` and `straddle` are the same function twice; "one site" is true of the name only until the class changes.
- **Q2 · `region.rs:552–554` · likely.** The chord argument is a comment asserting an invariant ("a band wide", "far less than a third of a turn") nothing enforces; see F8.
- **Q3 · `ruled_region_rows.rs` `a_kept_crossing_is_placed_round_a_circle_with_its_reach` · sure.** Its fixture cannot tell `R·a/(R − a)` from `a` (M4).
- **Q4 · `region.rs:468–479`, `solid_contain.rs:440–444` · sure.** The premise the text now cites (no bounded reach) was introduced by this PR and is not what three producers do (F4). The code is as it was; the sentence drifted from it.
- **Q5 · `ray_walk.rs:318–320` · sure.** `push_reaching`'s doc promises `first_count_as` a span no reader takes (M5).
- **Q6 · the window's chord · likely.** Disclosed as "possible follow-up … not filed". It is a narrowing (no speed on `Undecided`), so it owes a row or a written reason at `window_middle`.
- **Q7 · `region.rs:1391–1397` · sure.** A decision whose non-`Positive` outcomes are declared unreachable is the wrong shape; a refusal arm costs one line (F2).
- **Q7 · `on_surface.rs:1128–1138` · unsure.** `Reached::into_parts().0` appears 14 times in rows and tests; the "no point alone" rule is a naming convention there. Fine for tests, worth a glance if production code starts to spell it.
- **Structural-fix trap · sure.** The unit closes "a reader after `meet` reads the candidate alone" and leaves one such reader inside the function it rewrote (F1).

## What I executed

- Build of the head in `/home/user/review-r1-target`; `cargo nextest run --profile ci -p geom-core -p geom-brep -p topo`: 9381 passed.
- The diff's slow set by `scripts/slow_set.py --new-expr` over `check-fast-set-times.py --new-since 7a3fd5cd`: 11 passed. ε 1e-6, 1e-12 on 330 rows: passed.
- Ten env-switched mutants (one build): 1, 2, 3, 6 red as the body says; 4, 5, 7, 8, 9, 10 green alone, and green together on the whole geom-brep + topo fast set and the slow set.
- Probes: the window scan (40 000 span ends × 5 offsets), `decide_reaching_signed`'s class at two bands, a 5e-10 circle leg, an in-gap `far_spline` family (all `InBand` or `Blocked`, no skip).
- Gates: `no-extra-real-bounds` at both shas; `argmin-folds` with and without the edit. fmt and clippy locally. Hosted step conclusions for every job on the head.

**Not executed:** `sweep` and `editor-core` fast sets locally (hosted test and closure jobs are green); whole-package ε rows locally; rustdoc; the nightly rows; F2 and F6 end to end; a counterexample to the chord bound.

## Deviations

- Reach as `Option<T>`: better than the brief, nothing owed.
- `None` for zero: better, nothing owed.
- The window's chord: a narrowing, disclosed, unscheduled (Style Q6).
- The refusal text: measured and filed (two rows).
- `Leg::place` on `Leg<T, Places<T>>` only: neutral.
- Silent: the whole-turn read's cost (F7); the two unnamed `CrossingUnread` producers (F4); the loss of the last built `CrossingUnread` row (F3, M10).
