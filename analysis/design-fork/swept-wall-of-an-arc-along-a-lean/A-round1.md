# Fork 1, reconciliation round 1 (designer A)

**Summary: I move to B on 2, and to B on 1 with one condition that B has not met. On 3 I move from "leave it" to "ask it as its own question, leaning B's way". The condition on 1 is the only thing still open between us.**

## 1. What decides `Cylinder` against `EllipticCylinder`

**Did B answer my argument?** Partly. B and I already agree on the cell that mattered most to me: in band and definite both mint the elliptic kind, with no separation and no refusal. We differ only on the Zero cell.

**I move, on two things I checked.**
- *The pattern is ratified, and mine was not.* `[verdicts.consumers]` (DESIGN, "A lane choice picks a form ... Zero takes the closed form; in band and definite take the general lane") is B's three cells exactly. PR 9886's body names "a choice of form, such as cylinder or cone" as that clause's case, and Ev agreed there. So a surface kind picked on a Zero is an established lane choice. My "known by construction, never measured" rested on `[edges]`, which speaks of a selector's curve, not of a kind.
- *`a − b` is the quantity that conditions the stored frame.* The right-section form needs a principal direction, and its error grows as 1/(a − b). My scheme took that direction from `lean/‖lean‖` and so needed its own gate on the lean, a second decision B's does not need. I flagged this as `unsure` at boxed scalars; B's cut removes it.

**The condition (a fact from the tree, not answered by B).** In the Zero cell the wall is a `Cylinder` of radius `r` along the vector, and the profile's own circle in the cap plane stands off it by `r/cos θ − r ≈ a − b`, so by up to ε at the cell's edge. `extrude-arc-walls-are-ruled-in-n-not-w` measured what a rim that stands ε off its cylinder does today: at ε the build fails untyped (`Certification { Escalated { Surface2Residual } }`, `ResidualExceeded`), at ε/2 it builds. B's "never refuses in the sliver band" is therefore unproven at the upper edge of the Zero cell, and B lists at-rest behaviour as not checked. The clause itself requires that the closed form be "one certified statement the body has either way". So the design must say how the Zero cell certifies. Two ways, either acceptable to me:
- the rim in the Zero cell is the plane × cylinder section the tilt gives (an `Ellipse` with near-equal axes, which `Curve3::ellipse` admits, as B says), not the profile's circle, so nothing stands off anything; or
- the Zero cell is cut where the certificates hold with margin, and everything past it is the elliptic lane.
A test at `a − b` just under ε, on an obround (tangent line–arc struts are where the row's failures were), belongs in the unit.

**Two smaller points I keep.**
- The witness should not promise `a > b` as a decided margin. In band the elliptic kind is minted with `a − b` not shown positive, and an ellipse at a lean orders its axes by an eigen-solve. Hold two positive sizes on a frame; let no reader divide by `a − b`. B's merge row ("compare axis line, section and orientation") must compare the section as a quadratic form for the same reason.
- Per PR 9886, a coincidence proof that reads a Zero-chosen `Cylinder` rests on that Zero. B says so; I agree it must be carried as the revolve's is.

**Position now:** B's three cells, with the Zero cell's certification stated. `likely`.

## 2. A lean that reads Zero

**Did B answer my argument?** Yes. I spelled the lean zero because my arc mint divided by it. Under B's cut nothing divides by the lean: every wall is ruled in the normalised vector, which is well conditioned at every lean, and the arc wall's axis is that vector too. This is the P2 row's first option, and the mismatch it leaves is second order in the lean (`r·θ²/2`), where today's is first order.

**I move.** My version moved the top face by up to ε from the vector the person wrote, to serve a construction B does not need. B's keeps the vector exactly, deletes the obliquity gate and `ObliqueExtrusion`, and leaves one direction gate, the rise. The cap-rim `Smooth` arm stays reachable as today, so no test's ground moves. `sure`.

One consequence to state in the PR: with the gate gone, `Extrusion::Vector` at an in-plane part below ε mints a `Cylinder` whose axis is not the sketch normal. Every reader that assumes a wall's axis is `±n` must stop assuming it (the P2 row names the cap-rim reachability argument; B names `rim_refused`'s comment). That is right, and it is true at every lean once leaning builds.

## 3. The spheroid's sentence

**Did B answer my argument?** Not directly. Mine was that the spheroid's in-band refusal has a recourse ("write `arc_to`") and the lean's has none, so the two may differ. B's point is stronger than that: the lane-choice clause says such a choice "refuses only where its general lane is not yet written ... never a tolerance offer", and `revolve-wall-kind-escalates-in-band` already files the same in-band refusal at the revolve's line arm as a defect. A recourse does not make an in-band refusal right under that clause.

**I move part of the way.** The sentence ("radii differing past the band") was agent-written and approved whole on PR 7289, with no reason recorded for the refusal, and it now disagrees in spirit with `[verdicts.consumers]`. So it should be asked, as its own numbered question, and I lean B's wording ("no sphere lying within ε of it": Zero is a `Sphere`, in band and definite a `Spheroid`). `unsure`, for one reason neither of us checked: the profile's ellipse segment also refuses a near-round table ellipse at validate (`a-profile-segment-is-an-ellipse-arc`), so changing the surface sentence alone would leave the refusal one layer up. The question to Ev should cover both or neither.

I agree with B that this fork does not wait on it: if Ev keeps the spheroid's rule, the elliptic cylinder still takes the three cells.

## Checked this round

- `[verdicts.consumers]` text and PR 9886's body and Ev's comment: as B cites.
- `revolve-wall-kind-escalates-in-band`: exists, open, says what B says.
- `Curve3::ellipse` admitting near-equal axes: its doc comment says so (`crates/geom/src/curves.rs`).
- Not checked: PR 10328's census figures; whether the revolve's Zero-chosen cylinder already certifies with its far rim ε off (it is the nearest evidence for the condition under 1, and worth one probe when a build slot is free).
