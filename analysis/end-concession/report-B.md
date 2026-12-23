# How far a closing crease's end may concede: designer B

(The 2026-12-17 report for the earlier fork, formerly at this path, is kept as `report-B-2026-12-17-interior-reading.md`.)

Terms. **Margin** m(t): the sine of the angle between the faces at point t of the edge, times the lever arm there; a distance. **In band**: m ≤ ε. **Past the band**: m ≥ Kε, K = 10. **Sliver**: between the two. **In-band stretch**: the part of the edge beside an end where m ≤ ε. **Reader**: the whole-edge contact reader (`contact.rs`). **Station**: one of the 7 interior sample points check 4 and the must-carry rule also read, at eighths of the edge.

## Recommendation

**Do not bound the stretch. An edge whose margin falls into the band toward an end is classed by the margin it reaches along the edge. What is conceded at the end is a distance between the faces, within ε. The length of the in-band stretch is a level set, and no decision reads it.** Then make that rule uniform, because today's code follows it only in part:

1. **At any end, not only an apex.** A ruling cut off just short of the apex is read as the ruling that reaches it is.
2. **Concede only what goes against the crease.** The bound within ε is on how far the end's value carries the margin across zero *against* the crease's sign. A value on the crease's own side concedes nothing, so it needs no bound.
3. **A station inside the in-band or sliver stretch refutes nothing.** Today it stops check 4 and must-carry, so three consumers of one fact differ.

What the edge is otherwise: margin in band over the whole edge, a **tangency**; greatest margin in the sliver band, or not decided by order two, **unread** (a refusal once 9374 Q2 lands); margin entering the band *between* the ends, **mixed**, as today.

Why, in one line: every bound on that length is a fixed angular tolerance, which `[tolerance.epsilon]` forbids, and Ev has already ruled on this geometry for two cells that share a vertex (PR 4335).

## Premise corrections

- **"θ = 1e-7 over (0, 1): a crease" is true of the reader only.** Check 4 and must-carry both answer `InBand`: the station at 1/8 has m = 6e-9, a sliver. Measured: reader crease, both others escalated, at θ = 2.2e-8, 3e-8, 5e-8, 1e-7 and 1.6e-7; all three agree from 1.8e-7. The `Intersection` certificate asks the reader (`certify.rs`, `pair_contact_class`), so it sides with the reader. This breaks 9374 Q1 (one reader, every consumer), and where it breaks depends on `CERT_SAMPLES`.
- **"The rule says nothing about how long" is true of the text, not of the code.** The end's rate is decided past Kε at the length of the piece it is read over. With an exact zero at the end, the in-band stretch is then at most 1/K of that piece at order one, and 1/√K at order two (derived). Measured at the limit (θ = 2.2e-8): 9.5% of the edge. At 2.0e-8 the edge is unread. So the concession is never most of an edge.
- **The end rule's phrase causes this row.** C7 says the sine is conceded "as a distance within ε of the vertex". That reads as a distance *along the edge*. The code and the borrowed rule concede a distance *between the faces*.
- **The asymmetry is worse than the P3 row shows.** On main an ordinary 1e-3 rad crease is a crease over (0, 1), but over (1e-7, 1), (1e-6, 1) and (1e-5, 1) it is `InBand`, with all 7 stations transverse. Removing the worst part of a crease makes it unreadable.
- Confirmed: θ = 1e-7 is Smooth to t = 2.09 cm; θ = 1e-3 is Smooth at t = 1e-6 (to 2.09e-6); θ = 3.3e-7 over (1e-3, 1) is `Mixed(Turn)`.

## Why

**1. Ev has ruled on this geometry.** PR 4335 (`[ev]`, merged 2026-10-09) asked it of two edges leaving a vertex at 1e-8 rad, within the band for the first 10 cm.
- The answer Ev was given: "That extent (about Kε / sin α) is a level set, not a decision. Nothing should read it"; "A 1e-7 rad corner is legal at 1 m … and a coincidence at 1 cm".
- Ev: "i am definitely happier with referring to the greatest distance than to a lever arm for something that might not be straight", then "otherwise sounds good!".
- It stands as `[topology.census]`: "Near what two cells share, every pair is within the band whatever its angle. That neighbourhood is not a coincidence, and its extent is not a number the census reads", and "a definite number is a legal configuration, however thin".
- The wording is agent-written; the greatest-distance preference is in Ev's own words. An edge's two faces beside its end are the same picture one dimension up.

**2. A bound is a fixed angle.** At a first-order end m = c·s, with s the distance from the vertex and c a pure number (sin θ·sin α on a cone's ruling, 1 at the mitre). The in-band stretch is ε/c, so "at most Nε" *is* "c ≥ 1/N". ε cancels, leaving an angular threshold with no lever.

| case | in-band stretch | past the band from |
|---|---|---|
| mitre, unit cylinders | 1.0 ε | 10 ε |
| 90° edge at an apex, α = 0.5 | 2.1 ε | 21 ε |
| same, α = 0.1 / 0.01 | 10 ε / 100 ε | 100 ε / 1000 ε |
| θ = 1e-3, α = 0.5 | 2,086 ε | 20,860 ε |
| θ = 1e-7, α = 0.5 | 2.1e7 ε | 2.1e8 ε |

A literal ε-ball refuses the 90° edge at every apex of half-angle under 90°. N just over 100 keeps the 90° edge on the α = 0.01 needle and refuses a 1° crease on the α = 0.5 cone. No N has a reason.

**3. The rule C7 borrows has no such bound.** `[topology.tiers]` bounds "how far they could carry the piece **across** the separator" as one distance within ε, and says "No length gates that proof". "Across" is also why point 2 of the recommendation is the faithful form.

**4. It is true to within ε.** On the in-band stretch the faces are within ε of a tangency *and* of a crease; both readings hold there. Beyond it only the crease holds. So "crease" is the one class true of the geometry to within ε along the whole edge, which is `[tolerance.epsilon]`'s test.

**5. It is inherited by restriction.** If (0, b) is a crease, so is (a, b) for every a whose remaining length still brings the margin past the band. Today that fails.

**What stays true, and should be said to Ev:** (0, a) cut wholly inside the stretch reads as a tangency while its parent is a crease. That is the 1 m / 1 cm answer Ev accepted. No rule on the end alone avoids it without a fixed angle.

## Alternatives, as final states

- **Bound the stretch, refute past it (strongest; the row's first option).** It gives pointwise agreement with D1, and no edge has 2 cm of coincident faces called a crease. It loses on reason 2: N is a second global tolerance. It also refuses or loses valid shallow creases at an apex that are fine on a cylinder of the same size.
- **Bound the arm, not the length, at the stretch's far end.** This cures the needle: a 90° edge gives 1 ε at every α. But the arm there is ε/sin θ, so it is again a fixed angle.
- **Refuse wherever D1 decides Smooth with its own arm past the band.** It looks parameter-free. It is sin θ ≥ 1/K, so every crease under 5.7° into an apex is refused. K is the noise multiplier and was never an angle. It also refuses the mitre, whose arm is the cylinder's radius and which D1 reads Smooth within 1 ε of the corner.
- **A stated fraction of the edge.** Already implied (1/K). A smaller one is a constant with no source.
- **Split the edge where the margin leaves the band.** Rejected in 9374 Q4: vertices at points that are no feature. The new end is itself in band.
- **Leave main as it is.** Same bound (none), so coherent on the question as asked. But it keeps the apex as a special case, the refused 1e-3 creases, and the check 4 / reader split.
- **Keep P3 mixed (concede only where the closing is exact).** The argument for it: at t = 1e-3 nothing closes. But the reader already concedes an in-band *sine* at any end by value, exact zero or not, and D1 reads only the product. Two edges with the same m(t) should not differ by which factor made it small.

## Consequences

- 90° at an apex (α = 0.5 to 0.01) and the mitre: unchanged creases, measured on main and on the prototype.
- P3 becomes a crease. `a_ruling_whose_margin_leaves_the_band_is_no_one_class` flips and is re-pinned as the restriction property.
- `Closes`, `Ruling::apex`'s use in the end reading, and `edge_touching` are deleted: fewer cases, not more.
- A station's decided *opposite sign* still refutes. So does a class that disagrees outside the stretch the reader read one order down.
- Reversible: one reader, nothing stored.

## Ratified text

Only C7's end sentence. `[tolerance.epsilon]`, `[topology.census]`, `[topology.tiers]` and D1 stand. Proposed:

> Where the margin (the dihedral's sine at its arm) is not decided past the band at an end of the edge, that end is read one order down, as a side is read at its order of contact ([topology.tiers]): how far the lower orders there carry the margin against the crease's sign is conceded as a distance between the faces, within ε, and its first order not zero there is decided with the crease's sign. The edge's class is then that of the margin it reaches. The stretch beside the end on which the margin is within the band is a level set and no decision reads its length ([topology.census]); a station inside it refutes nothing. Today's means: orders one and two are read, the order's rate is decided past the band at the length of the stretch it is read over, and an end undecided at order two is unread.

**A second correction, needed whatever is decided.** C7 goes on "The faces then close at that vertex: flat where the dihedral's cosine there is positive …; folded otherwise". Since 9695 an apex end reaches that sentence, and at 90° the faces close neither way. It should begin "Where the sine itself closes, the faces close at that vertex: …".

Provenance: the end sentence is agent-written (`2db3fbdbd9`, 9374 Q4: Ev "this sounds good"); the apex clause is 9695 Q1 ("sounds good!"), whose body told Ev this question would follow.

## Does it need Ev? Yes, one question

The main answer follows from ratified text, but 9695 promised Ev the question and the uniform form changes what C7 decides. Ask:

> **When the margin between an edge's two faces falls within ε toward an end of the edge, is the edge's class decided by the margin it reaches along the edge, with the length of the stretch inside ε read by nothing, as you ruled for two cells sharing a vertex (PR 4335)?** On yes, the rule holds at every end, not only an apex. On no, an angle below which no crease may run into an apex has to be chosen.

## Confidence

- No bound on the length: **sure** (the algebra, and PR 4335).
- Any end, not only an apex: **likely**. Severable: without it the main answer stands and P3 stays mixed.
- Concede only the adverse part: **likely**; sound by algebra (margin ≥ −ε + a term of the crease's sign).
- Stations inside the stretch refute nothing: **likely** on the principle, **unsure** on the mechanism; not built.

## Measured, and assumed

- **Measured** on origin/main `eeefb2bcae` at default ε: every reading above (`report-B-probe-main.log`).
- **Prototype** of points 1 and 2 only (`report-B-prototype.diff`, log `report-B-probe-prototype.log`): (a, 1) reads as a crease for θ = 3.3e-7, a = 1e-4 to 0.1, and θ = 1e-3, a = 1e-7 to 1e-4. Of 87 `contact`/`edge_wedge`/`dihedral`/`tangent` lib tests, one fails: P3, as intended.
- **Not finished:** a full `geom-brep` lib run, on point 1 alone, was cut by the 600 s slot after about 1,960 result lines, with P3 the only failure. `topo`, `sweep`, `mesh`, the demos and other ε values were not run.
- **Assumed:** no consumer takes "crease" as leave to skip its own pointwise decision inside the stretch. I listed the callers but did not audit them; the implementer should.

## For the implementer

- **The end's threshold depends on how the cover is cut.** A line is one piece; a conic's span is cut into up to eighths of a turn, and the rate is levered at the *piece*. So a slow end on a conic can be unread or mixed where the same margin on a line is a crease. It fails closed. By the rule, the length is that of the edge out to where the margin is decided. Derived, not measured; file it if it is not folded in.
- An order-two end can put a station in the in-band stretch, so check 4 would read `Mixed(Class)` on a crease the reader certifies. Derived; point 3 removes it.
