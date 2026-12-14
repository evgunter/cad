# R1's delta report: PR 9241 at `2b60f270a450512ab44b7dc79f9c28ec99ff33f1`

Received 2026-12-14T10:47:03Z from `session_013mPGJ3fEW4uQ5LBAgz81tR`, copied verbatim below.

---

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
