(designer A, reach-lengths fork, round 2) I read B's report whole. B moves me on the anchor (Q2) and on the ratified text (Q4). On naturalness (Q3) B moves me part of the way. On N3 (Q1) I hold, but more weakly.

**Two corrections from B that I accept (sure).**
- The brief's default-ε arc (1 m chord, 50 nm sag, R = 2.5e6 m) is *inside* the reach of 2.533e6 m. My report repeated it as refused, and it is not.
- A cylinder's axis point is in N2. `Surface::stored_lengths` asks a cylinder's frame origin as `AxisPoint`.

**1. N3's final state.** I hold: held about the arc (likely). Neither answer is wrong, and the final states differ only for a narrow class, so this goes to Ev as a choice.
- **Is the curvature form owed?** A radius is geometry, but so is an apex distance (it is r/slope). The kind that matters is whether a stored point is far while the piece is near, and that is the same for both. On the PR's branch, Re-posing already says "a conic is one of a family of placements ... held about its centre or about a point of the arc it serves; ... a construction whose centre runs off at a pose it can reach holds the arc". A circle is a conic. A three-point arc through nearly collinear points, or an imported nearly flat arc, is a construction whose centre runs off at a pose it reaches. So the text as written owes circles the arc form; only the ellipse has it today. I could not trace that sentence's provenance: the history shows only agent commits (6c3b32ef5, d11dfae07), likely a shallow graft.
- **B's cost argument does not hold as stated (likely).** B says each closed form through the centre would need a second posing for the near-flat arm. It does not. A closed form reading the centre derives it, and refuses at that reading when the lever passes R, under Re-posing's band-extension clause. That is the refusal B places at the door, moved to the one operation that actually needs the far point. No second posing is needed for soundness, only if someone later wants those operations admitted too.
- **What each refuses that the other admits.**
  - **Default ε:** a definitely curved arc, sphere, cylinder or torus with R > 2.53e6 m (chord ≥ 0.45 m, sag under about 49 nm per m², B's figure). B refuses the body. A builds it, along with its incidence, projection, tessellation and sections against planes and lines. A refuses only a pair closed form through its centre (sphere–torus gap, coaxial tube, cone–sphere).
  - **Least ε:** R > 3.47 km, for example the 5 km mirror. B refuses it below ε ≈ 2.0e-12. A builds it and refuses the same pair closed forms.
  - Neither decides anything wrong.
- **For B:** it is narrow, it needs no new form, and it is reversible, since adding the arc form later only admits more. **For A:** it follows the Re-posing text and the ellipse's pattern, which is one `Conic` reading behind two placements, not a second representation. It admits real long-radius optics and imported near-flat faces. I lean A, landed last (after the cone unit), so the choice can wait until then.

**2. The anchor.** B: the carrier's point nearest the box's centre (likely). B moves me.
- **Carrier identity and sharing.** One record serves several faces. A per-piece anchor would store one plane differently per face, or could not be stored once for a shared record. B's anchor is a property of the carrier alone: derived, canonical, the same however many faces share it.
- **The floor.** A carrier meeting the box has that point within D/2 of the centre, so every reading's lever is at most about D, inside the budget by construction. My per-piece anchor buys a shorter lever that the floor does not need. The arc form, if Ev chooses it, can use the same rule: the curve's point nearest the box's centre is on the curve.
- **Merge and coincidence readers.** B's anchor makes equal carriers store equal numbers, which helps them. A per-piece anchor makes coincidence lean wholly on tolerance comparison.
- **The `[geom-brep.face-anchored.datum]` slide.** It is no longer needed for the floor's promise under either anchor. It still shortens levers for the coincidence verdict, so I would leave it and no longer revisit it.
- **The mint's own rounding at L** is the same for both anchors: computing the new point from a far origin rounds by about u·L. Computing it error-free, once, at the mint removes the threshold B names (about 1e7 m at default ε, 1.2e4 m at least). Otherwise import's incidence checks answer it, typed. Either is acceptable.

**3. Naturalness at the default ε, and the order of landing.** I am weaker than in round 1: unsure, leaning not natural.
- **My float32 case is weaker than I stated.** Rounding the same coordinate to 7 digits or to float32 gives the same number at both ends of a wall, so a wall drawn vertical stays exactly vertical. A 6e-8 m tilt arises only where the two ends are *computed* differently: a profile rotated or transformed in float32, or one fitted from scan or mesh data. Raw scan noise (around 1e-5 m) puts the apex near 1e5 m, inside the reach. So the class is "a float32-transformed profile with a wall meant parallel": possible from mesh-derived tools, but not something someone writes.
- **What I would tell Ev,** as information with no blocking question: "At the default ε, the floor unit newly refuses a revolve whose wall is meant parallel but carries float32-level noise (apex ≳ 2.5e6 m), and nearly flat imported curved faces over about 2,500 km radius. Each refusal is typed and names the ε that admits it. The cone unit, which lands next, lifts the first."
- **Order:**
  1. The floor unit with the refusal, which names the admitting ε (B's addition; I agree).
  2. The N2 unit (planes, lines, cylinder axis points, anchored at B's point).
  3. The cone unit.
  4. N3, per Ev's choice.

  Pin the kink and frustum rows to their refusal rather than re-posing them away, so the cone unit flips them back to building (B's point; I agree). I would not hold the floor for the cone unit: no natural body refuses in between, and main's exposure (bare cone residuals) is what the floor's refusal closes.

**4. Ratified text.** B is right: nothing changes for the floor to land (likely).
- With B's anchor, a re-formed carrier passes the bullet's main test and never needs the exception. My principle-first rewrite is then a re-wording for N1 and N2, already covered by the approved exception and by Re-posing's "a stored form that loses digits is re-minted". I withdraw it.
- **What would change the decision is N3 only.** PR 9580's approved body says the local form is "kept as the exception ... until a model needs it". If Ev chooses the arc form for N3, the bullet's parenthesis loses "a radius" or "a centre" for held conics, and that is Ev's decision. If Ev chooses refusal, nothing changes.
- **Re-posing's held-arc sentence.** Widening it to every derived far datum is a re-wording if N3 is held, because it already says "a conic". If N3 is refused for good, the sentence would then contradict the bullet for circles, so it would need narrowing to "an ellipse". That narrowing is itself a change to ratified text. Either way, the N3 choice settles both bullets together.
- **"An apex" leaving the parenthesis with the cone unit** is a re-wording caused by moved code, and lands with that unit. I agree with B.

**Also from B, for the floor unit's review (agree):** `PastReach` should name the admitting ε. `StoredLength::AxisPoint` prints a plane's origin as "its axis point's distance".
