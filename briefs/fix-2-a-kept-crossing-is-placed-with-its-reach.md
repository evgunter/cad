# Second fix list: a kept crossing is placed with its reach (PR 9241, both delta re-reads of `2b60f270a45`)

Both delta reports are below, verbatim. R1 and R2 are dispatch-order labels and nothing else. Both reviewers APPROVE-WITH-FIXES with no MAJOR: the two first-round MAJORs hold under each reviewer's exact-oracle scan. Every finding is TAKEN unless an item says otherwise.

**This pass rides with the End resolution you were sent at 10:37Z.** Do it as one pass:
- the main merge and the End resolution commit, as already asked, in their own commits;
- then this list, in as many commits as suit you.
I read the whole delta myself; there is no third review. Push when the list is done and the local sets are green, then report.

## Rows to keep

1. **R1's two rows,** from `scalar/review-kept-crossing-r1` @ `a3aeb0d05`. Take the two test commits only, not R1's merge of your head.
   - `ruled_region_rows::a_steep_crossing_joined_to_the_edges_end_is_reached_from_the_end` (R1 D1; R2 1 `n14` is the same mutant). At sine 1e-2, the joined end's reach is the length over the run from the end, not the bracket's own length. `a_crossing_read_as_the_edges_end_carries_its_reach` reads only sines where the bracket holds the end, and its `reach >= tail` cannot tell the two reaches apart (R2 style, `ruled_region_rows.rs:1393-1422`). Keep both rows, and make sure one of them goes red under `n14`.
   - `region::tests::a_point_beside_the_start_within_its_reach_of_the_diameter_spreads_both_ways` (R1 D2). The half turn's widened image. `a_candidate_across_the_antipode_is_read_on_the_half_turn` sits where both branches agree to within the band. Keep it as well, and say in its comment what it pins.
2. **R2's joined-end section row,** from `scalar/review-kept-crossing-r2` @ `72200493`: `r2_delta_a_joined_ends_section_side_is_read_with_its_reach` (R2 1 `n21`, `on_surface.rs:1497`).
   - Give it a name without the `r2_delta_` prefix, in the file's own style.
   - It must be red under a mutant that hands the joined end's section side `None`.
3. **R2's exact-oracle end scan,** `r2_delta_an_end_scan_against_the_exact_crossing` (same branch). Keep it as a row if it runs under the gate's time bar at the sizes it needs. If not, keep a sample that still fails under `n14` and the zeroed `reach_to_end` and `past_the_end` arms, and say in the body what was cut. Same naming rule. The span-end count probe stays a probe.

## Arms no row reaches (R1 D3; R2 1 `n20`, `n15a`, `n15c`; R2 3)

4. **The `several` joined roots arm** (`on_surface.rs:1239`). It reads the whole span "because the others' parameters are not carried", while `OnSpan::Joined` carries the run's hull one field over (R1 Q7). R2 4 counts the cost: the whole span's length as the reach.
   - **Fix:** if the run's hull encloses every joined root, read the reach over the hull and say so at the site. If it does not, write at the site why the whole span is the bound.
   - Build a row that joins several roots at an end. If no built geometry reaches the arm, say so with what you tried, and the arm goes on the row in item 8.
5. **The steep `BRACKET_SIDE` arm's arc** (`walk.rs:1233`) **and the stretch arm's arc** (`walk.rs:1294`). Each, zeroed, is green.
   - At each site, say which scalar and geometry reaches the arm, and why no row does yet.
   - For the stretch arm, also say why the arc covers inward only (R2 3: if the root lies on the continuation, the meeting is the end's own point). If that is not the reason, cover the outside too.
   - Both arms go on the row in item 8.
6. **`Crossings::reach` reads `to − at` alone** (R1 D3, last bullet). Make it a bound for any span: the larger of the two sides. If that is not cheap, say at the site that `closest` is never offered an asymmetric span, and why.

## Item 7's fallback (R1 D4, R2 2: both raise it; the count is reproduced exactly by both)

7. **The fallback stands for this unit.** The reason holds: `Along::decide_every` is shared with the booleans and the store door. What is owed is the truth at the site and a schedule.
   - **`RayFault::Blocked`'s doc** (`ray_walk.rs:111`) says a blocked fault is a limit "that no tolerance moves". `CrossingUnread` is now documented as one the band may move, and stands `Refusal::Unsettled`. Make `Blocked`'s doc true of every variant it holds: name `CrossingUnread` as the one a band may move, and point at the row in item 8.
8. **File one row** under `work/scalar/` (`python3 scripts/work.py new ... --kind issue --program scalar`; P2, cost your estimate) that holds this unit's residue, with `file:line` citations:
   - **CrossingUnread's class.** The three bounded producers (`Reads::Neither`, two roots apart, a crossing against a crease) are filed `RayFault::Blocked(CrossingUnread)` in the walk and stand `Unsettled` at rest. `Blocked` outranks an in-band reading with a margin, so a walk holding both shows the user the one with no margin. Include the reason the fix pass fell back. Include the two producer classes with no built row (`sup_speed` none, two roots apart). Include both reviewers' count: 5,000 `Blocked(CrossingUnread)`, 4,505 in band, 30,495 landings of 40,000.
   - **The unpinned arms** from items 4 and 5 that no row reaches.
   - **The tour,** if item 9 cannot measure it.
   Give it `refs: [the-crossing-reach-left-second-homes]`. That row is unchanged.

## Costs

9. **The tour** (R1 D5, R2 4). Measure it now if your box has the disk. Clear stale target directories first: your earlier attempt ran out of space. Put the number in the body beside the 1,452 → 1,592 region count. If it cannot be measured, it goes on item 8's row with the reason.
10. **The 0.34 s window row** (R1 D9: `a_windows_section_side_is_read_with_its_reach`, 400 builds, under the hosted bar). Cut its builds if the guarantee survives a smaller sample, and say what it still covers. Otherwise leave it.

## Docs and style

11. **`Placing::place`'s doc** (`region.rs:897-902`) still offers a reach-less place for "a crossing on the course" (R1 D8). Its one production caller is `Placing::reach`, for an edge's own ends. Say that.
12. **`reach_of`'s `Option<(T, bool)>`** (`on_surface.rs:1229-1252`, R2 style). The bool's meaning lives in the doc only. Give it a name in the type: an enum, or a struct with a named field.
13. **A touch becomes `Bracket::End(t, None)` with no reason at the site** (`walk.rs:1543`, R2 style), where every other `End` site has one. Give it its reason. After the End resolution, give it whatever the resolved `End` carries.
14. **The open end reads its far bound through a bare `decide`** before the door reads both bounds (`region.rs:988-998`, R2 style, unsure). Read it through the door. Or, if the bare read is the door's own first bound, say so at the site.
15. **`spread` beside the start** (`region.rs:1436-1452`, R1 Q7, unsure). A point within its reach of the diameter spreads to nearly the whole turn, so a place of `π` comes back for a point near the start. One sentence in `spread`'s doc.
16. **The PR body** (R2 5). Its upper half describes the first head: "`None` for a solved root and a joined end", the first mutant table, and "the open question below". Rewrite it to describe the head you push, with the End resolution in it. Every disclosed residue names item 8's row.

## Not taken

- **R1 D6 (`in_plane` reads an edge's section at its middle alone, `region.rs:432`)** is base behaviour, not this unit's subject, and not built. I log it; leave it.
- **R1 D7** is resolved by the End resolution commit.

## Report

- The merge commit, and whether it had conflicts.
- The End resolution commit: sha, and what it changed by file.
- Each item above: done, or why not, with the sha that does it.
- Item 8's row id.
- Local results: geom-core, geom-brep and topo fast sets; the diff's slow set; ε 1e-6 and 1e-12 on the touched rows.
- The mutants for items 1-3 and 6, each red.
- CI on the pushed head, once it is in.

---

## R1's delta report (verbatim)

# Delta review r1 — PR 9241 at `2b60f270a450512ab44b7dc79f9c28ec99ff33f1` (first round: `7c3afa6da66`)

## Verdict: APPROVE-WITH-FIXES

No MAJOR. Both first-round MAJORs are fixed and pinned, and I could not break the end-read reach, the window's section side, the circle spread or the refusal classes with an exact oracle. What remains is five guarantees no row pins (two of them now have rows on my branch), and three residues the body discloses without scheduling.

Rows branch `scalar/review-kept-crossing-r1` @ `a3aeb0d05` (the fix head merged in, two rows added, both GREEN at the head and red under their mutants):
- `ruled_region_rows::a_steep_crossing_joined_to_the_edges_end_is_reached_from_the_end`
- `region::tests::a_point_beside_the_start_within_its_reach_of_the_diameter_spreads_both_ways`

## Findings

**D1. MINOR · DEMONSTRATED (mutant green, oracle red) · sure — a joined end's reach is pinned only where the crossing's own bracket holds the end.** Mutant: `reach_of` (`on_surface.rs:1229`) returns `place.reach()` for a joined end, the bracket's own length instead of the length over the run from the end. Green on the whole geom-core + geom-brep + topo fast set and the slow set. Under it, at sine 1e-2 a crossing 1e-7 short of the edge's end is handed on at the end's point with reach 1.1e-16 (shortfall 1.0e-7 against the model's crossing; the same at ε 1e-12 with 1e-10). The ported row reads sines 1e-3 to 1e-5 only, where the band's bracket contains the end. This is not the body's "joined end's reach dropped" mutant, which is red. Row pushed.

**D2. MINOR · DEMONSTRATED (mutant green, fuzz red) · sure — the half turn's widened image has no row.** Mutant: `region.rs:1448` keeps `place = half` but the bare `image`. Green on the same sets. Under it my seeded search finds a spread wrong by 3.14 (a point 9.8e-4 from a true place 5.5e-5 behind the start, reach 1e-3). `a_candidate_across_the_antipode_is_read_on_the_half_turn` sits where `half − R·s` is 1e-6, so it cannot tell. Row pushed.

**D3. MINOR · DEMONSTRATED (mutants green) · sure — three more arcs no row pins, two disclosed and unscheduled.**
- `several` joined roots → the whole span (`on_surface.rs:1239`): mutant (the single-root run instead) green; my oracle scan never reached a `several` end either.
- The steep `BRACKET_SIDE` arm's arc (`walk.rs:1233`) and the stretch arm's (`walk.rs:1294`), each mutated to zero: green. The body says so ("no fixture reached them"). Neither site says why it has no row, and no row under `work/` schedules one. Brief claim 2's last point: not met.
- `Crossings::reach` (`ray_walk.rs`) reading `to − at` alone: green. No caller offers an asymmetric span to `closest`.

**D4. MINOR · BY-INSPECTION · sure — item 7's fallback is better than the text it replaces, is not the item's letter, and is not scheduled.** The text is now true of every producer, and `Refusal::Unsettled` matches `roots.rs`. But the three bounded producers still file `RayFault::Blocked` in the walk while standing `Unsettled` at rest: one refusal, two classes, and `Blocked` still outranks an in-band path. The reason given (changing `Along::decide_every`, shared with the booleans and the store door) is real. `the-crossing-reach-left-second-homes` carries `Reads::Neither` as evidence and is unchanged in the delta; the two-roots and crease producers are on no row. Two of the four producer classes have no built row (`sup_speed` none, two roots apart), as disclosed.

**D5. NOTE · sure — item 15 is half measured.** 1 452 → 1 592 refusals over the 270 region rows is the body's count; I did not re-take it. The tour was not measured (disk), and that is not scheduled.

**D6. NOTE · BY-INSPECTION · unsure — `in_plane` still reads an edge's section at its middle alone** (`region.rs:432`, `on_leg(edge.at(mid), None)`). The body lists it with the disposition "an edge's own middle". The middle is a solved point, but it stands for the whole edge: an in-plane edge that passes the section's bound (a great-circle arc through a sphere's pole, in the meridian's plane) is read on one half by its middle. Base behaviour, not a searched crossing; I did not build it.

**D7. NOTE · sure — one bracket, two enclosures.** `Bracket::length` is zero for an end and `Bracket::reach` is its arc (`walk.rs:1120–1134`). `Held`'s `Encloses` (`cross.rs:284–291`) and `Held::along` read the zero, so the storing door and the booleans' readers take an end meeting as exact where a leg reads up to `speed · run`. Disclosed, with the rows that went red otherwise. No reader after `meet` or `landings` goes through that door: `reach_of` is the only one, and its joined arm reads `along().over()`, the parameters, not the length. Not scheduled here; your context says 9249 resolves it.

**D8. NOTE · sure — `Placing::place`'s doc still offers a reach-less place for "a crossing on the course"** (`region.rs:897–902`). Its one production caller is `Placing::reach`, for an edge's own ends.

**D9. NOTE · sure — the ported window row costs 0.34 s on my box** (`a_windows_section_side_is_read_with_its_reach`, 400 builds). The hosted time check is green, so the gate's build reads it under 0.25 s; it is the one new row near the bar. All 23 new rows together cost about 0.55 s.

## Claims

1. **Every first-round finding fixed as ruled** — held for 15 of 17; item 7 is the fallback (D4), item 15 partial (D5).
   - 1: fixed. Oracle below; `a_crossing_read_as_the_edges_end_carries_its_reach` and `…_carries_its_arc` red under their mutants (walk arms `reach_to_end` and `past_the_end` zeroed: red).
   - 2: fixed. `section_of(y, reach, row, band)` is the one door (`on_surface.rs:998`); `section_reaching` is gone; my first-round row is green, and red when `on_leg` is handed `None`.
   - 3: fixed. No `unreachable!` on a decision in `spread`; a 5e-10 cone parallel and a 3e-10 circle graze.
   - 4: fixed. 316 499 decided samples (reaches 1e-9 to 0.7, a quarter of them within 1e-12 of the antipode, a quarter beside the start): worst miss 0. Sign-alone mutant red.
   - 5: fixed as an arc (`window_middle`, `length_hi`); chord mutant red.
   - 6: fixed. `(2e-5 − 5e-9, 2e-5)` and its mirror read `Straddle` at both bands; `(2e-5 + 5e-9, 2e-5)` reads `InBand` and `Positive` at the tighter band. First-bound mutant red.
   - 8: every first-round survivor is red now: M4 (1 row), M5 (3), M7 (1), M8 (1), M9 (1), M10 (1), and "one reach" (1).
   - 9–14: done as listed. `straddle`, `advance_as`, `apart_as` are gone; `Crossings` has one store; `Place::along` is the one match; the third kind is spelled at `ladder.rs:78` only.
   - 16: the open end is fixed (mutant red); the `ROOT_ON` row is measured.
   - 17: `every_door_name_carries_a_listed_prefix` passes in my fast set. The window-oracle red has an open GREEN row on main (`main-red-the-window-oracles-pinned-red-reads-radius-as-a-size`); I did not re-run it at main.
2. **No end-read crossing carries a reach it does not have** — held on what I built.
   - Oracle: a straight edge through a known point, so the model's crossing is exact. Sines 1e-2 to 1e-5, bands (1e-9, 1e-8) and (1e-12, 1e-11), the edge's end from 30 zero bands short of the crossing to 30 past it in steps of a tenth of a band, at the edge's stop and at its start: 9 616 readings. Worst `distance − reach` over every landing: 1.1e-16.
   - A crossing just past the end never lands: within the band's zero it grazes, in the gap it is in band on `ROOT_ON`, beyond it is no meeting.
   - Every `End` site hands on `None` (only `f` proved zero) or a bounded arc, with the reason at the site.
   - Not falsified, not exhausted: `f64` only; curved edges and the `Interval` straddle arm not built. The unpinned arms are D3; the other door is D7.
3. **One door, complete sweep** — held, with D6. My sweep was by call shape over the four region doors' production code (`section_of(`, `.place(`, `.reach(`, `off_leg(`, `on_leg(`, `into_parts()`, `short_of_end(`, a literal `None` reach). Every hit is on the body's list.
4. **The circle spread is a bound** — held (item 3 and 4 above). The window's reach is an arc.
5. **Each refusal's class** — `InBand` only where a tighter tolerance cures it: held. `CrossingUnread`'s text: true of each producer; the class is D4. **The scan count reproduces exactly**: 5 000 `Blocked(CrossingUnread)`, 4 505 in band, 30 495 landings.
6. **Pinned where read** — falsified for five guarantees (D1, D2, D3); held for the eighteen others I mutated.
7. **Style, prose, cost** — one store and one site where asked. Docs read in the present tense; no status scaffolding found. Cost in D5 and D9. **CI on the head: `lint` ran every step, fmt, clippy and rustdoc included, none skipped** (step 8, the change-filter self-test, is skipped by design). test (kernel), slow set, corrupt input, mesh budget, change filter and `gate ok` are success; closure was still in progress when I read it.

## Style

Questions exercised: Q1, Q3, Q4, Q5, Q6, Q7. Q2 and Q8 only on the delta's own sites.

- **Q1 · `walk.rs:1120–1134` · sure.** `length` and `reach` are two answers to "how long is this bracket" on one type, told apart by a doc paragraph (D7). The fix that closed "a reach of zero" did it by adding a second length.
- **Q1/Q4 · `region.rs:468–480` with `solid_contain.rs` `refusal` · likely.** `Blocked` in the walk and `Unsettled` at rest for the same refusal; the comment at the arm ("no reading of it carries a margin") is what reconciles them.
- **Q3 · `region::tests::a_candidate_across_the_antipode_is_read_on_the_half_turn` · sure.** Its fixture cannot tell the widened image from the bare one (D2). Class: a row placed where the two branches of a select agree to within the band.
- **Q3 · `ruled_region_rows::a_crossing_read_as_the_edges_end_carries_its_reach` · sure.** Three sines, all in the regime where the bracket holds the end (D1).
- **Q5 · `region.rs:897–902` · sure.** D8.
- **Q6 · the two unpinned arms, the tour, the fallback · sure.** Three disclosed residues, none with a row under `work/`. "Unpinned: …" in a PR body is not a schedule.
- **Q7 · `region.rs:1436–1452` · unsure.** Beside the start, within its reach of the diameter, the spread is nearly the whole turn, so any bounded leg straddles. Sound; a caller could be surprised by a place of `π` for a point near the start.
- **Q7 · `on_surface.rs:1239–1251` · unsure.** `several` falls back to the whole span because "the others' parameters are not carried", while `OnSpan::Joined` carries the run's hull one field over.

## What I executed

- Fast sets at the head, geom-core + geom-brep + topo, `--profile ci`: 9 519 passed. The diff's slow set (15 rows, by `slow_set.py --new-expr` against the merge base `0e0cb698`): passed. ε 1e-6 and 1e-12 on 408 region, ray-walk, section, on-surface, composite, solved and ladder rows: passed.
- 24 env-switched mutants on 1 082 rows each. Red: 1–11, 14, 15, 16, 22, 24, 25, 26. Green: 12, 17, 18, 19, 21, 23, and green together on the whole fast set (9 406 rows) and the slow set.
- Probes: the end-reach oracle (also under mutants 12 and 17), the circle fuzz (also under 18), the 40 000-step scan, the door's class at two bands.
- Hosted check runs and step conclusions on the head. `cargo fmt --check` on my rows.

**Not executed:** `sweep` and `editor-core`; the tour; the whole-turn refusal count; the `Interval` lane of the oracle; a curved-edge oracle; the main reds at main; rustdoc locally (hosted ran it).

**Isolation:** I read no other label's branch, no PR comment, no `analysis/` branch and not `scalar/orchestrator`. Merging the head into my rows branch listed file names under an `analysis/` directory that main's tree carries; I opened none.

## Deviations

- The joined end's reach read off the carrier's speed, not a cover ball: better, with the row that went red otherwise named.
- `Bracket::length` kept at zero for an end: a narrowing, disclosed, owed to 9249 (D7).
- Item 7's fallback: better than the false text, short of the letter, unscheduled (D4).
- The antipode "selected, not decided": sound as built (the fuzz), with the reason given.
- The tour unmeasured: disclosed, unscheduled (D5).
- Silent: none found.

---

## R2's delta report (verbatim)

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
