# Corners fork, round 3: B

**A tied vertex holds two facts, not one:** the *side* (where the edges go), always; and the *curvatures apart* (what the embedding question uses), only where the second order is what gives that side. The body is legal at tier 3 where the side is decided.

**When the curvature fact is held.** Over the part the side was proved on, the second derivative of the stand-off is decided one sign, toward that side. Today's test, the curvature difference's sagitta at the shorter edge's extent, is again a length no point stands off by.

**The ellipse against the circle:**
- Side: outside, decided. Tier 3 passes the vertex.
- Curvatures: they differ by 1e-8 toward the *inside*, which lifts the circle at most 5.1e-13 m. The second derivative changes sign at about 8e-3 m, before anything stands past the band, so no curvature fact is held. Today `read_tie`'s test passes (1.25e-7 m), so one vertex there would keep it, pointing the wrong way.
- The embedding question does not get what it uses, and should not. DESIGN already says what follows: it "refuses, naming the vertex or edge and the reading tier 3 lacks". I expect it cannot certify this pair today either, since the curves cross at 0.02 m, within ε (likely; not run).

**The pinch gets better.** Its curvatures do give its side, so the fact is held. The question's *depth* there is (1e-6)² ÷ (2 × 0.5) = 1e-12 m, conceded within ε. That depth is the same length as our "no more than ε off the other way", so both readers use one notion of tangent. Today `tied` calls this pair two rays, by the tilt times the extent; that test has to change too.

**A gap in both our reports.** Two edges that bound no common face have no side about a normal. There the vertex holds that they stand clear, and the direction, which `TiedVertex::parting_dir` carries today and the embedding question reads.

## DESIGN item 3, in place of "First order settles it wherever … (a **tied vertex**)"

> A side is right only where it is true of the faces and edges themselves to within ε ([tolerance.epsilon]). At a vertex, two edges lie on the side on which one first stands clear of the other, going out over the part where both run: past the band there, and before it no more than ε off the other way. Where they bound no common face, what is settled is that they stand clear, and in which direction. The body is legal there only where this is decided. Where the two leave along a common tangent direction to within ε (the body's tangency, below), it is kept as a fact of the vertex (a **tied vertex**), and with it that their curvatures are apart, where the second order is what decides it. At an edge, first order settles the side wherever the two faces leave along different directions. Where they leave along a common tangent direction, tier 3 reads the side one order down: the body is legal there only where that reading decides it (the tangency is jet-determinate), and the side is kept as a fact of the edge (an **end**: a cusp or a knife slit);

**One matching edit in "The body's tangency"**, or the two passages disagree: "where it holds one (an end, a tied vertex)" becomes "where it holds one (an end, or a tied vertex whose curvatures decide it)".

This text says nothing of an edge leaving tangent *into another face's corner*. Nothing in tier 3 reads that today (`tied_vertex`'s "What is not read"), and the question already refuses there.

## A's round 2: agreed on the rest, with two notes

- **A is right that one point does not prove both halves** for a line or circle pair. The means must also place the other zero past the known point, or bound the excursion before it within ε. I withdraw my wording.
- **A is right that "clearly apart by tangent" needs a bound too.** The consequence is larger than either of us said. It covers a spline edge at *any* corner angle, a natural class, not only pairs leaving the same way. So the bound from the spline's hull has to land *with* this unit; "refuse until built" is acceptable only for two splines leaving the same way. The demo count should cover both.

A's two open questions are settled: DESIGN changes in the same PR, and the one-sided claim is its own type.

**Confidence.** Sure: the side and the curvature difference are separate facts and point opposite ways on the ellipse. Likely: the second-derivative test is the right condition for holding the curvature fact. Not checked: every use of `parting_dir` in `injective.rs`. I read its type and where it is filled, and listed its uses; each should be shown to rest on the curvature fact, not the side.

