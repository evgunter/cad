# Fix brief: PR 10159, a claim on a volume states its tolerance

The review of `2bc0b9ed40f` is in: **approve with fixes**. No body was found on which δ is short, and holds and fails are read as the clause says. Its rows are on `scalar/review-volume-tolerance` @ `b851518496d`, on top of your head: `crates/sweep/tests/review_volume_tolerance.rs` (red) and `crates/geom-brep/tests/review_boundary_move.rs` (green). Take both.

The hold on your branch is lifted. Push your two local fixes first.

## 1. The tolerance told is the least, or close to it (MINOR, demonstrated)

`claim_walk` gives a claim up at the first round where no narrower enclosure could decide it, and `holds_at` reads the tolerance off that round. There the bracket can be nearly 2δ wide. On a lofted rod (r 0.4 m, h 0.6 m) the walk tells 3.705e-9 m³, and the claim restated holds with 0.75 of it. The clause says "with the least tolerance that the claim would hold at", so the code owes that, and the clause does not change.

**Do this.** Giving the claim up settles the verdict and not yet what the author is told. So the walk goes on refining, for the number alone, until the bracket is narrow beside δ: `hi − lo ≤ δ/16`, one named constant, whose doc says that it is a means. It then tells what it reads there.

- Where the budget ends first, or nothing is left to refine, the claim is still `Undetermined`, told off the narrowest bracket reached. It is never `Undecided`, since that verdict was already settled.
- Should a later round decide the claim after all, by rounding, that is a proof, and it stands.
- The ε offered comes off the same bracket, so it gains too: `clearance` offers none where the bracket still reaches the bound, and a narrower one often does not.
- Doc of `HoldsAt`, GUIDE and `pncad.pyi`: the least that the claim would hold with, to within a sixteenth of δ, or to within the bracket's width where the budget ended first. "No larger budget helps there" becomes true of the verdict, so say it of the verdict.
- **Rows.** The reviewer's, restated for that share: told `t`, the claim holds at `t` and does not at `t − δ/8`. One more where the budget ends the sharpening: still `Undetermined`, with a tolerance that holds.
- **Cost.** Time the rod, in a release build, before and after. If telling the number costs more than reaching the verdict did, tell me the two times before you go on.

## 2. Two parts of δ are pinned by no row (MINOR, demonstrated)

`1/cos θ` as 1, and the `leaning` charge on the face's own trims dropped: every row stays green. You report the first yourself. The argument needs both terms, so each gets a row where it is read, not where the other covers it: the volume that one part of a known θ is charged, against the closed form, with its borders taken off; and `face_excess` of a face against its parts' sum, which differ by the trims' charge and by nothing else.

## 3. The ε offered is checked, not argued (NOTE, taken)

`undetermined` says that every term of the change is at least linear in ε. A part held in a ball is not: its threshold moves with ε, and where `MOST_PARTS` runs out it does not shrink at all. The 31/32 covers what was measured, up to 1.0005 of linear, and nothing covers the rest. Read δ at the ε that you are about to offer, off the same body. Offer it where that δ clears the bound. Where it does not, scale once more by what it is short and read again, and then offer none. Then 31/32 can go, and the sentence with it. If this is more than some thirty lines, keep the factor, make the sentence true, and tell me.

## 4. What the module's argument assumes (NOTES, taken as sentences)

- **A move yields a body.** Where two sides stand under 2ε apart, a move may pass them through each other, and what is left bounds no solid and has no volume. The clause speaks of moves that leave one. Say so.
- **A face ends on its edges' curves**, as they are stored. The trims' charge reads the carrier's length, and the border on the surface is within ε of that curve and not the same one. "The boundary is read as it is stored, closed" means this: say what it means for a trim.
- `edge_change` and `face_excess` are public, and their argument asks for a body at rest (no crease, no vertex without an edge). Say it on each.

## 5. The log (style Q7, taken in part)

`relation_step` puts up to four decisions a round on the log under the claim's name, and two of them ("could a narrower one hold it", "could it fail it") only steer the walk. ERROR-DESIGN E6 says that a search's probes are no question of the body: take those two, and the `room` probe of a containment, off the record. See the common brief for which door does that, and for the slow rows that it owes. The tolerance's sign in `checked` stays under the claim's name.

## 6. Small

- **Python's refusal carries δ** as Rust's does (`change`), in the class, the stub and the docs, and a row there for a tolerance that is not a number.
- `Interval::from_bounds(x, x)` as a local `at` is written five times: use what `geom_core` has for a point.
- **The body**: the cone's δ is 15 071 at the head; four of the new rows are in the slow set (name them, and where they run); `base_claim` walks under the kernel's budget and not the question's, with its reason.
- **What it costs** (claim 11, not settled by the review). One release timing on a body with several pole rows: `boundary_change` beside the rest of a claim's walk. If it is more than a quarter of it, say so and leave it.

## Not taken

- A door row for each kind's own term: the edges cover them at any size a door row can afford, and the unit rows hold them.
- Registers for `STEEPEST`, `POLE_SHARE` and `MOST_PARTS`, beyond the reasons that their docs give.
- `2·ε·A` in the tests' `volume_holds` and `assert_sound`: a test's own room.
- `three_figures`: leave it.

## Then

- **Main moves under you tonight.** CIW lands three conversions (#9946, #10061, #10065): a decision's name becomes a variant of its door family's enum, and `Bounds::lo` and `hi` give way to `ends()`. Work on your branch as it is, and do not chase them. I tell you when to merge main; the four tilted cuts and the rest of the list run on that merge.
- Before it, on your own head: `boundary_move`'s, `settle`'s and the claim's rows at the three ε, the mutants of sections 1 and 2, the recourse roster, the Python suite, fmt, clippy on what you touched, and the gates.
- Report on the head, with the two times of section 1. The same reviewer may be asked to read section 1 again.
