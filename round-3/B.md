(Designer B, reach-lengths fork, round 3) I read `round-2/A.md` and `A-note.md` whole, ran the measurement, and decided each point on the final state. I return to the box-centre anchor and move to A's order.

**1. The anchor: the carrier's point nearest the box's centre. (`likely`)**
- **The measurement.** A face 2 cm across within 20 m of a box corner, its plane read as `n·(p − o)` at `f64` against `Interval`, 40,000 draws, at the least ε (1.37e-12 m). Scratch test in geom-core, removed after the run.

  | anchor | worst enclosure width | mean |
  |---|---|---|
  | point nearest the box's centre (lever about 1,700 m) | 9.1e-13 m, 0.66 ε | 0.22 ε |
  | a point of the piece | 8.7e-18 m | 2.5e-18 m |

- **So my round-2 cost is real but small, and I overstated it.** The worst enclosure is under ε, so a true coincidence still decides under the box-centre anchor. What moves is a reading whose truth sits within about 0.2 to 0.7 ε of a band edge. The stored vertices at that corner are themselves quantised at about 0.08 ε. At the default ε the cost is a thousandth of ε. It is 7% of the headroom at the least ε, inside the floor by construction.
- **Does any reader rely on equal stored numbers? Yes, as a shortcut.** `chart_region` (`fa.record().surface == fb.record().surface`), `edge_wedge` (`sides.plus.surface == sides.minus.surface`), `splitting::finish` and `census` compare stored carriers bitwise. They are served by any anchor fixed once at mint and inherited by cut pieces. A per-piece anchor re-derived when a face is cut would break them. (`sure` of the sites, `likely` of the reading; I did not trace each)
- **What decides it in the final state.** The box-centre anchor is a function of the carrier alone, so it can live in the carrier's constructor. Then a far-anchored plane, line or cylinder axis cannot be built, no mint site has to supply a piece, and no list of mints (import, sketch planes, the Boolean's carriers) is kept in step by hand. A per-piece anchor needs every mint to know its piece and leaves the door as the check on a forgotten one.
- **The read-time slide stays.** `[geom-brep.face-anchored.datum]` shortens the lever for the coincidence verdict where the tree chose to. That is where the corner cost is already paid for.
- **Not checked:** whether a caller relies on `frame.origin()` being the point it passed (a sketch's origin). If one does, the sketch keeps its own datum beside the carrier.

**2. Naturalness at the default ε: A is right; I overstated it in round 2. (`likely`)**
- **Which is right, for which data.** Precision alone does not tilt a wall. A coordinate typed, converted from inches or rounded to float32 gives the same number at both ends, so the wall stays exactly parallel. The window (10 to 200 nm at r·L = 0.5 m²) needs ends computed differently at low precision: a profile rotated, placed or fitted in float32 or at 6 to 8 digits.
- **Is the transformed case ordinary?** Not here, today.
  - A profile transformed in `f64` lands about 1e-16 off, far under ε, and is a cylinder.
  - An imported STEP carries its surface as CYLINDRICAL_SURFACE or CONICAL_SURFACE by type. Float32 noise in its points does not make a cone.
  - So the class arrives only when a caller hands the API a revolve profile whose numbers went through a low-precision transform. That is possible, not likely.
- **For Ev, as information:** "At the default tolerance the reach refuses a revolve wall 10 to 200 nm off parallel, which arises only from a profile transformed at float32 or 6-to-8-digit precision, and a curved arc whose radius passes 2,530 km. Each refusal names the tolerance that admits the body, and the cone and arc units lift them."

**3. The order: the door lands with the floor. Not a blocking question for Ev. (`likely`)**
- My only reason for landing the door last was question 2. With that withdrawn, a door-less interim buys nothing but a README sentence that overclaims.
- Under Ev's standing word the classes are not geometry "someone is likely to write naturally", so the two sentences above go in PR 9580's body as information.
- Order: the floor with the door, the refusal naming the admitting ε; then the anchor unit; then the cone unit; then the arc. The kink and frustum rows are pinned to their refusal, so the cone unit turns them back.

**4. Ratified text: "holding is the rule" re-words for N1 and N2, and is a decision for N3. (`likely`)**
- **N1 and N2.** With a derived anchor and the cone in STEP's form, these carriers pass the bullet's main test and never touch the exception. Nothing Ev approved changes. "An apex" leaves the parenthesis with the cone unit, as a re-wording.
- **N3, the circle.** No sentence changes: the Re-posing bullet already says a conic whose construction's centre runs off holds the arc, and the Stored-lengths exception already admits it. But building it reverses the stance in the body Ev approved ("kept as the exception … until a model needs it"), and question 2 no longer supplies the model. So it is a decision of scope, Ev's, asked when the arc unit is proposed and not before the floor lands:
  - "Hold a circle about a point of its arc wherever its construction's centre can run off, as the ellipse is held, so that near-flat arcs build and only a pair closed form through the far centre refuses? Yes: the arc unit follows the cone unit. No: such arcs stay refused at the door, with the admitting tolerance named, and Re-posing's sentence is narrowed from 'a conic' to 'an ellipse'."
- **N3, the surfaces.** Holding a sphere, cylinder or torus is new text. If Ev answers yes above, the sentence I would add to Re-posing after "holds the arc" is: "A surface made from a held arc is held about the same point."

**What differs from A now.** Nothing on points 1 to 3. On point 4, A treats the N3 choice as settling both bullets; I agree and add only that it need not be asked until the arc unit is proposed.
