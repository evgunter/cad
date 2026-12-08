REVIEW of PR 8771 at 5abf6826, message 2 of 2 (the last).

CORRECTION OF THE DISPATCH. The framing held against the tree, with one addition: the planar lane has no ring-orientation check, so there the new check also refuses loops wound against each other (F2). The brief's guess was right.

CLAIMS

1. No right mesh refuses. HELD for valid bodies, NARROWED for others. Run: the fast `mesh` set has one red row, F1, an invalid crossed loop that refused before under another name. Hand-built charts that mesh on the head as on main: ring wound against the outer; a notch ring sharing the middle third of an outer side (counts 1, 2, 1 along one segment: 6 triangles, area 15); an island inside a hole; a ring touching the middle of an outer side at one point; a clockwise outer with a counter-clockwise ring. Refused on the head and right on main: only wrongly wound loops (F2). Chart lane, read not run: every polygon is one closed outer lift plus deck-placed rings (a seamless band with rings refuses at the door, `RingPlacementError::OuterOpen`), `trim_orientation` already refuses a ring wound with its outer loop before any attempt, seams lie on two separate columns so they are count-1 sides of one simple polygon, and apex copies and runs merge to one CDT vertex whose zero-length sides are skipped (trimmed.rs:1303). A ring touching the outer loop at a shared vertex already refused `PinchWedge`. Not tested by me: the 110 slow rows, `sweep`, sphere and torus faces by construction (only by the fast suite passing).
2. The wrong mesh refuses. HELD. Run: the five new rows pass; the cylinder witness (F3) refuses at δ 1e9 and 1 and meshes from 0.1. Not falsified for valid bodies; F5 and F6 are the two shapes that pass, both needing invalid or degenerate rings. "Which side elects the hand" does not matter: the check is symmetric, so an island electing the hand makes the outer loop's sides disagree instead.
3. Direction combinatorial and right. HELD, read not run. The realised edges are a straight chain from a to b, so each interior vertex has exactly two of them and `position` has one candidate at every step; a == b never reaches `traverse` (planar: empty `realised` refuses first; chart: skipped). Each walked step is one realised edge, so the old and new counts are equal whenever the walk returns Ok, and an erroring walk discards them. `Triangulation` is not a true name for those returns (F7).
4. `on_left == on_right`: unreachable for count 1 (F7). A guard, mislabelled.
5. Fold rounds. HELD, read not run. The verdict depends only on how the polygons nest, which added points cannot change (a grid point on a side already refuses, trimmed.rs:1332), so it fires in the first attempt or never. `mid_cure` renames only `UnresolvedWinding`. `classify_faces` was already the first statement of `emit`; the early return skips nothing a later round reads.
6. Tests can fail. Check removed: the three refusing rows go red, the two meshing rows stay green (run). `hand` inverted: nothing can go red, on any row that could be written, because the check has no absolute hand (F5). Count-1 filter dropped: no row of the new file goes red; three existing rows do (`planar::tests::slit_traversed_twice_does_not_toggle_the_region`, `iso_rectangle_door::a_zero_width_slit_passes_the_door_and_refuses_at_its_complement`, and F1's row). I found no fast row that guards the filter on the chart lane (unsure: the slow set may). The meshing side of every row goes through `check_mesh`.
7. Docs. Variant doc and Display: false for F2's inputs; Display also says only "lies outside another's", which is not the crescent row's case (a ring INSIDE another ring's polygon) (sure). `Triangulation` doc and the planar.rs comment: true as reworded; the row's own table has the hole at 0.924 refusing `Triangulation`, and trace 7a is at line 169 of the traces file (read). trimmed.rs ring-orientation paragraph: true of the chart lane, and the planar lane is the live instance of what it describes (F2). Python: tag, match arm, inventory and census all carry the variant, and the hosted python suite is green; every file naming `BoundaryBoundsNoRegion` in code names the new one, except `tessellate.rs:961`, a census doc that lists refusals by shape and has no entry for this one (unsure whether it should).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8: I read region.rs and the new test file end to end, not trimmed.rs (7450 lines; I read its dispatch, attempt, insert, constrain, orientation and walk gate only).

S1 (Q1, the fix minting the defect; likely). The closed defect is "a fill blind to direction with no orientation read beside it". The fix adds a third reading of "which hand is the face on" in a lane that already has one: planar `flip` plus `Pinches::id_in` read it absolutely (planar.rs:532, 752), `trim_orientation` reads it by shoelace on the chart lane, and `classify_faces` now reads it relatively. Three readings, two lanes, no single home, and the planar lane's validity check is now the one whose words say the body is valid.

S2 (Q1, emphasis b; sure). `Crossings` survives as a `pub(crate)` alias used only inside region.rs, and `Sides.crossings` is `pub(crate)` beside a private `traversed`, though both readers live in region.rs. `require_a_region`'s doc still says "every lane that classifies by [`Crossings`]" (region.rs:99). Two spellings of one thing, the older one no longer anyone's interface.

S3 (Q2; likely). The doc on `classify_faces` is about three times the length of the check it defends and argues a theorem ("a chart keeps or reverses that hand everywhere at once") that nothing enforces and that F2 shows is a premise about the input, not a fact about the fill.

S4 (Q3; sure). region.rs has no test module. `Sides::traverse`, its two error returns, the `on_left == on_right` arm and the `get_edge_from_neighbors` arm are reached by no row and cannot be by a body.

S5 (Q3, Q6; sure). Missing rows, each with a witness above: the oblique cylinder (F3); a ring wound with its outer loop on the planar lane (F2), whichever way the fix pass rules on its name; a side partly shared (the notch chart) as the row that keeps the count-1 filter honest on sub-edges.

S6 (Q6; likely). The PR body's "both designers held that it cannot refuse a mesh that is right" is a claim resting on reading; F2 is a mesh main gets right and the head refuses. The disclosed "cylinder has no lens" is a blind spot stated as a discharge (F3). Neither has a row or a filed issue.

S7 (Q4; unsure). `chain_crease_lines`' doc (trimmed.rs:1360) still says the links "stay out of `crossings`", now a field of `Sides`; true but pointing at the older name. I did not sweep `memo.rs` to confirm a memo hit cannot return a patch for a face that would now refuse; errors look recomputed, not read.

S8 (Q7; likely). Not how I would do it: I would pass each lane's orientation into the check and require the fill on that hand, which makes F5 unrepresentable and gives the planar lane a place to name a wrongly wound ring. The relative form's one advantage that I could see is that it does not depend on `polygons[0]` being the outer loop.

S9 (Q5; sure). The module doc of region.rs now promises "two refusals it implies"; `classify_faces` returns a third, `Triangulation`, from two sites.

This is the last message.
