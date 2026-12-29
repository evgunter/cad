

**Verdict: APPROVE-WITH-FIXES.** I found no false certificate. The main fix is that the change reaches further than the PR says: it also alters `strip`, which nothing in the PR mentions or tests.


## Findings

**1. MINOR (the one that matters). The widening also changes `strip`, before any split.** Sure, demonstrated.
- `present_chart` widens whenever `toward` is set and the cell holds the edge (`injective.rs:11380`). `strip` (2818) sets `toward` too. It runs first on every routed pair (`clearance.rs:4421`), and one of those two cells may hold the edge.
- So "asked by `departure_of` only where the pair would split" and "only a certificate is taken" do not describe the whole change.
- In 24,000 small pairs, `strip` gained 10,636 certificates and lost 8. In a second run of 12,000, all 5,293 `strip` gains vanished with the widening off and stayed with `parted_past_a_width` off.
- The lost ones were all recovered by the pair's own cells, so no routed pair lost its answer. The superset argument covers the gains.
- `strip`'s doc is now false: "a line the cell stops short of clips nothing" (2811-2812). No row covers this path.
- The body's before/after table rests on switching "the new question" off. If the switch did not cover `present_chart`, the table misses this. I could not tell.

**2. MINOR. The comment on `crossed` says something the code does not do** (11307-11310). Sure, by inspection.
- It says these sides are "kept apart from the lines that clip it". Line 11404 pushes them into `clips`, and from there they go through `merged`, `sides_are_the_faces`, the corners and `zero_of` like any clip.
- What is really kept apart is the joint case (`at_a_joint`) and the `way_is_clear` check.
- I found no unsound result: the side must still be covered by its edges, and an open side needs the line on the cell's own side.

**3. MINOR. Design text left behind.** Sure, by inspection.
- `departure`'s doc calls itself the one place the separators are listed and describes `parted_at_one_edge` (28771). It does not mention `parted_past_a_width`.
- `crates/topo/README.md:1094-1097` says a straight edge on a curved face is "*Not yet*" grown to. A held ruling past the cell's width now is.
- `beside_line`'s doc (12482) still says the rectangle widens by no more than the cell's width.

**4. NOTE. Two mutants survive all five rows**, at 1e-9, 1.37e-12 and 1e-6. Sure, demonstrated.
- *The refusal also taken*: nothing pins "only a certificate is taken".
- *`stands_past_its_width` always true*: this only chooses who is asked, so it costs work and not soundness.

**5. NOTE. One row's headline is not what it tests** (`past_its_width_rows.rs:202`). Sure, demonstrated. `a_ball_back_across_the_wall…` stays green with the whole question off, so its "told apart from cells past their widths" half shows nothing about this PR. Its other halves guard against a wrong or replacing reading.

**6. NOTE. `way_is_clear` is not needed for soundness**, as its doc says. Likely, by inspection. It only withholds certificates, at about 55 lines. Only the row that states the rule goes red without it.

## The claims

1. **Superset: holds.** Each sign I followed is taken over the whole presented rectangle. `Vacuous` is decided before widening. Curved walls grow by their own path. I did not trace the pencil, wedge and tie arms line by line.
2. **What the way takes in:** cannot forge a certificate, by claim 1. "Passes no pole" holds for a sphere and for a cone face on one nappe. A torus has none.
3. **The other face: holds.** The oracle had one cell at the edge and the other far off, and different stretches. Two shared edges I read only: the unread one can only withhold a sign.
4. **One ε: held in every case tried.**
   - No new certificate came through the curved-edge graph, which is known to concede ε per face (`a-shared-cells-error-with-no-value-read…`).
   - 297 small gains had the two images over 1 ε apart at the circle, 277 of them under a plane. None crossed in the cell by more than 1 ε.
   - Vertex and stored-end errors I did not plant.
5. **See finding 2.**
6. **Corner reached by widening:** a third of oracle cells sat at an end of the arc, with no bad certificate. A cell running past the end I read only: an edge that does not cover its side is refused.
7. **Oracle.**
   - *Pairs:* cylinder, sphere, cone and torus in all pairings, radius 2 to 20 Kε and 1; offsets up to 1 ε each; both orders; half turned off the axes; 1e-9 and 1.37e-12 small, 1e-9 and 1e-6 at unit size. No pair that main certified was lost.
   - *Crossings:* the deepest crossing in a newly certified cell that my listing showed was 0.06 ε, with 0.23 ε at the edge. That is within what is conceded, and main certifies the same faces at the edge.
   - *Bodies:* a small bar, plane top against a cone wall, 4 to 10⁴ Kε. On and off agreed in every case reached; the turned poses at 1e-9 were cut short after two cases. Slipped 0.95 ε each it reads Embedded at tapers 0.6 and 0.9, on main's reading too: the tracked gap, not this PR's.
8. **The two broken bodies: allowed.** The README says that an edge lying on both its surfaces is read from tier 3 and not decided again, and the test asserts that tier 3 refuses each body. I read this and did not rerun it.
9. **Rows:** `way_is_clear` always true, `crossed` as clips and one face only each go red. The `crossed` mutant goes red only through the way check, so nothing pins the corner reason in the comment.

## Ratings

- **Idiom and structure: 3.** A small, additive question, but `toward` now means two things and `strip` picked up the second unnoticed.
- **Test quality: 4.** Rows have controls and hold at three tolerances. `strip` and "certificate only" are unpinned.
- **Honesty of docs and comments: 3.** Limits are stated openly and the tracker row was corrected. Findings 1 to 3 are statements that are not true of the code.

## Style

- **Q1, likely (matters most):** this is a fourth way to grow a cell to what is shared, beside `strip`'s curved path, `strip_rect` and `to_vertex`. The README gives one rule for all of them.
- **Q1, sure:** `stands_past_its_width` (29066) restates `present_chart`'s `clips_it` test (11378) with a different choice of line copy. They can disagree on a periodic axis. That only costs an answer.
- **Q2, likely:** `parted_past_a_width` has about 28 lines of doc over a dozen of code, and its "Nothing is conceded for the gap" rests on `one_spread`, which has a stated *Not yet*.
- **Q4, sure:** finding 3.
- **Q6, unsure:** cost was compared in splits only. The second asking bypasses the kept presentations, so wall time may differ where splits do not.

Exercised: Q1 to Q8. Q3 is findings 4 and 5, Q5 is findings 1 and 2, Q7 is finding 6. Q8 gave nothing more.

## Not checked

- `sweep`: the corner-ball test, the 28-case table and `a_cap_off_its_edge…` were not run.
- Pairs with a plane, except in the bar bodies. Spline faces, seams, poles and apexes in reach, holes in the way and two shared edges in the oracle.
- Partners bent locally: mine cross back only by their own curvature or offset.
- About 3% of small oracle cases panicked and were skipped. I saw one cause, a torus too thin for its fixture.
- The interaction with #12086.


