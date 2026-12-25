Reviewer B, PR 10814 at the merge d5264d2f62 (parents 96e8b19c81 and main 02b9ed2b4a).

**VERDICT: APPROVE.** Nothing to fix.

**Did anything PR 11042 changed get lost? No.**
- I redid the merge by machine. The commit differs from the automatic result in three files: `census.rs`, `census/curved.rs` and `arc_end_rows.rs`.
- I took every line that main added to `census.rs` and `curved.rs` since the last merge and looked for it in the result. Those missing are all in code that the branch replaces: the calls and tests of `touch_answers` and `Corner::holds`, `materials_meet`'s old closure, and the signature, return and doc of `tangent_on_interior`, which now carry the foot's parameter as well.

**Is a refusal swallowed? No.** I followed each path by reading:
- `RayReader::unread` hands the first sign that escalated to the caller's `TakesUndecided`. Where none escalated it returns `ConesUnread::Undecided`, and `in_overlap_closure` then pushes a `CensusUndecidable` on the two cells.
- `face_cone` matches `EdgeUnread` as main does: `Undecided(cause)` goes out as an escalation, and `Refused` as unbuilt. Before the merge the branch gave the same two results.
- The searches that drop their findings (`planar_interiors_meet`, `shared_interior_witness`, `overlap_holds`) are the ones that dropped them before, and they still return the refusal itself.

**Is one reported under the wrong pair? No.**
- The places in `census.rs` that open a findings list on a pair are the same as main's (23 different lines, with the same counts). The branch opens none of its own and takes the caller's everywhere.
- `RayReader` holds no pair, so it cannot name one.
- The new row `a_corner_left_unread_by_a_sign_names_its_pair` checks this in both face orders. It passes at ε 1e-6; I did not break the code to see it red.

**Ran on d5264d2f62:**
- Body survey, six seeds, 11,994 draws, four seeds with vertices off their curves: every reading identical to 96e8b19c81, 0 wrong.
- Straight corners: 15,114 of 15,114 right.
- `arc_interiors`, `ray_order`, `touch_arc` and overlap rows at ε 1e-6: 142 pass.
- `census::` rows at 1e-9: 506 passed and none failed before my time limit cut the run, so not all of them ran.

**Not checked:** the rest of the suites, clippy, gates and docs. PR 10979 (`loftmatch/wrap`) also came in with this merge, and  I did not read it.
