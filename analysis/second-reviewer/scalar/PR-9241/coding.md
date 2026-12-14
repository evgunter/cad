# Coding: PR 9241 review pair (A, B) at frozen head 7c3afa6d

**Source read, only to settle dedup, via `git show 7c3afa6d:<path>`:**
- `crates/geom-brep/src/curve_face/composite/walk.rs:965-970, 1032-1062` and `crates/geom-brep/src/curve_pair/on_surface.rs:1230-1240`. Question: are A F1 (`near_end` `:1032`, `:966`) and B F6 (`:1057-1064`, `:968`) one arm? Yes. The `BRACKET_SIDE | BRACKET_BAND` refusal (`:1058`) leads to `Meeting::End(end)` (`:1061`). `Bracket::End`'s length is `T::zero()` (`:969`), and `reach_of` returns `Some(found.along().arc())` (`on_surface.rs:1238`).
- `crates/topo/src/region.rs:423-425, 459-465, 520-525, 551-559`. Question: is B F1 the same as A's m1, A F2 or A's claim 8? No. Line 464 is `Ok(off_leg(y…, Some(reach)) || !on_leg(y)?)`, and `on_leg` (`:423-425`) is `curve.section_of(y, D::COMPONENT, band)` with no reach. A's m1 (= B's M9) drops the `Some(reach)` passed to `off_leg`. A F2 is about the size of the chord `window_middle` makes (`:555-559`). B F1 is the `on_leg` half, which no A item touches.
- `region.rs:1388-1406`. Question: are A's style items at `:1393` and `:1405` the same as A F6 / B F2? Same block, different defects (see below).
- `crates/topo/src/ray_walk.rs:285-330`. Question: is B's M5 the same as the two-stores style item? No. `push_span` pushes `reaches: None` (`:313`); M5 mutates `push_reaching`'s span (`:325`).

Nothing else was read.

## Fairness
- **Same inputs.** Both reviews ran on the same frozen head (A cites `7c3afa6d`, B the full sha), with the same base and the same brief.
- **Both reports are whole.** Each has a verdict, findings, all 15 claims, a style section (Q1-Q7, Q8 in part), executed / not-executed lists and deviations. Neither shows an interruption, a truncation or a lost session.
- **Disclosed asymmetries, none unfair:**
  - A stopped its local five-crate fast set at 450 of 10 339 and relies on the hosted `test (kernel)` run, which is green by step. B ran geom-core, geom-brep and topo locally (9381 passed).
  - A reports two local reds outside the diff that B's run does not show. That is an environment difference, not a defect of the pair.
  - B's probing was wider (a scan of 40 000 span ends, ten mutants); A ran six probes and twelve mutants.
  - Both read `region.rs` only in part.
- The verdicts differ (A NOT-MERGEABLE-AS-IS, B APPROVE-WITH-FIXES), and each rests on a different MAJOR.
- **The pair is fair.**

## BILATERAL
1. **A shallow crossing read as the edge's end gets reach zero.**
   - A F1: MAJOR, DEMONSTRATED (measured wrong value: `Leg::place` returns `Ok(None)` where the model's crossing gives `Ok(Some(0.5))`, at three sines). A also marks claims 2 and 15 falsified on it.
   - B F6: NOTE, by inspection. B calls claim 2 "held, with F6".
   - Class: code. Same arm (source above). Both say the base behaves the same.
   - **Divergence: MAJOR vs NOTE.**
2. **`Places::spread`'s `unreachable!` can be reached** (`region.rs:1393-1396`): when radius and reach both fall in the band's zero, the door answers `Ok(Zero)`.
   - A F6: MINOR, DEMONSTRATED (a unit probe panics).
   - B F2: MINOR, DEMONSTRATED (panics at the reader), plus style Q7 ("wrong shape").
   - Class: code. Neither report built the case end to end. No divergence.
3. **The window's reach is the chord made at `window_middle`, on a premise nothing enforces and that is misworded** (`region.rs:551-559`).
   - A F2: MINOR, DEMONSTRATED (unit probe on a 5°..355° window; no built reading produces such a window), plus style `:552-554`, a claim 7 note (a second reach site), and claim 13 falsified.
   - B F8 (second point): NOTE, by inspection (the window is a band wide across the plane, `2Kε ÷ sine` along it), plus style Q2 and Q6 and a claim 7 note. B marks claim 13 "not falsified: a chord understates only past two thirds of a turn".
   - Class: code (A) / doc (B). Counted once: one site and one premise. The claim 7 "second reach site" notes in both reports name this same chord.
   - **Divergence: MINOR vs NOTE.**
4. **`CrossingUnread`'s narrowed text is false for producers whose reach is bounded and straddles.** The text says "no reach … no tolerance moves it" and files it as `Refusal::Limit`.
   - A F5: MINOR, DEMONSTRATED (probe at three bands; producer `Reads::Neither`).
   - B F4: MINOR, DEMONSTRATED (10 000 of 40 000 span ends), plus style Q4. B names two more producers (`cross.rs:1800`, `walk.rs:1368`).
   - Class: doc / contract-API (A adds the `Limit` vs `Unsettled` split).
   - Counted once: one text and one classification. A's claim 7 "second straddle spelling" is this item. No divergence.
5. **Three readers are pinned at their helpers, not where `landings` and `offer` read.**
   - A F4 m1/m2/m8, plus style `region.rs:1867-1895`.
   - B F3 M9/M8/M7.
   - Both MINOR, DEMONSTRATED (surviving mutants on the same lines, `:464`, `:523`, `:1275`). Class: test-gap. No divergence.
6. **The circle image factor `R·a/(R − a)` is unpinned.**
   - A F4 m11 ("also green").
   - B F3 M4, plus style Q3.
   - Both MINOR, DEMONSTRATED (the mutant stays green). Class: test-gap. No divergence.
7. **Hosted fmt, clippy and rustdoc were skipped on the head behind the red gates step.**
   - A F8 NOTE; B F9 NOTE. Both read the hosted step conclusions and ran fmt and clippy locally (clean); neither ran rustdoc.
   - Class: claim-only. No divergence.
8. **`Crossings` keeps spans and reaches as two stores**, so a `push_span` crossing read by `closest` is ordered at `at` alone (`ray_walk.rs:286-293`).
   - A style (likely); B style Q1/Q7 (sure). Both by inspection. Class: code.
9. **`straddle` and `in_band` have one body** (`region.rs:217-236`).
   - A style (sure); B style Q1 (sure) plus a claim 7 note. Class: code.
10. **`Places::spread` re-spells `Placing::place`'s start rule through another door** (`region.rs:1360-1448`).
    - A style (likely); B style Q1 (likely). Class: code.
11. **`.into_parts().0` in rows gives a point-alone accessor by convention.**
    - A style (likely, about 20 uses); B style Q7 (unsure, 14 uses). Class: contract-API.

## UNILATERAL A
1. **The circle spread is understated across the start's antipode** (`arc`, `region.rs:1331`). F3, MINOR, DEMONSTRATED by unit probe: image `1.414e-6`; a leg ending `2e-8` short answers `Ok(Some)` where the true point answers `Ok(None)`. Class: code. B holds claim 5 "by derivation" and never mentions the antipode.
2. **`closest`'s allowance taking one reach instead of both is unpinned.** F4 m4, MINOR, DEMONSTRATED (mutant green). Class: test-gap. B has no such mutant (its order coverage is M7, Bilateral 5).
3. **No row holds a reach not short of the radius, or an image that wraps the start.** F4 and claim 5, MINOR, by inspection. Class: test-gap.
4. **`Bracket::End` gives `Some(0.0)` rather than `None`, so it is read twice.** The body's "`None` for zero … no doubled K samples" holds only for solved roots and joined ends. F7, NOTE, by inspection. Class: claim-only. Kept apart from Bilateral 1: this item is about how genuine ends are represented (`None` vs `Some(0)`), not about a nonzero arc read as zero. B F6 cites `Some(0)` only as the mechanism behind its own item, and B's deviations call "`None` for zero" "better, nothing owed".
5. **Two local reds outside the diff** (`every_door_name_carries_a_listed_prefix`, `bounds_census::every_sole_bracket_bound_door_is_in_the_roster`). F9, NOTE, DEMONSTRATED (local run). Class: claim-only (A says they are not this PR's).
6. **geom-core's `solved/rows.rs` "zero against a sign" row reads `Negative` against `Positive`**, and `m12` leaves it green. Style (sure). Class: test-gap.
7. **The reason `offer` may read `y` and `t` alone sits at `side_at_closest_as`, not at `offer`** (`region.rs:272-276`). Style (likely). Class: doc.
8. **The third in-band kind is written out three times** (`ladder.rs:77, :97`, `ray_walk.rs:109`). Style (likely). Class: code.
9. **The signed door is used to compare a radius with a reach, which is none of the margins its doc names** (`region.rs:1393`). Style (unsure). Class: contract-API. Same line as Bilateral 2 but a different defect: the door's documented scope, not the missing refusal arm.
10. **`Sign::Negative` cannot arise at `region.rs:1405`** (`shorter ≥ 0` and the image is positive). Style (unsure). Class: code.
11. **A work row says "Not measured on a fixture"**: style (sure), class doc. Cited from A's text only; the file was not read.
12. **`closest`'s summed allowance is a second reach site** (claim 7, unlabelled). Class: claim-only.

## UNILATERAL B
1. **The in-band window's section side is read at its middle alone.** At `region.rs:464`, `!on_leg(y)?` reads `section_of` without the reach (`:423-425`). F1, MAJOR, DEMONSTRATED: a kept row is red at the head (`ruled_region_rows::a_windows_section_side_is_read_with_its_reach`); `landings` returns `Ok([])` at 9 span ends, while other span ends and the mirror offset read `InBand`. Class: code. B says this falsifies claim 1 (A: held) and is base behaviour.
2. **`Unreached::InBand` is returned where only a straddle is possible** (`solved.rs:221-227`). F5, MINOR, DEMONSTRATED by a door probe at two bands: `InBand(−5e-9)` vs `Straddle`. Class: contract-API. A's claim 3 says "classes as stated".
3. **`push_reaching`'s span for `first_count_as` is unpinned, and its doc untested** (`ray_walk.rs:318-325`). F3 M5, MINOR, DEMONSTRATED (mutant green), plus style Q5. Class: test-gap. Kept apart from Bilateral 8 (source above).
4. **No row produces `CrossingUnread` or `SplineCrossingUnread` from a reading any more.** F3 M10, MINOR, DEMONSTRATED (removing the arm stays green on the full fast set). Class: test-gap. Kept apart from Bilateral 4: a missing pin, not false text.
5. **The whole-turn read sets paths aside on what lies past the leg's end** (`region.rs:440`, `Course::span()`). F7, NOTE, by inspection. Class: code (conservative; cost unmeasured). A's claim 9 cites `Course::span()` only as support.
6. **An open end that reads `Negative` at one bound and `Zero` at the other is treated as a straddle**, though both readings say "off the leg" (`region.rs:985-989`). F8 first point, NOTE, by inspection. Class: code (conservative).
7. **`cross.rs:941-944` spells `reach_of`'s `Solved → None, Proposed → Some` match a second time.** Style Q1 (sure). Class: code.

## Tally candidates
**Unilateral B 1** (the window's section side read at its middle alone) meets all five criteria:
- (a) Unilateral and MAJOR: holds. A holds claim 1. A touches line 464 only through m1 (the `off_leg` reach) and F2 (the chord's size), and its claim 8 covers tangency windows; none of these is the `on_leg` read.
- (b) Class code: holds.
- (c) Deduped: holds. In the source, `on_leg` and `off_leg` are distinct readers on one line (`region.rs:423-425, 464`). Bilateral 5's mutant drops only `off_leg`'s reach, and B says the body's window mutant does the same.
- (d) Demonstrated by execution: holds (a red row at the head). **Caveat:** the row is red against the unit's contract (decide with the reach), not against a wrong answer. B concedes that `Ok([])` is the model's answer on its fixture; what execution shows is the skip/`InBand` flip across span ends.
- (e) Pair fair: holds.

**Not candidates:**
- A F1 fails (a): it is Bilateral 1, which B raised as NOTE F6.
- Neither report has any other MAJOR.

## Severity divergences
- Bilateral 1: A MAJOR (demonstrated) vs B NOTE (inspection). This is the case to watch: one report's MAJOR is the other's NOTE on the same arm, so it is not a tally candidate.
- Bilateral 3: A MINOR (demonstrated on an unbuilt window; claim 13 falsified) vs B NOTE plus style (claim 13 not falsified).
- Bilateral 11: confidence only (A likely, B unsure).
- Claim verdicts that diverge with no shared finding:
  - claim 1: B falsified, A held (Unilateral B 1);
  - claim 3: B falsified the class, A held (Unilateral B 2);
  - claim 5: A falsified the circle bound, B held (Unilateral A 1).
