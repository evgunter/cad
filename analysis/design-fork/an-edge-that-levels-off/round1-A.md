# Fork 6, round 1. Designer A

**I withdraw the sign on the head.** I now hold: no new check, the pair proof's coefficient stays the derivative, and the text gains two clarifying sentences. I still part from B on one edit, the quotient.

## 1. Does the branch do anything wrong on the measured body?

No. With the correction, the bend body rises all the way and its second derivative is positive throughout. It is a thin wedge past its bend, and the order-two reading admits it as the text asks. My round-0 premise 3 ("the branch departs from the text") was wrong, and I retract it.

Two things remain, neither about that body:
- The doc comment on `held_to_ties` gives a false reason ("Tier 3 decides that"). B says the same.
- B's open query still stands: the row "`c·x²` to d, then its tangent line" has second derivative zero on the line, so which reading passed it over a 0.5 m cell is unexplained. The correction covers only the body with the `t·x²` term.

## 2. The level run

**B's point moves me on the head, not on the quotient.**

- **Where B is right.** The level edge never meets the face, and a run rising at 1e-13 from the same height is accepted. A finding against the body that turns on that sign tells the user a distinction they cannot see, which `[tolerance.recourse]` forbids. So the head must not refuse it as a gap.
- **My objection to the quotient (B's edit 2).** The derivative's sign is what ties closeness to the tie: a piece whose offset keeps growing cannot come back. The quotient is the offset's own sign divided by positive factors, so it certifies any piece that stays on one side, including one that returns.
  - B concedes this for an edge: the returning quartic certifies at the pair, and only the rest refuses it.
  - A face's interior has no rest. Take a roof that leaves a shared edge, clears the band, and bulges back to 0.3 ε over the floor in mid-face, away from every edge. Offset ÷ distance is positive everywhere, so the quotient certifies it, and no part, rest or wholeness ask reads it.
  - Today its cells have no derivative sign and are not past the band, so it refuses.
  - PR 8533's decision 6 rejected reading such a piece by its sign for this reason.
- **Where that leaves the exactly level run.** It is not certified, because the question has no reading for it. That is a refusal to decide, the same standing B gives the faint parabola, and not a finding. It should refuse at once, naming the reading it lacks, and not by budget. The text already says so ("refused at once, naming the contact and the reading it lacks").

I have not verified the interior-bulge case in code; it follows from the formula. (likely)

## 3. PR 9619's dip reading

**Yes, my head sign brings back what PR 9619 rejected.** Its body, which Ev approved, lists two losing alternatives that mine restates:
- "No local minimum of d within the band. It lost because it changes the meaning: it refuses a dip from 0.6 to 0.4 bands inside a head, which the band cannot tell from contact."
- "A sign at the leave", which lost because it needs a third kind of reading and likely fails at a shallow leave over a curved face.

The body also says "Only values are read. No derivative and no order of contact is read", so that tangent ties, kinks in the distance and shallow leaves cost the head nothing. My reading would have cost all three. I did not read that body in round 0; I should have.

## 4. Is design text needed now?

**A clarifying sentence or two, no new rule.**
- No construction of the kernel's makes an exactly level run under the band after a decided leave. An import could.
- Such a body already refuses, and the only defect is that it refuses by budget. That is a build row, not text.
- The clarification earns its place because the question has been raised twice and Ev was told on PR 9753 that the hug is a hole. The `[ev]` PR should correct that.

## 5. Text

In `crates/topo/README.md`, "An unshared edge that meets what they share", after "its greatest distance is at most the band and ε.":

> A head has no greatest length, and how low it runs within the band is not asked: a flat wedge, a horn and an edge that rises faintly just over the face before it lifts are one case. That the edge does not meet the face there is the pair's proof; that it gets clear is its rest.

Beside "That the two curvatures are apart is tier 3's fact…":

> That fact is the side at the vertex. It says nothing of how high the edge stands further along.

Both are B's, with "levels off" changed to "rises faintly", since a level run is not certified. The coefficient sentence is unchanged.

**Rows:**
- the measured bend body, must certify;
- the exactly level run at 0.3 ε and 5 ε, must refuse naming the missing reading;
- the mid-face bulge, must refuse.

**Confidence:** withdrawing the head sign, sure; keeping the derivative, likely.

Designer A
