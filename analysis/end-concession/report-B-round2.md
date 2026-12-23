# End-concession fork, round 2: designer B

Terms as in `report-B.md`. **Adverse**: against the crease's sign. **Closing place**: where the sine (or the arm) is exactly zero. **R**: the narrower face's run across the edge. **Tilt meter**: sin θ·min(R, 1/|κ_rel|), what PR 9727 question 2 holds a tangency's parallelism against. Tree: origin/main `8b51c74bbbb`; the end reading is unchanged since round 1.

## Position

**I hold the distance rule, corrected in its meter.** An end is conceded when the faces lean against the crease's sign there by no more than ε. A lean on the crease's own side concedes nothing. The correction: the adverse lean is read in the **tilt meter**, not in PR 9727's new crease meter.

**If Ev wants the sign exact at every point, take a one-sided place rule, not A's.** Only an *adverse* stretch would have to end within ε of the vertex. A's rule also refuses edges whose sign is exact everywhere.

## 1. What moved me, and what did not

**Moved:**
- **The wrong-signed stretch.** Round 1 never said that an adverse end value leaves one: 0.9 mm in A's witness, up to about 1/K of the end piece in general. That is the real choice and Ev must see it. A found it; I did not.
- **PR 9727.** Round 1's thresholds are in the retiring meter. On a cone the parting becomes t·sin²θ·tan α/2, still a pure number times t, so "any length bound is a fixed angle" survives. The numbers change: 90° at α = 0.5 stays in band for 3.7ε (was 2.1ε), θ = 1e-3 for 3.7 mm (was 2.1 µm).
- **Test the sine and the arm apart, not the combined parting.** Under 9727 the parting is quadratic in θ, so "adverse parting ≤ ε" would allow θ up to √(2|κ_rel|ε). At κ = 50 /m that is 3e-4 rad, about 3 µm of wrong sign on a centimetre-scale mitre, which no tilt within ε explains. My rule read in that meter would be wrong.

**Not moved:**
- **"The closing place must lie within ε of the vertex."** The geometry does not fix that place to ε (section 2).
- **"A move within the band puts a turn inside such an edge."** True, and equally true of the edges A accepts.
- **"C7's words already say it."** "As a distance within ε of the vertex" is agent-written (`2db3fbdbd9`). We read it two ways, so it decides nothing.
- **"A cut at an in-band dip makes two creases of an edge refused whole."** A cut at an exact zero does too, under A's own rule. The vertex is the recorded meeting that an interior dip lacks.

A's premise 1 answers my silence, not my argument. My restriction argument is not answered: A lists (0, 1) crease and (1e-3, 1) mixed as a cost. PR 9727 makes that cost large. At θ = 1e-3, α = 0.5 the margin is short of Kε for the first 37 mm, so A's rule refuses every such ruling cut anywhere from ε to 37 mm from the apex, while the uncut one passes.

## 2. What "a crease, correct to within ε" claims

**That the faces are nowhere more than ε apart on the wrong side.**

**Ev's own words:**
- PR 5737: "tolerance.epsilon should meter an angle in whatever way is required to make all geometry correct to within epsilon".
- PR 9727: both answers "seem to follow directly from 'geometry has to be correct to within epsilon'", and specific means "were made into rules when they shouldn't have been".
- PR 4335: "i think i only care about the minimum (signed?) distance being definite", and a concern to stay "consistent with not caring about distances < eps elsewhere".

All three speak of distances. **Ev has not ruled on a wrong-signed stretch**, so this is an inference, and it is why a question is needed.

**What Ev approved, for it.** PR 9727 question 2, which Ev answered yes, gives this reason (agent-written, in the PR's body; `[tolerance.epsilon]` holds only its result, "1/κ_rel, capped by the narrower face's run"): a description should place its curve within ε of what it describes, "and no more precisely than the geometry fixes that place". The place where normals are parallel is fixed only to ε·max(1, 1/(|κ_rel|·R)). Its approved case has θ = 15ε at radius 1 m: the stored curve is 15ε from the exact tangency and *passes*, because a tilt within ε moves it that far. A's test is the uncapped test that answer retired, applied along the edge instead of across it.

**Measured on A's witness** (40-digit arithmetic). Tilt one cylinder by 0.9e-9 rad. Its surface moves at most 0.9 nm at reach 1 and the shared curve 0.45 nm. The closing place moves 0.9 mm, exactly onto the start vertex. So a body within ε of the witness has a one-signed crease closing at its vertex. The same tilt the other way puts a 0.9 mm wrong-signed stretch into the edge A accepts. The edges starting 0.9 mm before, at, and 0.9 mm after the tangent point are one edge to within ε; A gives them three verdicts: mixed, crease, unread.

**The ratified text, against it.** `[topology.tiers]` reads a side as "a **sign**, read off its enclosure and held against no band". That is the best case for the exact claim. But the same passage concedes how far a piece crosses its separator, as a distance within ε, and the code follows the distance (section 3).

**What this costs in practice.** Imported surfaces are right only to about ε. At a mitre of slope 0.1, a 0.5ε surface error puts the closing place 5ε from the vertex. A refuses that valid import. Its evidence that real closings sit within 2e-14 m is from bodies this kernel built.

## 3. The four edges

Who reads the crease's sign (searched for `Convexity` in the kernel crates):
- **The embedding question** (`topo/src/injective.rs`, `held_to_turns`) refuses `TurnContradicted` where a side it proves disagrees with tier 3's turn. This is the consumer the answer turns on. It compares only a side whose rate already *parts past the band* at the narrower run (`parts`, asked first). An adverse lean of at most ε never gets there, so it cannot be contradicted. Read in the code, not run on the witness.
- **The blend** (`battery.rs`, `resolve_link`) picks the ball's side by it. `classify_arm` takes plane pairs and coaxial or ruled pairs on line or circle carriers, where the dihedral is constant; an ellipse refuses `SpineUnsupported`. No sign turn reaches it today.
- **The rim junction** (`rim_edges_convex`) reads circles only, for whether a direction lies outside the material. An adverse lean of ≤ ε errs by at most ε.

| edge | mine | A's | right, and why |
|---|---|---|---|
| cylinders 1e-6 rad apart, from 0.9 mm **before** the tangent point | crease | mixed | **Crease.** Adverse lean 0.9ε over R = 1. No consumer above errs by more than ε. The exact sign on the first 0.9 mm *is* wrong. |
| same, from 0.9 mm **after** | crease | unread | **Crease**, on either reading of the claim: the sign is exact at every point. A consumer gets nothing wrong. |
| θ = 1e-3 over (1e-6, 1) | crease | unread | **Crease** in both meters (greatest parting 2.7e-7 = 27 Kε under 9727). θ is constant, so no sign can turn; undoing it takes a 1e-3 rad tilt. Nothing wrong. |
| θ = 3.3e-7 over (1e-3, 1) | today's meter: crease; 9727's: tangency | today's: mixed; 9727's: tangency | **Tangency**, once 9727 is built: greatest parting 3e-14. Until then crease, by the same rule. The row stops being a witness, and round 1's "P3 becomes a crease" lapses with it. |

On rows 2 and 3 A's rule fails its own standard ("one sign at every point more than ε from a closing vertex"): both edges meet it and are refused.

**A future cost of row 1, to say plainly.** If blends ever take an ellipse spine, the two trimlines on that edge would cross at the tangent point, leaving a lens at most about r·0.9e-9 wide. The body would then have to refuse, or the op start its band at the crossing. That is a refusal, not a wrong body.

## 4. Recommendation

**The rule.** An edge is a crease of the sign its faces part by past the band, provided that toward each end they lean the other way by no more than ε. The length of the in-band stretch, and of the conceded adverse stretch, is read by nothing. A station in either refutes nothing, unless it is decided past the band with the other sign.

**C7's end sentence**, replacing "Where the sine reaches the band at an end … an end still undecided at order two is unread":

> Toward an end of the edge the faces may part by less than the band and the edge still be a crease: its class is the one they reach along it, and it is correct to within ε where they are nowhere more than ε apart on the other side. So at an end not decided past the band, the end is read one order down, as a side is read at its order of contact ([topology.tiers]): how far the faces lean there against the crease's sign is conceded within ε, and the first order not zero there is decided with the crease's sign. The place where they are exactly tangent is held to the vertex no more closely than a move within ε fixes it. How long they stay within the band is a level set and no decision reads it ([topology.census]); a station there refutes nothing. Today's means: the lean is sin θ at the lesser of the narrower face's run and 1/|κ_rel|, as a declared tangency's parallelism is read; orders one and two are read; an end undecided at order two is unread.

The next sentence should begin "Where the sine closes there, the faces close at that vertex: …", since at an apex they close neither flat nor folded. Interior in-band dips stay as they are.

**The one question for Ev:**

> *Two faces close toward tangency at an end of an edge. Is it right to call the edge a convex crease when they are nowhere more than ε apart on the concave side, even if that thin concave stretch is long (0.9 mm, for cylinders 1e-6 rad apart), as you agreed on PR 9727 that a tangency's place is held no more precisely than the geometry fixes it?*

- **On yes:** the rule above.
- **On no:** the crease's sign must hold exactly beyond ε of the vertex. Then only an adverse stretch longer than ε refuses; rows 2 and 3 are creases on either answer.

## Confidence

- Rows 2 and 3 are creases: **sure** on the sign, **likely** as the verdict. This is where A's rule is weakest.
- Row 1 is a crease: **likely**. The neighbouring body is computed. The choice of claim is Ev's.
- The tilt meter for the adverse lean: **likely**. Under today's code it is the existing arm.
- The embedding question is never contradicted by row 1: **likely**. Whether that body *passes* it is unknown: a cell on the in-band stretch cannot use the arm I read and needs another.
- **Not run:** my rule on A's cylinders (row 1 and 2 verdicts follow from the algebra of `report-B-prototype.diff`), and anything under 9727's meter, which is not built. Those figures are hand arithmetic; I re-derived A's 3.7 mm and 3e-15-scale cone numbers and agree.
- **For the implementer:** `R` comes from RESTFRONT's `check4-meter` unit. Build this after it, or on today's arm with the lever marked as a means.
