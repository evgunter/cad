VERDICT: fix two things, then merge. (1) The hover states the wrong turn. (2) Beside the die, the offer holds one frame for about 0.9 s in release, against the 50 ms bar in your claim 6. The fix for 1 is small. For 2 it is your call whether to fix it or accept it. I need no third read for 1 if my row goes green. All eight earlier findings are met, and every row from my first review passes at this head.

FINDINGS

1. should-fix, sure: the hover says a turn the copy does not have. `crates/viewer/src/one_mate.rs:203` (`turned`) prints `by`, passed out at `:390`. `by` is the least angle between a corner of the copy and one of the target, with its sign dropped. It is not the copy's turn. Measured on two square blocks, spin set and then the pair refused:
   - spin 70°: "keeps the turn it has now, 20°, as a number"
   - spin 120°: "30°"; spin 180°: "90°"; spin -30°: "30°"; spin -120°: "30°"
   The panel's own spin row shows 70° just above it. 30° and 45° happen to agree, and the lane's tie row checks only 45°. The frame itself is right and the copy does not turn; only the words are wrong. `crates/viewer/README.md:3154` promises this number too. Fix: say the copy's spin as the spin row reads it, signed, or drop the number. Red row: `rv2_the_hover_says_the_turn_the_copy_has`.

2. should-fix by your bar, sure of the numbers: cost beside the die. Release build, the tour's composed die plus two tubes, two runs, inline session, panel calls timed on this box (4 cores):
   - door, refused pair (what main draws): 3.0 / 3.6 ms
   - the offer, once per refused draft and landed document: 1082 / 889 ms
   - asked again: 0.02 ms (one run); pressing it: door 9 ms, perform 32 to 41 ms
   The cost is `evaluate` at `crates/viewer/src/session.rs:6284`: 0.88 s even with every node reused from the landed run. `Version::of` adds about 30 ms.
   In the lane's favour: a draft that lands uses the same door, and priming it from the landed run took that evaluate from 1.98 s (no prior, as main calls it) to 0.88 s. So the good-draft frame gets faster than main's and only the refused pair gets slower. The lane's 53 ms was on a small document.
   Ways out: judge the offer off the UI thread and draw the button when it answers, or find the pose without evaluating the whole document. Or accept one 0.9 s wait per refused pair on a die-sized document and say so in the PR.

3. nit, sure: a tube or pin with a chamfered end gets no offer from its most natural pick. `corners` (`one_mate.rs:441`) wants a face corner at the same offset from the axis as a corner of the picked entity, radius included. On a tube with its outer rims chamfered, the outer wall and both larger chamfer rims never give an offer: 21 of 75 pick combinations have none. Picking the end's own rim or the bore works. The doc comment asks only that a size not move the corner's DIRECTION, and a chamfer rim's corner keeps its direction, so accepting the same direction on a circle about the axis looks safe. File it if not done here. Row (ignored, red): `rv2_a_chamfered_tube_...`.

4. nit, unsure: nothing re-checks the kept answer at the press. During a gesture `one_mate` returns `last(&key)` (`session.rs:6226`), and the draft it leaves is then judged by the door only, not by `mate_holds`. A drag that changes an ANGLE between a side's axis and its face could make a kept "yes" untrue. I did not build that case. Reaching it needs a press while the mouse holds the drag.

YOUR CLAIMS

1. HELD. 6000 random pairs, every pair of kinds. Directions shared, reversed, square and free; points on and off the line; up to 50 m out; the second mate exact or off by 0.1, 5 or 100 tolerances or 1 mm. Each was compared with 12 poses sampled as products of three motions. No wrong "implies", no wrong "holds". "Cannot tell" never appeared on an exact pair. I compared with sampled poses, not with the solver's own verdicts, and did not vary the run's tolerance.
2. HELD, by reading plus runs. The new line acts only when `along` is given and no slide is left.
   - `Se3` callers always leave three slides.
   - `Placed::freedoms`' caller in `seat.rs` passes `None`.
   - `Seat::along` already answers the empty set when no slide is left.
   - `rebundled` gets `along` only from `SlidesDoNotSpan`, which I read as needing slides left.
   - That leaves the viewer's loaded slides (`placement.rs`, `loaded_slides`), the case meant.
   No refusal changes that I can find. A plane mated twice still lists its two slides (green row).
3. HELD for tubes, including Ev's case. Every rim, wall and end picked: tube on tube 69 of 69 (92 of 92 in a fuller run), hollow elbow on tube 30 of 30, tube bored by a subtract 69 of 69, rod in a plate's hole 33 of 33. The exception is finding 3.
4. HELD where I drove it. Pressed mid-drag, before and after the preview settles: one frame mate lands, and the copy stands on the dragged end. Pressed after the drag's commit and before its landing (`busy`, no offer asked then): the press lands the frame mate, one history step, and the editor stays open. Nothing under the resting pointer moved. Finding 4 is the remaining gap.
5. Right. The button staying is what ruling 6 asks, and the reversed row still checks that Cancel does not move.
6. BROKEN on the die, see finding 2. Held for drags: the kept answer costs nothing, but it is judged again when the drag ends, so that 0.9 s comes once more there.

STYLE
Exercised: one account of a fact (good: the viewer's copies are gone, one door judges and lands); names and words match behaviour (finding 1; also the doc of `turned`, which says "the number the frame writes" while the hover calls it the copy's turn); each new test can go red (the tie row cannot catch finding 1). Not exercised: the rest of Q1 to Q8. No separate style findings.

RUNS
- viewer `one_mate`: 26 of 26 green at head. Viewer `placement` filter: 87 green.
- App: the two-tubes row, my three pointer and press rows, and two new ones, all green. I took no new pictures this time.
- editor-core: 215 rows of the mate/placement filters green before my 15-minute limit, then 170 more green. Two reds: `intent_s2_c_world::the_migrated_world_is_the_pre_c_product` and `edit_placement_corpus_bits::every_corpus_placement_places_its_body_by_the_pinned_bits`. Both also fail here at 788a06f28e, so they are not this delta's. I did not look for their cause; they may be this box.
- Not run: the full gate, clippy, `every_creation_labelled…`.

TESTS
Branch `ux/overconstrained-reviewer-tests-2`, one commit on the head: c5ea27118ade2634a07c28de51d30372bf771cc9.
- Red at head: `rv2_the_hover_says_the_turn_the_copy_has`; and, both `#[ignore]`d, `rv2_a_chamfered_tube_is_offered_the_frame_however_picked` and `rv2_what_the_offer_costs_beside_the_die`.
- Green: the random-pairs row (editor-core), the slides row, two app rows, and four ignored sweeps.
- The sweeps take minutes unoptimized. For the lane I would take the hover row, the random-pairs row and the two app rows, and leave the rest.
