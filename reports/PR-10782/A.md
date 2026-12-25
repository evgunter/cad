  
  **Verdict: APPROVE-WITH-FIXES.** I found no MAJOR. In the ordinary spellings, every placement I tried stands where independent hand arithmetic puts it. Finding 1 is the one behavioural gap: one pose has two spellings that place the copy differently, and nothing refuses. Findings 2–4 are text.
  
  - Probes are on `review/10782-X` (commit 0d92b8965e9): `crates/editor-core/tests/rv_10782_x.rs`, pulled in by one `mod` at the end of `flag_and_pivot_mates.rs`. They are not meant for main, because one row takes seconds.
  - I saw nothing of the other reviewer's work and read no `analysis/` branch.
  
  ## Findings
  
  **1. MINOR. A flip inside a cut's first plane is not walked, so one pose slides two ways.** `crates/editor-core/src/pose.rs:1228` (`kept`), read by `odd_flips` at `crates/editor-core/src/mate/value.rs:161`. DEMONSTRATED. Sure of the behaviour; likely that it counts as a defect.
  - `Flip(Cut(a, b))` and `Cut(Flip(a), b)` are the same flag. My probe `rv_a_flip_inside_a_cut_reads_as_a_flip_of_it` gets the same frame for both.
  - `kept()` is `None` for a `Cut`, so the walk stops there and only the first spelling counts as flipped.
  - **The slide reverses.** With `Coord.slide()` = 0.8, the two targets place the copy 1.6 apart, at +0.8 and −0.8 along the line. Neither refuses. The body says "A flip on the target does not reverse it", and the spec's rule has every flip on the target's side undone.
  - **The odd-flip refusal is passed by.** A plane mate reading `RoleRead(Flip(Cut(top, front)), "plane")` refuses as reversed. The same mate reading `RoleRead(Cut(Flip(top), front), "plane")` is accepted, and its spin runs the other way from the same contact written unflipped with the sense opposed. `[placement.mates]` refuses "a side flipped an odd number of times in this document".
  - The body discusses a flip only on the cutting plane, where not walking it is right.
  - `Meet` with a flipped operand already has the same property on main, for its axis. The flag's slide is what is new.
  
  **2. MINOR. The spec's paragraph on values is wrong about a flag, and the PR leaves it.** `docs/INTENT-STAGE3-SPEC.md:187`. BY-INSPECTION, sure.
  - It lists "a flag's plane" among the directions whose mate carries an `Orientation`. It also says "A point or a frame mate carries the identity (`MateFault::Unoriented`)", which omits the flag.
  - The author's code is right. A flag mate fixes every turn, so an orientation has nothing to choose.
  - The sentence also conflicts with PR 8497's last comment and with this PR's `[placement.mates]`.
  - I found no code or tracker row that relies on it. What must change is that list and the "point or a frame" sentence.
  - The PR body does not mention the discrepancy.
  
  **3. MINOR. The guide never says how a flag's slide is written or which way it runs.** `docs/guide/assembly.md:150-185` and `:379`. BY-INSPECTION, sure.
  - Only the kinds table and the `mate_unoriented` row changed. The values section shows `Coord.slide("x")`.
  - What a guide reader tries first is `Coord.slide("x")` beside a flag mate. It refuses as "constraints 1, 2 fixes an equation the rest already fixes … delete one", and does not name `Coord.slide()` (run in Python).
  - `Coord`'s stub (`crates/pncad-py/pncad.pyi:7383-7405`) goes through plane, axis, direction, point and frame mates, and leaves out the flag.
  - The direction rule ("with the face on its left") is in Rust doc comments and the PR body only. I found it nowhere a Python user reads.
  
  **4. NOTE. The body's list of moved ratified text is incomplete.** BY-INSPECTION, sure that the page moved.
  - `crates/editor-core/ASSEMBLY.md` is in DESIGN's companion table (`docs/DESIGN.md:2603`), and its mates text moved. "Changes to ratified text" names DESIGN.md alone.
  - The wording follows the settled decision, so nothing here needs a new ruling.
  
  **5. NOTE. Whether the bolt example works as written depends on which rim edge is picked.** DEMONSTRATED in Python, sure. It is an axis mate's behaviour too, so not new here.
  - A unioned bolt gives four circular edges at the under-head height. Two have axis +z and two have −z.
  - Against the hole's mouth rim, `sense=Opposed` seats the bolt for the first two. It refuses `mate_backwards` for the others.
  - The offered recourse is an orientation. Following it stands the bolt upside down above the plate (rings at 0.6, 1.0 and 3.0, on a plate at 0..1). `sense=Same` is what seats it. The refusal does not mention the sense.
  
  **6. NOTE. Two lines do work that no reachable case shows.** DEMONSTRATED by mutants, sure.
  - `mate/value.rs:1770-1779` says that off an axis "the copy's own part there is taken off first". A lone flag mate's fold already leaves the copy's origin with no part along the line, because both feet are the nearest points to their origins. The part measured at most about 7e-16 in the values I read. Dropping the term turns no row red, the PR's or mine. The comment claims a need that is not there.
  - `eval/wire/pose.rs:874-880` brings the edge's line onto the face's plane. It is 0 to rounding in every document tried, and dropping it turns nothing red.
  
  **7. NOTE. The tangent-and-enclosure row holds less than its name.** `tests/flag_and_pivot_mates.rs:1053`. BY-INSPECTION, sure.
  - `a_flags_slide_keeps_its_tangent_and_its_enclosure` evaluates `Interval` with no box, so the enclosure is of rounding alone and never of members.
  - It varies only the slide, never the target.
  - The behaviour is right: my rows cover both, see claim 11.
  
  ## Claims
  
  1. **Held.** I took every flag of four bodies (318 flags) against a membership predicate written by hand: an L plate with a triangular hole and a hole drawn clockwise, a downward extrude, a pocket splitting a front edge, and a mirror. None was wrong. A cut is behind the second plane, per the random placements and a mutant. Split bodies were not reached.
  2. **Held in the ordinary spellings, fell for finding 1.** Random flag mates on tilted targets match the hand map, including flips on the target.
  3. **Held for the code.** The spec text is finding 2.
  4. **Held.** 60 random pivot mates turned as their axis mates do, and refused none. The backwards refusals read alike. A plain flip on a sensed side is refused, by the shared walk (by inspection).
  5. **Held**, except where the flip sits inside a cut (finding 1). Copies: by inspection, plus the PR's rows.
  6. **Held.** Over 28 angles from 0.3 rad down to 1e-14, `Cut` and `Meet` answered alike every time. The code is shared. Planes that share no edge work.
  7. **Held.** A second plane mate, an added spin, an added slide on a pivot, and a missing value all refuse with the right rule. `slide("x")` is finding 3.
  8. **Held.** The 49-pair table is green, and dropping the flag's normal turns two rows red. The two hand lists still in place are in Style; both leave the new kinds out correctly.
  9. **Held as far as run.** 657 of 659 existing and new rows matching mate, pose, place, msolve, seat, bundle, persist or digest pass, the f64 mate-corpus solve digest among them. The other two, both named `die_composed_tour`, hit my 60 s limit and are not settled. By inspection, the changed `reads` band is used only by an unmated bundle and a flag bundle.
  10. **Held.** Round-trip rows are green and a prior run served no other definition. By inspection the tags are distinct. An older build refuses the unknown vocabulary with a typed error, which is the documented policy.
  11. **Held.** With the target turning, the dual derivative matches central differences to 1e-6 for four mates at two nominals. With the target moving over a length box, `Sym<Interval>` encloses every member sampled. An angle box was not reached: plain `Interval` takes no box of width, and I did not retry angles at `Sym<Interval>`.
  12. **Held.** The body's flag, cut and pivot examples run, and so do flags on part instances. The refusals tried are helpful apart from findings 3 and 5. The Python suite gives 1141 tests OK, 2 skipped.
  13. **The DESIGN edits held**, against the last comments on PR 8497. **"The body names every clause moved" fell:** finding 4.
  14. **Held for the most part.** Four of the five live mutants go red in the author's own rows: edge side, the slide ignoring flips, the cut's side, and the read slide's margin. The fifth is the implied normal, red in `one_mate_implies_another`. Two further mutants change nothing (finding 6). The enclosure row's name overstates (finding 7). The limits and filed rows I checked are true. The first-rung row is P1 and is worth doing soon, since a flush seat still carries findings.
  
  ## Style
  
  Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8: I have the context.
  
  **S1 (Q1, Q4), matters most.** `crates/editor-core/src/pose.rs:1228-1244`. "What a definition keeps" drives the kind and the flip walk both. `Cut` keeps its first plane whole by its own documentation, yet sits with the arms that keep nothing, because its kind is not its first read's. One function answers two questions that `Cut` is the first to separate. Class: a premise that a new variant invalidates. Confidence: likely.
  
  **S2 (Q2), matters most.** The prose list "plane, axis, pivot or direction" is written out about 25 times: `mate.rs:12, 100, 145, 166, 194, 204, 216, 263, 409, 1339, 1348`, `solve.rs:1493, 1515`, `seat.rs:10`, `pin.rs:413`, `ASSEMBLY.md:104`, and the Python stubs and bindings. The code now reads the family and the text does not. This PR had to edit each one, and the spec line it missed is finding 2. Class: a rule restated as a list. Confidence: sure.
  
  **S3 (Q1).** `mate/value.rs:1743` (`slid_along_a_flag`) stands beside `settle`, and `seat.rs` and `solve.rs:1288` each branch early for a lone flag. It is almost the axis arm of the chart: one slide, a read direction decided with the same margin, its own copy of the on-axis care. The stated reason, that every turn is fixed, explains the missing chart but not the second slide rule. Class: near-parallel code. Confidence: likely.
  
  **S4 (Q2, Q5).** `mate/value.rs:1769-1770`: the comment describes a correction that a flag's fold never needs (finding 6). A reader would conclude that the representative can stand off along the line. Class: a comment that is not true. Confidence: sure.
  
  **S5 (Q1).** Hand lists over kinds remain at `measure.rs:383-404` and `eval/wire.rs:3666`. Both omit the new kinds, which is what is wanted today, but by silence, so the compiler will not ask at the next kind. The body's "Swept" states the measure exclusion. Class: wildcard by omission. Confidence: likely.
  
  **S6 (Q3).** `flag_and_pivot_mates.rs:177-218`: the helper `values` reads a pose by inserting a split of the body per definition. A reader has to work out that the split is only a carrier. It also makes reading many poses costly: my every-flag probe took minutes until it asked fewer. Class: a test that goes through an unrelated feature. Confidence: likely.
  
  **S7 (Q7).** Comment lines run past the wrap in edited prose: `pose.rs:501` (106 columns), `mate.rs:1494-1510` (up to 123), `verbs/split.rs:51`, `pncad-py/src/py/pose.rs:61`. I did not check which of them the PR wrote and which were already there. Class: formatting. Confidence: unsure.
  
  **Q6.** The disclosed deviations (rung-1 and the viewer split into rows, no pivot or frame by a cut) read as reasonable scoping and are filed.
  
  ## Ratings
  
  - **Idiom and structure: 4.** The family drives admission, and `Meet` and `Cut` share one closure; the flag's separate slide path is the exception.
  - **Test quality: 4.** Rows go through the document's doors and my mutants went red; the enclosure row claims more than it holds.
  - **Honesty of docs and comments: 4.** Limits are stated plainly; one comment is untrue and the spec's contradiction is not mentioned.
  - **Deviations from the row: 4.** All reported and filed; the unlisted ASSEMBLY.md move is the one silent item.
  
  ## What I ran
  
  - **The PR's 20 rows**, green at 1e-9, 1e-6 and 1.37e-12 (`.config/least-eps`). My probes are green at all three too, in their final form.
  - **Timing** on an opt-level 1 build, each row alone, fastest of three. The slowest is 138 ms (`a_gesture_keeps_the_freedom_a_flag_or_a_pivot_leaves`), then 133 ms and 132 ms. All are under 0.25 s and none is on the slow list. The times are not scaled to the hosted runner, and another lane may have been building.
  - **Seven mutants**, the Python suite and the PR body's examples.
  - **wasm:** `cargo check -p viewer --features app --target wasm32-unknown-unknown` passes. That is a check, not CI's clippy.
  - `scripts/work.py lint` is clean.
  
  ## Not checked
  
  - **Hosted CI.** The PR is a draft. At this head and at ede5566e, "gate ok" is green with every test, lint and suite job skipped, so no gate has run on this code.
  - The full editor-core suite, the viewer's suite, clippy, the demos, and `pncad-py`'s Rust rows.
  - - The merge with PR 10857.
