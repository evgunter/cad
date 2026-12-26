# PR 11300: findings of the first review, and what to do with each

The report is `review-1.md` beside this file. Read it in full: it has the poses, the widths and what was switched off for each. It holds the pose, the slit's bodies and your counts. Its verdict rests on operations that main builds and the head refuses.

**The bar has not moved: no operation that main builds is refused, in any order, at any of the three ε.** Your batteries did not reach these. So each mend gets a row, and the reviewer's families (a corner on a rim beside its tangent; random edges within the band of a cylinder, a cone and a bore; every order, with a third solid) go into `analysis/splice/span-lies/` as batteries of yours.

## Taken

**1 and 2 (MAJOR): `past_an_end` refuses where main builds.** Mend it at the cause, in this order.
- First ask whether the stretch has to be read there at all. Where the end's own point is on the boundary (a corner on the rim), the first place that the stretch meets that boundary is the end, and the end has its own record. No member that passes through the end's point should then be asked where else it comes near. Check this against C5's rule that the nearest place is the event. Say what happens to a second place farther along the stretch: a member that comes back, or another member.
- Then the orders of finding 2 (`ChordSide` at 1.00001 to 1.004 zeros, and the `CarrierRead`), which are not corners. A member that the reading leaves unread must not refuse what main decides. Taking main's answer there is acceptable only if you show that it isn't silent: main's answer on that pose has to be right, or the finish has to catch it. Measure it on the random family (built, with the volume right or wrong, or refused), and don't argue it.
- Bring the reviewer's row over from `splice/review-11300-rim-corner` (`1a72bc520c`). Correct the last sentence of the CPAIR row ("No body door is known to reach the pose") if it still holds after the mend.

**3 (MAJOR): a slit that the measure can't read.**
- Cylinder: relax the cylinder's measure as you did the cone's, and look through every `Premise::Inventory` gate that takes a line on a wall to be a ruling. List them in the body, with what you did at each.
- Sphere (no lane for a line's pcurve; the wedge undecided): see first whether the slit's piece can be left unparted where it can't be stored, so that `A∖B±C` keeps main's right result. If that would ship a body that tier 3′ refuses, let it refuse with a type, say in the PR body which chains are lost and why that is right, and file a row. Ask me before you accept any loss outside the sphere.

**4 (MINOR): `(W∖B)∪C` is `CarryRefused` in one order.** Find out which edge and which test leave the record unread. PR 11174 is about to land with a rule for exactly this on the plane (an edge rests in a face only between two cuts with the edge on the surface at both, ends asked first, and a length test before the cuts). If yours lacks a piece of it, add the piece. `ClassificationInvariant` on legal operands: find the cause. Mend it if it is this unit's, and else file it as P1 with the pose.

**5 (MINOR): `turns_back` has no witness.** Find a pose on which it changes a result, and pin it. If there is none, take it out: a reading that nothing needs goes. If it stays, it shares one home with the census's reading of the same wall (style, Q1).

**6 (MINOR): surviving mutants.** For each of the five, a row that goes red, or the code goes. And one end-to-end row that shows what `past_an_end` is for: the reviewer's random battery loses 9 results without it, so take one of those.

**8, 9 (NOTE):** list the red row at 1e-6 as main's in the body, and correct the count in the TESSLIE row.
**10 (NOTE):** an in-band refusal is no `Off`. Let it refuse if no operation is lost by it, and say so if one is.
**7 (NOTE):** C5's *Not yet* entry says where certificates fail. Add the torus, in one clause.

**Style:** the stale citations of `on_the_run` (three); `cells` and `line_runs.rs`' copied clamp and sort get one home; the dropped `let _ =` in `a_keel_with_a_wall_tangent…` asserts what it can; `lying_on`'s doc. `run_in_curved_face` beside `run_in_plane_face`: compare them once PR 11174 is on main, and share what is one rule if it comes out simpler. If not, say why in one sentence.

## How
- The slow set of editor-core on the frozen head: stop it. It runs on the last head, once.
- Order: 1 and 2, then 3, then 4 to 6, then the rest. Push as you go, and tell me when 1 and 2 are settled and how, before you start on 3.
- Merge main once PR 11174 is on it. I will tell you.
- When done, send the head with: each finding and what became of it; the batteries' counts, the new families included, built against the merged main; what you ran and what you didn't. A second reviewer then reads the whole unit on that head.
- No Co-Authored-By trailer in the commits.
