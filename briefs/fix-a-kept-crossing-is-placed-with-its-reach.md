# Fix list: a kept crossing is placed with its reach (PR 9241, both reviews of `7c3afa6da66`)

Both reviews are below, verbatim (R1 and R2 are dispatch-order labels and nothing else). Every finding is TAKEN unless an item says otherwise. Where an item says "fix", fix it; where it says "fix or file", fix it if it stays inside this unit's readers, and otherwise file a row and write the reason at the site.

**First, merge 9176's head** (`scalar/a-legs-section-side-reads-every-candidate` @ `5364339ce` or later). It carries 9147's final head, so the `no-extra-real-bounds` red at `within_band.rs:517` should clear and `lint`'s fmt, clippy and rustdoc steps will run on your head. Both reviewers note those steps were skipped.

## MAJOR: the unit's own defect, still present at two readers

1. **A crossing read as the edge's own end carries a reach of zero** (R2 1, MAJOR, measured; R1 F6, NOTE; R2 7). Where `closed` cannot close a bracket (`BRACKET_SIDE | BRACKET_BAND`) and the end reads ON, `near_end` returns `Meeting::End`. `Bracket::End` has length zero, so `reach_of` gives `Some(0)`, while the model's crossing can stand up to the band's zero ÷ sine from that end. R2 measures `Leg::place` reading `Ok(None)` past a corner the model's crossing is short of.
   - **Fix:** this arm hands on the reach it actually has: the stretch from the end over which the curve reads within the band, bounded from above. If the arm cannot bound it, it refuses typed with its window. It never returns `Some(0)` for an arc it stands for.
   - Then go through every `End` site. Each one gets `None`, if it is a solved end with no arc, or its bounded reach, and the reason is written at the site. The body's "`None` for zero" becomes true of every site.
   - Port R2's probe `r2_probe_an_end_read_crossing_has_no_reach` as a row, under a name without the probe prefix, at sines 1e-3, 1e-4 and 1e-5. It must go red if the arm hands on `Some(0)`.
   - This is 9147's arm, read by this unit's reach. It is in scope because the unit's subject is "no kept crossing leaves `meet` read at its candidate alone".
2. **The in-band window's section side is read at its middle alone** (R1 F1, MAJOR, red row). In `region.rs:464`, `on_leg(y)` calls `curve.section_of(y, …)` and drops the reach that `off_leg` was just given.
   - **Fix:** the window's section side reads with its reach. That needs a door: `SurfaceCurve::section_reaching` is private (`on_surface.rs:1009`). Give topo one door that reads a section with a reach, not a second spelling of the same reading.
   - Port R1's red row, `ruled_region_rows::a_windows_section_side_is_read_with_its_reach` (`scalar/review-kept-crossing-r1` @ `67478ad2`). It must be green after the fix and red under a mutant that drops the reach at this read.
   - Then repeat R1's sweep for the class: every reader after `meet` or `landings` that reads a point through a closure or helper (`on_leg`, `section_of`, `.into_parts().0` in production code), not only by method name. List each one in the body with its disposition.

## MINOR: correctness

3. **`Places::spread` can reach its `unreachable!`** (R1 F2, R2 6; both demonstrated). A circle leg's radius is decided positive only at `Band::least()`, so `radius ± reach` can both fall in the band's zero.
   - **Fix:** a refusal or a graze arm, as the base read there (`apart_as`). No `unreachable!` on a decided outcome.
   - Answer R2's two unsure notes at `region.rs:1393` and `:1405` (the signed door comparing a radius with a reach, and `Negative` being impossible) in the same change.
   - Make both reviewers' probes rows: R1's cone at `v·sin α = 5e-10`, and R2's 3e-10 radius with a 2e-10 reach.
4. **The circle spread is understated across the half turn** (R2 3, demonstrated). `arc` picks the way round by the sign of `y·v_ref`. A candidate and its true point on opposite sides of the start's antipode differ by up to `√2·a`, which is past `R·a/(R − a)`.
   - **Fix:** the bound holds at the antipode. Either the side choice is decided with the reach (a straddle across the antipode refuses or takes the larger arc), or the image covers it.
   - Port R2's probe `a_candidate_across_the_antipode` as a row.
5. **The window's chord is not a reach** (R2 2, demonstrated by a unit probe; R1 F8 and style Q2/Q6). A window is a band wide across the leg's plane, not along the edge, and an edge lying near a parallel can follow it round most of a turn.
   - **Fix or file:** give the window an arc reach rather than a chord (look at how `cross.rs:965-987` widens a touch's window by its in-band arc). If no built reading can produce such a window, say so with the evidence (R2's probe of a rim beside a parallel refused first), and write that as the reason at `window_middle` in place of the false sentence. File a row either way if the chord stays.
6. **`Unreached::InBand` is returned where only a straddle is possible** (R1 F5, demonstrated). `solved.rs:221-227` returns `InBand` from one bound before reading the other.
   - **Fix:** read both bounds before the class is chosen. Pin it with a row at two bands, so the diagnostic no longer offers a cure a tighter tolerance does not give.
7. **`CrossingUnread`'s narrowed text is false for producers that have a bounded reach** (R1 F4, R2 5; both demonstrated). The text names one class, "no reach it could bound; no tolerance moves it", but four producers reach `landings`:
   - `sup_speed` none (`composite/walk.rs:276, 340, 880, 1046`), a genuine limit;
   - `Reads::Neither` (`cross.rs:962`);
   - two roots apart at some candidates (`cross.rs:1800`);
   - a crossing against a crease (`composite/walk.rs:1368`).
   **Fix:** the last three have a bounded reach that straddles, and a looser band moves each one. Route them through the straddle and in-band class (`region::straddle`, `RayFault::InBand`), which their reach supports, and keep `CrossingUnread` for the genuine limit alone. Then its text is true of every producer.
   - If one of them cannot carry its reach to `landings`, give `CrossingUnread` a text true of each producer and of its `Refusal` kind. `roots.rs:242` says `Unsettled`, while topo says `Limit`.
   - Pin one row per producer class. R1's M10 shows no row produces `CrossingUnread` any more.
   - Re-measure R1's scan (10,000 of 40,000 span ends give `Blocked(CrossingUnread)` for a crossing with a 2e-5 reach) and put the count in the body.

## MINOR: guarantees no row pins (R1 F3, R2 4; bilateral)

8. Pin every guarantee **where it is read** (`landings`, `offer`, `Leg::place`), not at its helper. Each row below must go red under its mutant:
   - the window arm's reach at `region.rs:464` (R1 M9, R2 m1);
   - the unsided meeting's `off_leg(point, reach)` at `:523` (R1 M8, R2 m2);
   - `offer` pushing `spread.image` at `:1275`, with two crossings whose spans overlap on a built path (R1 M7, R2 m8);
   - the order's allowance taking both reaches (R2 m4);
   - the circle image's factor `R·a/(R − a)` against `a`, on a fixture where `a` is not tiny beside `R` (R1 M4, R2 m11);
   - a reach not short of the radius, and an image that wraps the start (R2);
   - `push_reaching`'s span read by `first_count_as` (R1 M5). Either a reader takes it, or the doc stops promising it; see item 10.
   - Re-run every mutant from both reviews against the new rows, and put the table in the body.
   - Fix `geom-core/src/solved/rows.rs`'s "zero against a sign" case (R2), which is really `Negative` against `Positive`, so `m12` is pinned in geom-core and not only in topo.

## Style (both reviewers, each taken)

9. `region::in_band` and `region::straddle` have the same body. Make them one site that files the fault, or make the difference real (R1 Q1, R2).
10. `Crossings` keeps `spans` and `reaches`, two stores of one fact, and `closest` and `first_count_as` each read one of them. Make it one store, read by both (R1 Q1/Q7, R2).
11. `Places::spread`'s start reading re-spells `Placing::place`'s through another door. Make one of them the other: the door already takes `None` (R1 Q1, R2).
12. `reach_of` is called "the one site a meeting's reach is made", but `cross.rs:941-944` spells the same `Solved → None, Proposed → Some(along)` match. Make it one site (R1 Q1).
13. The reason `offer` may read `y` and `t` alone sits at `side_at_closest_as`. Move it to `offer`, where they are read (R2).
14. The third in-band kind is written out three times (`ladder.rs:77`, `:97`, `ray_walk.rs:109`). Give it one home that the other two point to (R2).
15. **The whole-turn read's cost** (R1 F7) is disclosed but not measured. Measure what newly refuses on the touched rows and the tour, and put the count in the body.
16. **Wording:**
    - `window_middle`'s "a band wide" (R1 F8): see item 5.
    - The open end that reads `Negative` at one bound and `Zero` at the other is a straddle (R1 F8, conservative): fix it or say why at the site.
    - `landings-files-the-composites-root-on-window-as-blocked` says "Not measured on a fixture" (R2). Measure it with the reviewers' probes, or say why not.
17. **Local reds** (R2 9). After merging 9176, check `geom-brep curve_face::rows::every_door_name_carries_a_listed_prefix` (`BRACKET_BAND` in `composite/walk.rs`) on your head and on main. If it is red on main, file it on GREEN and say so in the body. `bounds_census::every_sole_bracket_bound_door_is_in_the_roster` is main's, and its GREEN row is being filed by 9203.

## Report

- Push the fix pass. Run the hosted gate, which should now run fmt, clippy and rustdoc.
- Report to the orchestrator: the head, each item with its disposition, the mutant table, the measured counts (items 7 and 15), and CI per job. Then hold.
- **A delta re-read follows.** Both reviewers re-read the two MAJOR items and anything else the pass changes in their readers.

---

## R1's report (verbatim)

# Review r1 — PR 9241 at `7c3afa6da6623c906ce55b15f2affe0c48f98ea5` (base `7a3fd5cdae8`)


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

---

## R2's report (verbatim)

# Review — PR 9241 at 7c3afa6d (base 7a3fd5cd): a kept crossing is placed along a leg with its reach


**Verdict: NOT-MERGEABLE-AS-IS.** The design is sound where it reaches and every reader the body names does read the reach, but one kept searched crossing still leaves `meet` with a reach of zero (finding 1, the unit's own subject), and three of the six readers are not pinned where they are read (finding 4). The fix set is small.

Probes are on `scalar/review-kept-crossing-r2` (`841ff421`, two commits on the frozen head, no trailers). Run:
`cargo nextest run -p topo --no-capture -E 'test(/r2_probe/) & (test(/^region::/) | test(/ruled_region/))'`

## Findings

1. **MAJOR · DEMONSTRATED (measured wrong value) — a shallow crossing the composite reads as the edge's own end is handed on with `reach: Some(0.0)`, and is dropped past a corner the model's crossing is short of.** `near_end` (`crates/geom-brep/src/curve_face/composite/walk.rs:1032`) returns `Meeting::End(end)` when the bracket cannot close (`BRACKET_SIDE | BRACKET_BAND`) and the end's point reads ON; `Bracket::End` has length zero (`walk.rs:966`), so `reach_of` (`on_surface.rs:1238`) gives `Some(0)`. The crossing then stands up to `zero ÷ sine` from the end's point. Probe `r2_probe_an_end_read_crossing_has_no_reach`, default band `(1e-9, 1e-8)`, an edge running along a ruling:
   - sine `1e-4`, edge end `8e-10` off the plane, `8e-6` m past the model's crossing: landing `reach: Some(0.0)` at the end's point; with a closed corner `4e-6` past the model's crossing, `Leg::place` answers `Ok(None)` (off the leg) where the model's crossing alone answers `Ok(Some(0.5))`.
   - sine `1e-5`: the same, `5e-5` m apart, corner `2.5e-5` on.
   - sine `1e-3`: the same, `8e-7` m.
   This is claim 2's "a reach shorter than the arc it stands for", and the candidate-alone reading the unit closes, on the one arm `reach_of` treats as "an edge's own end". The landing is sideless, so where it is kept and closest it grazes; dropped, the path reads on without it. I did not carry it through a whole face to a wrong inside/outside answer. Base behaves the same (not a regression).

2. **MINOR · DEMONSTRATED (unit probe) — the window's chord is not a reach.** `window_middle` (`region.rs:555`) rests on "a window being a piece of the edge a band wide, which turns far less than a third of a turn". A window is a band wide across the leg's plane, not along the edge; an edge within the band of a parallel's plane follows that parallel. Probe `r2_probe_a_window_round_most_of_a_turn`: a window over `5°..355°` of the unit circle has chord `0.174`, its middle half a turn away; on a leg ending at `1 rad`, `off_leg` is `true` while the window's point at `0.5 rad` alone places `Ok(Some(0.5))`. I found no built reading that produces such an `Escalated` window (probe `r2_probe_a_rim_beside_a_parallel…`: the pose's offset row refuses first, `InBand`), and base read the middle alone, so this narrows an existing skip; the stated argument is what is false. `cross.rs:965-987` widens a touch's window by its in-band arc, which is where I would look next.

3. **MINOR · DEMONSTRATED (unit probe) — the circle spread is understated across the half turn.** `arc` (`region.rs:1331`) picks the shorter or the longer way by the sign of `y·v_ref`, and `swept` reads a 3D angle. A candidate on one side of the start's antipode, off the leg's plane, whose true point is on the other side, differs in place by up to `√2·a`, past `R·a/(R − a)`. Probe `r2_probe_a_candidate_across_the_antipode`: reach `1.414e-6`, place `π − 1e-6`, image `1.414e-6`; a leg ending `2e-8` short of the true point answers `Ok(Some)` (short of the end) where the true point alone answers `Ok(None)`. Claim 5's bound fails there; the start's wrap holds.

4. **MINOR · DEMONSTRATED (mutants, green) — three readers are pinned at their helpers, not where `landings` and `offer` read.** Each mutant re-reads the candidate alone at one site; the 130 touched rows stay green:
   - `m1`: the window arm in `landings` (`region.rs:464`) passes `None` for the reach;
   - `m2`: the unsided meeting's `off_leg(point, reach)` (`region.rs:523`) passes `None`;
   - `m8`: `offer` (`region.rs:1275`) pushes `None` for `spread.image`.
   `a_windows_middle_is_read_with_its_reach`, `a_point_is_off_the_leg_only_where_its_reach_is` and `two_crossings_are_ordered_on_their_spans` call `window_middle`, `off_leg` and `Crossings` directly. Also green: `m4` (the order's allowance takes one reach, not both) and `m11` (the circle image is the bare reach). No row holds a reach not short of the radius, or an image that wraps the start.

5. **MINOR · DEMONSTRATED (probe) — `CrossingUnread` is narrowed in words to one producer while the other still files it, and that other is moved by the band.** Probe `r2_probe_a_crossing_whose_reach_holds_the_edges_end`: a sine-`1e-3` crossing `1e-5..2e-5` m short of its edge's end is `Blocked(CrossingUnread)` at `(1e-9, 1e-8)`, a sideless landing at `(1e-7, 1e-6)`, and an inside landing with reach `2e-6` at `(1e-10, 1e-9)`. Its reach is bounded (`2e-5`). The variant doc (`region.rs:75`), `Display` and `summary` (`solid_contain.rs:643`, `:791`) and `validate.rs:4723` now say "could bound no reach… No tolerance moves it", `Refusal::Limit`; `Unsettled::Reach::refusal()` in geom-brep says `Refusal::Unsettled` (`roots.rs:242`). The body discloses the producer and files it as evidence; the text it ships is false for it. Claim 10 is falsified for `Reads::Neither`.

6. **MINOR · DEMONSTRATED (unit probe) — `Places::spread` can reach its `unreachable!`.** `region.rs:1393-1396`: with radius and reach both inside the band's zero the door answers `Ok(Zero)`. Probe `r2_probe_a_point_sized_circle_leg_with_a_reach` (radius `3e-10`, reach `2e-10`) panics "a circle leg's radius is positive"; with no reach the same leg grazes. `SurfaceCurve::circle` refuses only a zero or format-small radius (`on_surface.rs:489-510`). Whether a door builds such a leg with a searched crossing on it I did not establish.

7. **NOTE · BY-INSPECTION — `Bracket::End` gives `Some(0.0)`, not `None`**, so it is read twice; the body's "`None` for zero… no doubled K samples" holds for solved roots and joined ends only.

8. **NOTE — CI on the head.** `lint` fails at the `gates` step on `no-extra-real-bounds` alone (`within_band.rs:517`, untouched by this diff); because that step failed, `rustfmt`, `clippy` and `rustdoc` are **skipped** on the head. I ran `cargo fmt --all --check` (clean) and `cargo clippy -p geom-core -p geom-brep -p topo --all-features --all-targets -- -D warnings` (clean). rustdoc did not run on the head, and I did not run it. The body cites runs on `1fd722d3`; the head's own runs are what is below.

9. **NOTE — two local reds that are not this PR's**: `geom-brep curve_face::rows::every_door_name_carries_a_listed_prefix` (`composite/walk.rs: BRACKET_BAND`, base's file) and `geom-core::all bounds_census::every_sole_bracket_bound_door_is_in_the_roster` (`sweep/src/blend/battery.rs`). Neither file is in the diff, and the hosted `test (kernel)` and `slow set` jobs on the head are green.

## Claims

1. **Held.** `Reached`'s fields are private; `into_parts` is the only way out; `CoMeeting` has one consumer outside geom-brep (`region.rs` `landings`). `offer` reads `y` alone for `heading` and `outward_value`, and `Place::value()` gives `t`: claim 8's reading.
2. **Falsified** (finding 1). Otherwise held: `sup_speed` is taken over the piece that holds the bracket; no searched root gets `None`.
3. **Held.** Mutant `m12` (a `Zero` beside a sign read as a decision) is red; the early `Positive` return is monotone. Classes as stated. NaN or infinite reach not probed.
4. **Held, by inspection.** `toward` is `(sin u, cos u)` or `(0, ±1)`; the directions read are `(y, x)`, `−(y, x)`, `(h, ρ − R)`; `Oval.side` is a cross of two frame units; the cone's `h` is a height. No squared or scaled margin.
5. **Ruling: held. Circle: falsified at the half turn** (finding 3). Refusal past the radius and the wrap hold by inspection, unpinned (finding 4).
6. **Held.** The certifying pass reads every other crossing against the closest with the summed reach; `m3` red. `m4` green.
7. **Held for the faults; two more reach sites**: `window_middle`'s chord and `closest`'s sum. The second straddle spelling is finding 5.
8. **Held, by inspection.** `landings` grazes a tangency window before any side is read.
9. **Held.** `short_of_end` has two callers, `Leg::place` and `Leg::along` (another question); `Course::span()` takes no end.
10. **Falsified for `Reads::Neither`** (finding 5); held for `sup_speed`.
11. **Held.** Touched files' rows, 130 tests, green at ε `1e-9`, `1e-6`, `1e-12`, slow-set members included. Hosted on the head: `test (kernel)` (default-eps and the `1e-6`/`1e-12` step), `slow set`, `corrupt input`, `mesh budget`, `closure` all success, by step.
12. **Falsified in part** (finding 4). Red as stated: start (`m6`, `m10`), end (`m7`), order (`m3`), section side (`m5`), reach (`m9`).
13. **Reach type: held** (the dual row pins bit-identity). **Window: falsified** (finding 2).
14. **Held.** Base script reds `closest: 1 -> 0`; `sign_within` is at `sym/scalar.rs:603`. See finding 8 for the skipped steps.
15. **One reader missed**: the end-read meeting (finding 1), which no method-name pattern sees because its reach exists and is zero. My sweep was by type (`Place::Proposed`, `.along()`, `Held`), over `crates/`.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in part: I read `region.rs` 218–640, 920–1070, 1250–1480 and its tests, not the whole file.

- **`ray_walk.rs:286-293`, `:367-372`** — `Crossings` keeps `spans` and `reaches`, two stores of one fact; `closest` reads only `reaches`, `first_count_as` only `spans`. A crossing offered through `push_span` and read by `closest` would be ordered at its candidate alone. No caller does today. A fresh instance of the defect closed. *likely*
- **`region.rs:217-236`** — `straddle` and `in_band` have the same body; "the one site" is a name, and a reader of the fault cannot tell them apart. *sure*
- **`region.rs:1360-1420` beside `:1422-1445`** — `Places::spread` re-spells `Placing::place`'s start reading through another door (`decide_reaching_signed` against `apart_as`/`advance_as`). *likely*
- **`geom-core/src/solved/rows.rs`, "zero against a sign"** — the case reads `0.5·zero − 2·escalate`, which is `Negative` against `Positive`; `m12` leaves this row green. The guarantee is pinned only in topo. *sure*
- **`region.rs:1867-1895`** — the `off_leg` and window rows test helpers; see finding 4. Class: look at every "mutant per reader" row for which function it calls. *sure*
- **`region.rs:552-554`** — a comment asserts an invariant nothing enforces. *sure*
- **`region.rs:272-276`** — the reason `offer` may read `y` and `t` alone sits at `side_at_closest_as`, not at `offer` where they are read. *likely*
- **`ladder.rs:77`, `ladder.rs:97`, `ray_walk.rs:109`** — the third in-band kind is written out three times. *likely*
- **`region.rs:1393`** — the signed door is used to compare a radius with a reach, which is none of the margins its doc names. *unsure*
- **`region.rs:1405`** — `Sign::Negative` cannot arise from a nonnegative magnitude and a positive image. *unsure*
- **`.into_parts().0`** appears about twenty times in rows: the point-alone accessor exists by convention. *likely*
- **`work/scalar/landings-files-the-composites-root-on-window-as-blocked.md`** says "Not measured on a fixture". *sure*

## What I executed

- Built the frozen head; the touched files' rows at three ε (130 tests each); twelve mutants over those rows; six probes; `cargo fmt --check`; clippy on three crates; `work.py lint`; `argmin-folds.sh` at head and with base's script; hosted check runs and step conclusions for the head and the base.
- **Not executed:** the five crates' full fast sets locally (stopped at 450 of 10339; the hosted `test (kernel)` on the head is green by step); `sweep` and `editor-core`; rustdoc; a whole-body point-in-solid run; `Interval` or NaN probes of the door.

## Deviations

- Reach as `T::Value` / `Option<T>`: better than the brief; nothing owed.
- `None` for zero: fine, but see finding 7.
- The window's chord: the argument is false (finding 2); owes a fix or a filed row.
- The refusal text: pinned and filed; nothing owed.
- `Leg::place` on `Places` only: fine.
- Silent: none found beyond finding 7.
