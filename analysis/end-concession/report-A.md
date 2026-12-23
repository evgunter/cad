# How far may a closing crease's end concede? Designer A

Tree: origin/main `eeefb2bcae`. The older report of this name is now `report-A-2026-12-17-interior-reading.md`.
**Terms.** The *margin* is the length the band is held against: today, the sine of the faces' angle times its lever arm.
An end *closes* where the margin is zero there. The *closing place* is the point of the carrier where the margin is
zero. The *approach* is the stretch from a closing end out to where the margin leaves the band.

## Recommendation (likely)

**Bound where the crease closes, not how long it stays in the band.** An end is read one order down only where the
faces close *at that vertex*: the closing place lies within ε of the vertex, as a distance along the edge.
- **If it does:** the first nonzero order decides, with the crease's sign. The approach belongs to the crease however
  long it is, and no station on it refutes the crease.
- **If it does not:** nothing is conceded. The end is read as any other stretch is, so an edge that leaves the band
  further along is mixed or unread, and refuses.

**Why.**
- A closing is a coincidence of two points, the vertex and the closing place. The kernel decides that everywhere by the
  distance between them within ε. C7's ratified words already say it: "conceded at the band, *as a distance within ε of
  the vertex*". The code instead tests the margin's *value* at the end, which says nothing about where the zero is.
- Past the closing place the crease's sign is certified at every point. That is what "a crease of one sign" claims.
- Every closing has an in-band approach, of length ε over the slope, so a cap on that length refuses ordinary creases.

## Premise check

1. **The long in-band stretch is not the defect. A stretch of the wrong sign is (sure, measured).** Two unit cylinders,
   axes 1e-6 rad apart, along their shared ellipse, from 0.9 mm before the point where they are tangent to 1 rad past it:
   - the sine is −9.0e-10 at the start, crosses zero 0.9 mm in, and is +7.7e-7 near the end;
   - main's reader, must-carry and check 4 all certify one **convex** crease; it is concave over the first 0.9 mm;
   - the end's value (0.9ε) is in the band, so today's test concedes it. The closing place is 0.9 mm from the vertex.
   In general the value test can concede a wrong-signed stretch of up to about 1/K of the end piece, K = 10.
2. **The rule was never unbounded.** The deciding order must pass the band over the end piece. So at first order the
   margin is within ε over at most about 1/K of that piece, plus the conceded value's share.
3. **The brief's 2.1 cm case does not reach a finished body.** At θ = 1e-7 over (0, 1) the reader says crease, but
   must-carry and check 4 both answer `InBand` at their first station (margin 6e-9). At θ = 1e-6 all three say crease.
4. **The meter is changing, and the brief does not say so.** PR 9727 (Ev: "yes, these both seem good"; merged 2026-12-22,
   text only, code not built) makes tier 3's margin the faces' greatest parting to second order,
   max over s ≤ R of (sin θ·s − ½|κ_rel|·s²), R the narrower face's run. Computed under it, not measured:
   - θ = 1e-7 on the cone parts by about 3e-15 m at t = 1: a tangency along the whole edge, so that case disappears;
   - θ = 1e-3 stays in band for about 3.7 mm (today about 2 µm);
   - a 90° mitre between cylinders of radius 1 cm and 2 cm closes *quadratically*, and is in band for about 4.5 µm.
   A cap on the approach gets worse under that meter. The closing place does not move: it is where the sine or the arm is
   zero, whichever meter is used.

## What DESIGN's order-of-contact rule bounds

`docs/DESIGN.md`, "A side, and the order it is read at", concedes the lower orders because they "are zero on what is
shared only to within the stored data", and bounds "how far they could carry the piece across the separator", as a
distance within ε. It never bounds how long the piece stays near the separator: an order-two contact stays within ε for
about √(ε/κ). So the borrowed rule bounds the error of the zero, not the slowness of the departure. For a crease along
its edge, the error of the zero is how far it lies from the vertex.

## The rule on the cases

Prototype in `contact.rs`, probed at reach 1, ε = 1e-9. "Capped" is the main alternative: in-band stretch ≤ ε, which
the prototype bounds from above. By hand the stretch is 2.1ε at the 86° apex, but 0.71ε at the 90° mitre: an exact cap
would just admit that one mitre, and its refusal below is the bound's looseness.

| case | main | closing place | capped |
|---|---|---|---|
| 86° plane into the apex (θ = 1.5) | crease | crease | **unread** |
| θ = 0.5, 0.05, 1e-3, 1e-5 into the apex | crease | crease | unread |
| θ = 1e-6 into the apex | crease | crease | mixed |
| mitre, equal unit cylinders at 90° | crease | crease | unread (bound) |
| same, axes 0.5, 1e-2, 1e-4 rad apart | crease | crease | unread |
| same, axes 1e-6 apart, from the tangent point | crease | crease | mixed |
| same, from 0.9 mm before it (sign turns inside) | **crease** | mixed | mixed |
| same, from 0.9 mm after it (in band, never closes) | **crease** | unread | unread |
| cone, θ = 3.3e-7 over (1e-3, 1) | mixed | mixed | mixed |
| cone, θ = 1.5, starting 5e-9 off the apex | unread | unread | unread |

- **Tests under the closing-place rule:** the 287 geom-brep rows matching contact, edge_wedge, dihedral, certify,
  row_contact and tangent all pass.
- **In `sweep`:** its lib rows on fillets, cones, blends and spindles pass (76). Of 609 integration rows filtered on
  fillet, blend, mitre, lemon, football and round, 572 passed before I stopped the run, and two failed:
  - one fails the same way under main's rule (`a_box_with_a_round_standoff_along_z_splits_on_the_cutaway_plane`);
  - one was my prototype dividing by an undecided quotient. Fixed; the 57 football, lemon and mitre rows then pass.
- **Real closings sit at rounding:** every conceded end in those bodies had its closing place within 2e-14 m of its vertex.

## What the final state makes true

- **A certified crease has one sign at every point more than ε from a closing vertex.** False today.
- **One test for both causes.** PR 9695 already reads the *arm's* closing by place (the end within ε of the apex plane),
  and the *sine's* by value. The place test covers both. In the prototype it gives 9695's answers with its apex-only
  flag (`Closes`) bypassed, so that flag and the separate conceding arm can go.
- **A tangent point inside an edge must be a vertex.** An in-band dip inside an edge refuses; cutting the edge at the dip
  does not turn the halves into creases unless the faces really close there.
- **The answer does not depend on where the seven stations fall**, given the clause on stations. Today a station on the
  approach refuses the edge. That is rare under today's meter and will not be under PR 9727's, where an approach can
  cover about √(1/K), a third of the end piece, and so hold a station.

**What stays possible.** A pointwise reading on an approach still says Smooth, rightly: the faces part there by less
than ε. Only the edge's reader can tell a closing crease from a tangency. And cutting an approach off its vertex changes
the class: (0, 1) is a crease where (1e-3, 1) is mixed. That refuses loudly, at an end that really does not close.

**How it is decided.** Decide the quotient off zero first. The lower orders can then outweigh it only out to a bounded
fraction of the piece; that fraction times the piece's length, bounded from above, is decided within ε. At order two a
double zero is located only to the square root of the rounding, so a metre-scale order-two closing may be unread. No
row I ran reaches order two. It is reversible: local to `end_read`, nothing stored. Under PR 9727's meter, ask this of the sine and of the arm, not of their combined parting.

## Alternatives

- **Cap the approach at ε, and call a longer one mixed (the strongest).** It would make the edge agree with the pointwise
  reading everywhere more than ε from the vertex. It loses because the approach is ε over the slope, and on a cone the
  slope is sin θ·sin α < 1, so *every* edge into an apex is refused, the 90° one included (measured). A mitre passes
  only while its slope is 1 or more: at 90° just, at 0.5 rad between the axes (2ε) not.
- **Cap it at a multiple of ε, or a fraction of the edge.** A multiple is a constant no geometry gives: it refuses a 3°
  cut through an apex over some tens of nanometres, or a needle cone at any angle. A fraction already exists, 1/K.
- **Keep the value test (main).** It certifies the wrong convexity over a macroscopic stretch (premise 1).
- **Concede any in-band end whose sign is certified, closing or not.** It would survive cutting the edge. It loses because
  a vertex cut at an in-band dip would make two creases out of an edge that is refused whole, and because a move within
  the band puts a turn inside such an edge.
- **Split the edge where the margin leaves the band.** Vertices at points that are not features (rejected on 9374).

## Ratified text: C7, `crates/geom-brep/README.md`

This changes what the end rule decides, and Ev ratified that rule (9374 question 4; 9695 question 1, whose body reserves
this question). So it goes to Ev. In place of "Where the sine reaches the band at an end … an end still undecided at
order two is unread":

> Where the faces close at an end of the edge (their sine vanishes there, or its arm does: a cone's ruling at its apex),
> that end is read one order down, as a side is read at its order of contact. That they close *there* is a coincidence
> of two points, the vertex and the place on the edge's curve where the margin vanishes, decided as any other is: the
> distance between them is within ε. The first order not zero there (one or two) is then decided with the crease's sign;
> an end undecided at order two is unread. Past that place the sign holds at every point, so however slowly the faces
> open, the stretch beside the vertex where they part by less than the band is the crease's own, no tangency, and a
> station on it refutes nothing. An end in the band where the faces do not close is read as any other stretch.

`[tolerance.epsilon]` and `[topology.tiers]` do not change.

**The one question for Ev:** *Where a crease's margin falls into the band at an end vertex, is the end conceded exactly
when the faces close within ε of that vertex, with no limit on how long the margin then takes to leave the band?*
Yes: build the place test and the clause on stations. No: the value test stays, with its wrong-signed stretch.

## Confidence
- The value test certifies a wrong sign: sure (measured). A cap at ε refuses the 90° apex: sure (measured, and by hand).
- The place test as the rule: likely. Its fit with C7's existing words and DESIGN's order-of-contact rule: likely.
- No real body moves: likely. `topo`, `mesh`, the demos and the rest of `sweep` were not run; other ε rows were not run.
- PR 9727's figures: likely (hand arithmetic). Order two is unused today: unsure beyond the rows I ran.

## For the orchestrator
- **Prototype gap.** Covers beside spline walls (`net_cover`, `plane_cover`) carry no carrier into `end_read`, so the
  prototype left them on the value test. The unit must give them a length bound from the row itself.
- **The clause on stations is not prototyped.** `class_pass` and `station_fold` refuse before the reader is asked, so the
  fold must learn which ends closed and how far each approach runs.
- **Tell the unit that builds PR 9727's meter**: the contact reader still decides sin θ·arm, so until it moves too, the
  edge reader and tier 3 meter different lengths.
- **The row's witness**: premise 1's cylinders (`end_fork_a_probe` in `report-A-prototype.diff`).
- Worktree and target deleted; nothing committed, pushed, posted or filed.
