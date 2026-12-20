# Round 2 to designer A: a rest's head that stops short beside a thin sliver

You are designer A. Below is designer B's round-1 report, verbatim.
You now agree on reach (the head reads strata: the surface, each
boundary edge, each vertex). On the inside test's cover you crossed:
each of you moved to the other's spelling (the capsule over the feet,
or the piece fattened by its height). Say whether B's round-1 final
state is one you accept as written; if not, the smallest change that
would make it yours and the argument for it (a case one cover decides
and the other does not, or a cost in the final state). Send the
orchestrator a reply with first line `REST-HEAD-SLIVER R2 A`, ≤40 lines.

---


## What moved me
- **A's probe moves me on reach (conceded).** I guessed the EMBEDCORNER Slivers were curved heads stuck on the Lipschitz arm. A measured them: both junction shapes have their feet **on the other face's boundary edge** (the edge lies in z = 0 with that edge). My final state asked only whether a piece's feet on the face's *surface* are Inside the trim. There the feet touch a stop, so my reading returns Undecided and the head still runs out of budget. My R does not decide the measured case; A's does.
- **A's spelling of the inside test moves me (adopted).** A clears the feet set of a stop when the piece's own distance to that stop exceeds the piece's height above the carrier plus the stop's error. That is the same argument as my capsule, with a better cover for the feet. Why: every foot f(q) satisfies dist(f(q), stop) ≥ dist(q, stop) − |q − f(q)|. This reuses the edge-against-edge distance `NearRun` already reads. It needs no segment-to-arc floors in `arc_distance_floor` and no bound on how far a curved piece's feet stray from their chord, which my capsule needed. It loses at most one height (≤ level) of clearance, which matters only within about a band of the stop, where neither spelling decides anyway.
- **What did not move:** none of A's points contradicts mine. On the refusal (A "sure", me item 3) and on what lost (box-by-corners, corner sector, budget, uncertified head, moved head) we agree, with the same reasons. On the taper, A answers my chart-orientation point with the same geometry. I answer none of A's; A's report holds where I checked it against the code (`piece_within`'s arms, `split` dropping `Within.stop`).

## Recommended final state, whole (likely)
1. **A head is bounded from above by the distance to a carrier at each stratum of the other face's closure**: its surface, each boundary edge's curve, each vertex. A piece is within `head_level` where, for one stratum:
   - (a) the piece's distance to that stratum's carrier is within the level, enclosed over the piece (on a flat carrier with a straight piece, "both ends suffice" by convexity, as a cheap stage);
   - (b) the piece is within the carrier's reach, so its feet are unique and continuous and form one connected set;
   - (c) the feet are decided on the stratum: for a vertex, trivially; for an edge, its feet's parameters lie within its span; for the surface, Inside the trim.

   Then each point of the piece is within the level of a point of the closed face. The Lipschitz arm stays as the last stage. The station arm, the plane chart-box arm and `foot_on`'s guessed point are removed, as degenerate or uncertified instances.
2. **(c) for the surface is `cell_region`'s argument, run on a second kind of connected set**: every stop is cleared by a lower bound on the set's distance to it, past the stop's certified error, and one station is placed by the point door. A chart cell supplies its bound by its ball (today) or by its corners against a straight stop (a later tightening, worth having for the walk). A piece's feet supply theirs by dist(piece, stop) − height. One reading, one argument, two set kinds. `cell_region` owns the argument and `part_distance` owns the distances.
3. **A rest in the band after a head that stopped on `Cuts`, or on `Floor` short of the leave, refuses as `Budget`**, naming the edge and how far its head reached, never as `Sliver`. `Split::Rest` and the census's `RestLine` carry each head's stop.

## The two points of difference
1. **Reach: yes, the final state above decides the junction case**, through stratum 1. For an arc piece against a line edge, the distance to the line and the foot parameter are both closed form over the piece. For a line piece against a circle edge (the fillet arc's carrier), the distance to the circle is closed form, and the foot's angle is decided within the arc's span. That takes log cuts to the tangent leave at about 6.6e-5, where d = s²/2r. One caveat: the feet must be decided *within* the span. At the shared vertex they sit on the span's end, so the bisection walks in toward that end, as the boundary-edge arm already does for line-line. (likely; argued from the closed forms, not built.)
2. **Spelling: it is one reading. A's spelling of the feet's bound is the final state; my capsule is withdrawn.** The capsule would be a second way to bound the same set's distance to a stop, needing new floors, for no case it decides that A's does not.

## Is this Ev's?
- **No, for the head.** This is a new means under PR 9619's ruling and `[topology.tiers]` as written: a foot decided on the surface, on an edge or at a vertex is a "point decided on the face", and nothing asks where the least is attained. The refusal fix is a defect fix. The `crates/topo/README.md` row for `cell_region.rs` is re-worded with the code.
- **The sibling trim-floor row (`embed/rest-trim-bound`): yes, it should be the same placement with three outcomes.** A piece's feet on the face's carrier are decided:
  - Inside: the carrier distance bounds the piece from both sides;
  - Outside: the distance to the face's boundary bounds it from both sides;
  - Undecided: neither, so cut.

  Two separate predicates ("feet Inside" for the head, "projection Outside" for the rest) would be two readings of one placement, which can disagree inside the band (`[one-way.readings]` "One"). The sibling should take the Inside/Outside/Undecided answer from the step-2 reading above, not decide Outside on its own.
- **The Outside half may be Ev's, as A says.** "Feet outside ⇒ the least distance is on the boundary" asserts where the least is attained. It holds for a plane, and for a curved carrier only within its reach (the nearest point in the face's interior would otherwise have to be a second local foot). It sits beside a sentence Ev's PR 8452 question shaped. I agree it goes to Ev with the sibling's PR, stating the reach condition, not here.

## For the orchestrator
- I agree with A on raising `a-trims-certified-error-is-the-locus-band-not-the-edges-measured-miss` from P3: fillet junction edges are tangent intersections, so their stops clear only at the band, and step (c) is undecided within a band of them.
- The order to build in: the refusal fix first (it makes every residue honest and makes a census able to tell budget from leave), then strata 1 and 2 for the head, then the sibling on the same placement.
- Still unprobed by either of us: the lens wall, the ruling witness's 136, and the turned pose's `B ∖ A`. Once `RestLine` carries the head's stop, one census run tells.
- No probes run by me, nothing pushed.
