# PR 10741: the findings, ruled

Both reviews are in, `reviews/PR-10741-a.md` and `reviews/PR-10741-b.md` on this branch. Both say APPROVE-WITH-FIXES. Read both in full. Everything below is TAKEN unless it says otherwise. `A-` and `B-` name the review.

You may push to `lever/corner-side-2` again.

## Must be fixed before merge

1. **An ellipse has no second wall** (A-M3, and your own class 1). `by_wall`'s `from_edge` answers `Unread` for an ellipse whatever it is asked, so a stretch before the departure is never bounded. A finds 44 of 88 gentle cuts of a shaft refusing `Budget`; you found two rims in one plane refusing `Wall`. Fix it at the cause: what bounds the distance from an ellipse. The coplanar `Over` is then one case and not the whole fix. If a bound off an ellipse is out of reach, say why, and correct `two-curved-edges-in-no-common-plane-have-no-side.md` and the body, which both say that the rest read their side.
2. **Your class 2**, the ball on the torus.
3. **A reflex corner on one tangent is cut into two exact half turns** (A-M1), and the boolean then reports a broken kernel invariant. The module promises pieces under 180°. A's quartering cost 8 builds in its poses 1e-6 past each other, so find the cut that keeps the promise and loses none. A saw three other invariants on ops that the base refused as `Corner(Straight)` (12 "every sheet of a line cone abstains", 6 "two crossing germs", 4 "odd number of surviving crossing records"). Trace them far enough to say what each is. One that is this PR's is fixed; any other gets a row where it belongs. The user must not be told that the kernel broke when it only could not decide.
4. **`a_fan_mev_rebases_the_plane_x_nurbs_class_...` is red on the head** (A-M2), with a new `PinchCornerUnread { why: Direction }`. The body is invalid either way. First find out whether that corner can be read: if so, the reading moves, and if not, the row does, with the reason.
5. **A departure can be answered where the edge first stood nearly 2ε off the other way** (A-N1). `dips` leaves out the end's own height. Add it. A's row becomes yours.

## Tests

6. **No row in `topo` holds the `Over` and `OneBound` answers** (A-N2, B-m2). Between them they planted the answer both ways in every reader, and nothing went red. B's rod lying on a block with its end flush reaches `Over` through an ordinary body, 432 times. Give each reader (`runs_into`, `sector_overlap`, `meets`, the fate cut, `slit`, the census's cones, the pinch) a case that goes red when its arm turns. Where no body or corner can tell the two answers apart, say so with the geometry.
7. **The osculating pinch's `Budget` pin holds for an empty list** (B-m1). Assert that the finding is there.
8. The guards: rows for `beside-the-foot` and `over-not-at-foot` exist now, on A's branch. **`corner-far-wide` cannot matter** (both, by the same argument: two near pairs put the third under 120°). So take out `short`, the `Option` in `Turn::Far` and `most`'s refusal, with their text, unless you can show a triple that reaches them. `apart` without its halving is caught by B's kissing discs.
9. Take the rows that each review says to keep, and drop their surveys. The corner oracle must have a part in the fast set (B's style).

## Smaller

10. `star/corner.rs` calls `Body::face_surface` inside the crate (A-N3). A gate row counts it.
11. Text that cites what is gone: A-N5 and B-m4 together. Fix, do not only delete: where an open row's proposed cure was a deleted function, say what the cure is now. A thinks that the defect of `the-identity-clause-reads-two-zero-angle-sectors-along-one-ray-as-overlapping` may be gone; find out and close it if so.
12. `Holds`' doc says that an edge along both bounds answers the first (A-N7, B).
13. `unproved_bend` lets `On` stand for a curve that was not read (A-N8). If a user can reach it, it refuses or is said. Otherwise say why it cannot be reached.
14. `Corner::holds_direction` gives a bare direction a run as long as the longer bound, and `bound_run` makes one another way (B's deviations, A's style). The spec gives a direction the segment to the far points, or what the verdict is used over. One home, by the spec.
15. `Unread::Direction` means four things and `Budget` three (both). A reader takes `Budget` for work spent. Give the ones that say something false a name of their own, `map_err(|_| Unread::Budget)` first.

## The body

16. "No body goes from valid to refused" was false when it was written. Say what was run and what it showed, the slow rows with it.
17. "What refuses now" leaves out `OneBound` (A-N4), `Unread::Direction` out of the pinch, and whatever is left of 1.
18. State the gain (A-N6): several hundred of A's bodies that the base refused now build with the right volume.
19. The line and the row owed for the false `SameSideInterference` that this PR cures, as agreed before.

## Style

Yours to judge, all of it, with the starred ones done unless you say why not. **Argued down**: B-m3, since a draft's gate runs nothing by design in busy mode, and your local run is the evidence. The derivations in prose (A, last point): keep each once, where it is checked, but do not spend a day on it.

## Verify

The slow rows first, as in my message of 21:20Z: 2,196 of them on the fixed head, at 1e-9. Then the fast sets of the five crates at the three ε, the gates, and `sweep`'s five rows at 1e-6 and 1e-12. A's body survey at 1e-9 is worth one run at the end, against its table: nothing right may become refused.

Report in at most 100 lines: each number above with what you did, and what you found that neither review saw.

## Added

20. `three_pieces_near_tied_read_their_differences_derivative` is red on the clean head at seed 0x9905 (A-N2). Say whether the base is red there too. A seed that finds a counterexample is pinned beside its fix, or filed where it belongs.
21. `range`'s `ahead` check (`claim/edge.rs`) is held by no row, A's oracles included (A, claim 14). A row, or the reason that it cannot matter.
