# Review of 91f5fd90de0..43bf2d88fee (posts that touch, the coverage's move, the step refusal)
**APPROVE WITH FIXES.** The section reading holds on all five of its claims. The sixth claim is too wide: a post with a rod touching it from inside,
less the rod, builds only where the touch lies on both seams (T1). It fails the same way for upright posts, so it is no fault of this change.

Paths are under `crates/`. Own worktree and own cargo target directory. Probes and logs: `probes-d/f/`.

## The claims, on the section
Seen: 20 000 drawn pairs at each of 1e-9, 1e-6 and 1.37e-12, axes tilted inside the band, and 20 000 more with another seed at 1e-9, 1e-6 and
1e-12. Ratios 1 (a hair off, too) to 30; touches from outside, inside and at both ends; bends at the touch from 0.2 to 4 times the other's, equal
ones among them; gaps from 0 to 1000 eps. Against my own extrema of the distance: **0 wrong counts, 0 places off the walls by more than the band,
0 panics.** Every other pose refuses by name.

1. **A touch only where the section turns once and stands on the wall: holds.** Read and seen. The listed place is within 5e-7 m of the true turn at 1e-9
   and at 1.37e-12, and 9e-6 at 1e-6, the size of the root of the band. With the bend check out, `a_touch_that_all_but_osculates_...` is red.
2. **Crossings never odd: holds.** See N1 for a build without debug assertions.
3. **No touch listed twice: the argument is right, for a fuller reason than the one given.** That a cut stands off the wall says only that the touch is
   not at the cut. The danger is a stretch whose steps leave it and land on the neighbour's touch. That cannot happen: if the section bent one way
   and turned outside the stretch, each point tried inside would be farther off the wall than the nearer end, which is already past the band, so the
   walk would have cut there and not left the stretch. So a stretch left with both ends on one side holds its own turn. With ends on two sides, the turn stands
   past the band and is refused. Seen: 0 double listings, with touches at 0, a quarter and a half turn.
4. **Two crossings nearer than the band are one touch: holds,** as on the round twin.
5. **A gap a hair past 10 eps is never a touch: holds.** Seen at 9.99, 10.001, 10.01, 10.1 and 11 eps, both sides.

What refuses though it touches: near-equal bends, as the tracker says. At 1e-9 that is mostly a bend within 1 % of the other's; at 1e-6, 10 %
and at times 30 %.

## Claim 6, the bodies
- **Posts of the row's kind, touch turned to 0, 0.3, 1, 2 and 4 rad, outside and inside, tool long and short, leaned and upright, all four operations, at
  1e-9, 1e-6 and 1e-12:** 144 of 160 build at each, volumes within 1e-15. The 16 that refuse are T1's, eight leaned and the same eight upright.
- **Rods along any axis, ratios 1 to 4, unequal, near-round and osculating (40 pairs at each of 1e-9, 1e-6 and 1.37e-12, 250 more at 1e-9):** 0 wrong volumes,
  0 panics. Refusals that no round twin showed: T2, and mostly bends equal to 1e-5 or better, undecided (`TangentLocus`).

## MINOR
**T1. The row and the tracker say that two leaned posts that touch from inside combine in all four ways; the post less the rod does so only where the touch lies on
both seams.** Seen. `sweep/tests/two_walls_leaned_one_way_combine.rs:142-164`. The row puts every touch at angle 0, where both walls' seams run. Turned to any other
angle, `post less tool` refuses at each eps: `CarryRefused` (`Unread`, record 6) with the tool through both caps, and `ResultInvalid`
(`CuspEdgesMissing`) with it ending inside. Upright posts refuse alike.
At angle 0 the body that builds is the one that the open row `work/tang/a-nested-internal-kiss-subtracts-as-two-pi-seams-...` calls wrong in its topology on
upright discs: each wall keeps its own seam where two cusp edges are owed (volume right, validators pass). Read, not traced on the leaned body. Fix: turn the touch
in the row, pin the refusal, cite that row, and say so in the tracker.
**T2. A short rod with steep ends that touches a post refuses in all four ways.** Seen: 11 of 59 outside pairs with a short rod, and 7 inside.
`TangencyUnsupported`, from `Uncertified::RunStraddles` (`topo/src/boolean/mod.rs:10951`). Case: rods of sections 0.792 and 0.918 (ratios 1 and 1.2), the second
0.8 long. The table reads how far the faces run off the ruling, and ends that lean give it two answers. Loud, and older than this change, but the tracker's
"What refuses besides" leaves it out. File it.

## NOTE
**N1.** `geom-brep/src/pair_section/abreast.rs:136`: beside a touch the walk skips its own count test, so a release build reads the count nowhere. By 3 it cannot be odd.
**N2, the step refusal.** True for the egg: two touches, of which the reader states one or, where it finds both, none. The same arm also takes a plane against
an elliptic cylinder (`geom-brep/src/shared_curves.rs:118`), which touches along one line only, so there the words would be false. I found no pose that
gets there, since a plane's touch is read at the file's band first. Asking that both be walls would settle it.

## R1 and R3, and the move
**The move changed nothing.** Read line by line: same frames, forms, slope and meet. **R1 is answered:** with `C q(a, a')` dropped the new row is red.
`cylinder_arm` is the same radius as before on a round wall. Mutants of the new code, each red at three eps: the bend check, the gap's sign, the place at the
window's middle, stretches passed over. Rows green: 12 parallel, 5 leaned posts, 16 step-import, and 34 lib at 1e-9 and 1e-6. At 1.37e-12, which is no
tolerance that you named, the thin rod's row runs out of `ruling_cells`; at 1e-12 it is green.

## Style
- **S1 (Q3, sure).** T1: a row whose one free angle is the one where the seams help.
- **S2 (Q2, likely).** `abreast.rs:28-31`: give the reason under claim 3; the sentence there proves less than it says. Q1, Q4 to Q8: nothing.

## Not checked
My drawn pairs at the enclosure and dual scalars (the repo's rows alone), and whole suites.
