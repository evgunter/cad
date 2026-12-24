# Review of PR 10389, "A document's extrude can lean"

Head `1db9e5efb5`, against its merge base `5fccf6b61b`. (The branch moved to `f6f36cf559`, a merge of main, during the review.) Verdict: **APPROVE-WITH-FIXES**. No MAJOR: every claim about behaviour held.

The two trees were built and run side by side on one box, at the dev profile. No hosted run answers for this head: its only check is a red `merge ref`, and the last hosted CI on the branch is at `0f94e4c64c`. `f6f36cf559` shows a green CI, but it is a draft and every test job was skipped. The body's suite counts are the lane's own and were not taken again.

## MINOR

1. **At the head reviewed, the branch conflicts with main and the merge would not compile. The lane has since dealt with it at `f6f36cf559`** (sure, by reading; not built). `.config/nextest.toml` conflicted, and eight `Node::Extrude { profile, distance }` that main gained had no `slide`. The new head merges main, resolves the conflict, and holds no such literal. Its merge resolutions, and any pin that both sides moved, are not reviewed here: the PR's own sources differ in `crates/verbs/src/run.rs` alone among the files that this review rests on. Main moves often, so look for new literals again at the merge.
2. **A dropped or swapped slide goes unseen in five readers** (sure): survivors 14, 16, 18, 23 and 28 below. The tests pushed here catch all but 16, the reach that a leaning pocket's tool is carried over (`ProfileValue::lifted`, `crates/editor-core/src/eval/anchor.rs`).
3. **`swept_along`'s formula for a lean has no row that reaches it** (sure of the gap, likely of the reason). In `crates/editor-core/src/coincide/replay.rs`, swapping the slides or negating them passes every row of `a_leaning_extrude` and `intent_s6_d_tangency` (11, 22). The one row with a nonzero form only has to stay unproven. No wall that leans along its traced face's axis is shown to prove, so the general form is untested.
4. **`sym_9_retry_interval::sym_9_the_drive_writes_the_ladders_receipt` moves with this PR** (sure). It pins 1638 theorems; the base reads 1598 and this head 1600, with 2637 numeric on both. It is red on both, so "red on the base too" hides the move, and a pin re-taken on the base would be wrong here. The lane's comment says counts rise by 2 or 3; the body names only `m10_bulge_interval`.

## NOTE

- **The read-loop golden is the one fixture where more than ids moved** (sure). `crates/editor-core/tests/golden/a_read_loop_through_a_pick_of_a_pick.cad` was edited by hand: all three extrudes read one unnamed zero, `45:8014da890bcb4519`, which a placement already reads. An unnamed variable has exactly one reader, and the load door refuses a file like that by itself ("has no name and more than one reader"; tried on a small document). So the golden now holds two faults, and its row passes because the loop is reported first. The test's doc says that it was edited; the PR body does not.
- **"A zero slide is `Extrusion::Distance`"** (`crates/sweep/src/extrude.rs`) is exact only on the xy plane (sure). On a tilted plane the `Interval` bodies differ in bits at every depth, since the direction is normalized again; against the normal, zeros change sign. Both build and refuse alike. No document reaches it, since a document's profile is always built on xy.
- **An arc's slide in the band is refused without naming the slide** (sure): "whether the extrusion leans off the sketch plane's normal ... is undecided ... Recourse: move the geometry". `ObliqueExtrusion` gained "with a slide of 0 along both axes"; this did not. A zero depth with a slide says "no definite length across the sketch plane ... move the geometry" and never says depth.
- **`runs_along_its_normal` says "whatever its variables hold" but evaluates the depth too** (sure of the code). A straight extrude whose depth reads an index has no value under `nominal_env`, so it answers `false`. Harmless today: such a wall is unproven on the base as well. (A depth cannot read a measured length: the edit door refuses it.)
- `declared(slots::translation(vals), SlotId::Distance)` (`eval/wire.rs`) names the depth if a slide is the slot that is missing (sure; unreachable).

## The claims

1. **Straight is unchanged: held.** 102 documents (an L, a disc, a bored plate; on the world and on a frame spun by two skew angles and slid; literal depths of both signs, through zero and beside the height gate; depths over a box) at `f64`, `Dual64` with the depth seeded, `Interval`, `Interval` over the box and `Sym<Interval>` over it, at ε 1e-9, 1e-6 and 1.37e-12. Every body, frame, name table and refusal is the base's to the bit at the first four. At `Sym` the symbolic and numeric counts are equal; the body's text holds symbol ids and was not compared. A profile with an arc logs exactly one more verdict, which the symbols answer (+1 symbolic, +0 numeric) every time. Fourteen corpus documents read the same way.
2. **A lean is the kernel's own: held.** `Slid` against `Vector` on three planes, both sides, nine slides (zero on one axis, 1e-13, 50 and 1000 times the profile), three depths, three ε: one body to rounding, the closed-form volume, and refusals in the same words.
3. **`Slid` earns its place: held, with a style point.** `Vector` flips a negative rise in silence where the wiring needs `NegativeDepth`. But `Slid` contains `Distance` (Style 1).
4. **The gradient: held.** Every corner's `Dual64` tangent through the document is its central difference, for a boss and a pocket's tool, at a slide of zero and off it, one variable on both axes. A drag starts on a straight extrude's constant zero, previews, and commits one undo step. An angle is refused by name in Rust, Python and the viewer.
5. **Save, load, names: held.** Names do not move from −0.75 through 0 to 30 and back. An older save refuses: "missing field `slide` ... regenerate the file from its source recipe".
6. **Only ids moved: held, but for the golden above.** My own reading drops the slides and the zeros that they read, numbers the ids by first use and compares line by line: the saved texts of 14 corpus documents, and `golden.cad`, `die_tool.pncad`, `die_composed_tour.pncad` and `plate_param.pncad`, are identical. The name tables of the 14, entries included, are identical. The eight ids in `the_tours_die_with_two_pips_run_together_builds` hold the values that the row pins.
   **The census row still does its work** (likely, by reading): keys are replaced by names after the numbers are masked, a cell with no name still reads by its key, and findings keep their multiplicity. It loses the order of findings, and which cell of a tied name one is about.
7. **As a user: held.** See below.

## Planted faults: 28, of which 8 survived the PR's own rows

Caught: swapped slides (1), a negated slide (2), lift by the depth alone (3), sweep back with the slides not reversed (4), a swap in the verb's payload (5), `slide.x` dropped (6), the vector without its slide (7), `Against` ignored (8, in `sweep`'s row alone), no arc check (9), heading always the frame's `z` (10), rows in the wrong order (15), Python's pair swapped (17), advice always "read the axis" (19), straight by today's value (20), a strut as long as the depth (21), a lifted reach from the wrong side (25), the line from the wrong foot (13, 26) and reversed (27), and `swept_along` taking every heading as straight (24).

Survived:

| | |
|---|---|
| 11, 22 | `swept_along`: slides swapped; negated |
| 12 | `reads_of` and `cells` leave out the extrude (redundant: it is always a cell's own node or upstream) |
| 14 | the viewer's line ignores the datum that its profile is drawn on |
| 16 | `lifted`'s reach from the depth alone |
| 18 | `remap_node` (split, inline) swaps the slides |
| 23 | the viewer's line is not turned with a placed copy |
| 28 | Python's `slide_x` word writes `slide_y` |

## What the documents showed

In Python, a 40 × 30 × 60 mm post leaning by `depth * tan(lean)`: cut by a straight square bore that leaves through its side (66689.110868 mm³, as worked by hand), by bores that lean alike, flush and through (66000), and by a round bore; every edge filleted; one edge chamfered; shelled; three in a row united; a fan whose members lean by an index; a lofted frustum beside it, united (110000, as due). All built. It saved to the same text after loading, and its STEP file was imported. The only refusals were the leaning disc, the zero depth and the badly typed slides. A leaning disc says what is wrong and both ways out.

Nothing that matters in practice was missing. Edits were as easy as the depth's.

## Style

Questions exercised: Q1 to Q5, Q7, Q8.

1. **Three doors where two would do** (Q1, likely). **This one matters most.** `Extrusion::Slid { depth, side, slide }` is `Distance` plus a field, its doc says that a zero slide *is* `Distance`, and a test exists to hold the two together. The document no longer calls `Distance`, so the form that every direct kernel caller and test uses is not the one that ships in documents.
2. **`straight()` at 979 sites in 447 files** (Q7, likely). A constructor for the straight extrude, or a depth-and-slant value with a default, would have left nearly all of them alone and would spare the next field. It is also a bare `straight` in `pncad::prelude`, a name that says nothing of extrudes. Every branch in flight meets this (finding 1).
3. **`side` is always `Along` from a document** (Q7, sure): a negative depth is swept back and lifted. `verbs::Extrude` carries a knob that never varies.
4. **The digest's doc is known to be false and stays so** (Q2, Q5, sure). `fixture/digest.rs` says "No mint id is fed", the PR found that ordinals are, re-cut 16 digests for it, and wrote the same paragraph into four suites. The row is filed; the sentence is still there.
5. **History in test comments** (Q2, likely): "re-cut when an extrude came to hold its far end's two slides" stands in twelve test files, and each is about the change and not the pin.
6. **`crates/sweep/README.md:20`** names `Extrusion::Vector` as the way to lean and not `Slid` (Q4, sure).
7. **Unwrapped doc lines** in `coincide/replay.rs` (`reads_of`, `swept_along`) and `coincide.rs` (`Recourse::ReadTheAxis`) (unsure that it matters). In `swept_along`, "each component is a sine, or for a leaning extrude at least one" is true of the two together and not of each.

## The slow rows with no answer

I judge a fault of this PR's among them unlikely. Of a slow row's pins, what this change can move is an id, a digest over ordinals, or a symbolic count over a profile with an arc. I searched for pinned counts and ran the slow rows found on both trees: `decide_3_no_predicate_loses_a_decision`, `m10_6_ci_rows`' accounting golden and certifying key, `sym11`'s ceilings and `m10_9_pins` pass on both. `sym_9` is finding 4. The search was for literals, so a count in a golden that is built elsewhere could be missed.

## Not checked

- Any hosted run of this head; `f6f36cf559`, beyond finding 1.
- The corpus documents after the first fourteen: `cut_cylinder` did not end in 300 s at `Sym` on either tree, and the rest were not reached.
- The symbols' enclosures at `Sym` beyond the lane's own row.
- The rendered picture by eye; k-lint; `demos/wild`; the 20 red rows other than `sym_9`.

## Tests pushed

`review_10389.rs` in `sweep`, `editor-core` and `viewer`, and `crates/pncad-py/tests/test_review_10389.py`.
