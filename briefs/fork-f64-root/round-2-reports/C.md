## For Ev

**Recommendation (likely), changed since my first report.** At `f64`, every crossing that places a root should take one root step, and all of it applies text you have already ratified:
1. **Pose first.** Compare the crossing's lever L/s with the run's rounding reach R before its root is read as a real number. This is "Float rounding"'s sentence from PR 6964.
2. **Steep (L/s within R):** PR 9147's bracket as built: two adjacent floats, read as real numbers. Its miss fits inside the room between ε and Kε.
3. **Shallow (L/s past R): place the root, do not refuse it.** Store it inside a bracket whose two ends are residual signs decided past the band, beyond Kε and on opposite sides. That bracket holds the model's root on the same premise as every other `f64` verdict. It is about 2Kε/s long, and it is the reach. The door admits only inside it, and readers decide every candidate over it or refuse, as already built.

I first proposed proving the shallow bracket at `Interval`. I have moved off that. An `Interval` read inside an `f64` run is new there; it is the question PR 9001 already puts to you. So it becomes a later, optional tightening of step 3, decided with PR 9001. The spline-face door is weaker precedent than I claimed: it uses `Interval` over parameter boxes because that is its method, not to cover `f64` rounding at a point.

**Terms.**
- **ε, K:** within ε is the same point; beyond Kε (K = 10) is apart.
- **s:** the crossing's sine.
- **L:** the size of the numbers the surface's distance is computed from. It is the carrier's farthest point from the world origin, plus the surface's stated origin's distance from the world origin, plus the surface's radii.
- **R = (K−1)ε / (16 u):** about 5 km at ε 1e-12 and 5,000 km at the default 1e-9.

**Why place rather than refuse.**
- Refusing the shallow side refuses bodies main builds. Main stores these crossings with its lever reach and reads a face's interior as `In`.
- Shallow means s below L/R. That is about 0.4 on a kilometre part at ε 1e-12, and about 4e-4 at the default ε.
- Readers already allow for a reach, so a placed root with an honest bracket answers wherever no feature lies inside it. Refusing throws those answers away.
- C5 already reports a stretch holding one meeting as that meeting.

**Worked example.** A 1 km cylinder and a crossing at s 1e-3, so L/s is about 2,000 km. A trim edge lies one ε from the stored point.
- **ε 1e-12 (shallow):** the bracket is about 2e-8 m long. The trim edge refuses, as on main. A trim edge 1e-6 m away is decided. PR 9147 alone reads `OnEdge` while the model's root is 56ε off.
- **ε 1e-9 (steep):** reads `OnEdge`, with the model's root 0.06 band off.

**Merging PR 9147 now (sequencing).**
- The run's tolerance cannot reach the composite's walk yet. Threading it is ruled (ONEROUND) but only half-built.
- So 9147 lands with the pose decided against the session box (1 km) in place of R. Every admitted run has R ≥ box, so this is sound; it only calls more crossings shallow.
- In the meantime, a part away from the world origin, or a kilometre part, has nearly every crossing shallow. Trim landings there refuse, as on main.
- Later, swapping the box for R, and any `Interval` or double-double tightening, only narrow reaches. Each step is additive.

**What newly refuses against main (told, per your PR 7140 condition).** A shallow crossing with a trim edge, span end or other root lying between main's reach (about ε/s) and this bracket (about 2Kε/s). Nothing reads wrong.

**What is yours.**
- **Two clarifying sentences** (they apply ratified text; they change no decision):
  1. "Float rounding", after the least turn's pole: "A root's place is such a quotient, its residual over its crossing's sine: a crossing is posed transversal at the rounding reach, on the lever of the numbers its residual is formed from over a lower bound on its sine, before its root is read as a real number; past it, the root is held in a bracket whose ends are residual signs decided past the band."
  2. DL5.2, after "the enclosure of the model's root its search proved": "At `f64` a sign change read as real numbers is that enclosure only where its crossing is posed transversal at the rounding reach."
- **Refuse or place on the shallow side:** yours only if the designers still split.
- **Later, with PR 9001:** whether an `Interval` or double-double read inside an `f64` run may tighten the shallow bracket.
- **The P3 wording row:** replaced, not ratified.

**Confidence.**
- The pose is owed: sure for the text.
- The band-decided bracket holds the root: likely. It rests on the open question of what the admission floor covers.
- Placing over refusing: likely.
- The box stand-in is sound: sure, since R ≥ box is the admission rule.

## For the orchestrator

1. **(a) B's bracket.** It is not the model's sign by the admission rule alone.
   - `closed` reads `implicit_residual(surface, net.eval(t))`: de Boor at degree p on world coordinates, then p − origin, a projection, and (|w|² − r²)/2r. That is the shape ONEROUND's pads lane found 1.24–2.8× over the floor at the box diagonal (`world-difference-chains-exceed-the-admission-floor-at-the-diagonal`; fork `what-the-admission-floor-covers`).
   - But every band verdict on that residual (the door's ON check, the pose, the steep bracket) rests on the same premise. The bracket adds none, and it inherits whatever that fork rules.
   - It must close on the residual, never on the torus's form, whose rounding is R⁴-scaled.
   - **(b)** is above.
   - **(c)** A refuses every crossing past R. Main answers those in a face's interior.
2. **L, one definition.**
   - **Value:** L = (far distance of the span's control hull from the world origin) + |surface's stated origin| + the surface's radii: r for a sphere or cylinder, R + r for a torus, nothing for a plane (its offset is compensated).
   - **Why each term:** `net.eval` runs de Boor on the stored world net, whose intermediates are convex combinations inside the hull; `axial_radial` subtracts the stated origin; and the squared form cancels at the radius.
   - **Read from above:** a cover's far distance from a point, rounded up, plus the stored origin and radii.
   - **s:** a lower bound across the bracket of |F′|/|C′|.
   - **Closed form:** the same rule applied to its formula's inputs after any datum re-posing (PR 9015: max(|q|, |d·foot|) + |w| + r). Its divisor (the lead, the discriminant's root) is s.
   - **The other two definitions:** B's radius alone undercounts a part away from the origin. A's "world coordinates" is the first two terms.
3. **What 9147 lands with.**
   - **Now:** the pose against the box, plus the band-decided shallow bracket.
   - **Later:** box → R when the threading lands; then `Interval` or double-double if Ev allows it on PR 9001.
   - A cannot be the interim: with the box for R it refuses nearly every crossing on a kilometre part, or on a part far from the origin.
4. **Plumbing.**
   - `Tol` is a witness that kernel `src` cannot mint (`Tol::witness` is gated to entry points and tests). The composite is reached only through `curve_face::cross`, and 12 of its 15 production callers hold no `Tol`. So R has to be threaded.
   - Do not wait on PR 9001. The threading is ruled, is its own commit, and does not depend on 9001's answer.
   - Cut it from `oneround/conic-distance-walk-wip` as a standalone unit: ONEROUND's, or SCALAR's on ONEROUND's ruling and its measure-first condition.
   - The box interim makes this a gain, not a fix, so ownership can follow capacity.
   - **PR 9160:** R read off a band is meaningless for an angular band, and a second home for ε. It should take the box or wait for the threading. It does not change my answer.
5. **Build notes.**
   - `Bracket` records which reading closed it, so `changes_sign` re-reads its ends the same way.
   - At `Interval` the side reading is the scalar's own.
   - A shallow bracket makes `decide_each` return `Stretch`, so `joined_on_face` refuses there. That is sound.
6. **Shared by all three answers, to measure before 9147 lands.** The walk's monotone verdict (`spline_composite_slope`) is read at `f64` on the form. If it can be misread past R (A's measurement 4), it owes its own pose.
7. **Measurements (not run).**
   - What box + B newly refuses against main at ε 1e-9 and 1e-12, for the PR 7140 report.
   - The band-decided bracket against the exact oracle on the brief's six fixtures.

