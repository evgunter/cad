# Round 3, designer B

**Recommendation (likely): keep the points as what the wall is, store a low-degree fit to it within ε, and store beside the fit the exact thing it stands for (the sections and the interpolation).** The kind exists: `Approx`, as for a spline's offset. Where a low-degree net is already the exact wall, store that net and no fit. This changes my round 2 position (one exact net at every number of sections).

**To Ev's question: yes, it is meaningful, and yes, it can be guaranteed.** The degree-4 form with weights in the average is about 0.3% of the chord away as one piece (0.006 on a chord of 2). Cut into pieces it does converge to the right wall. A polynomial fit gets there with fewer pieces and is much cheaper to read, so I would use that.

Terms. *Point wall*: `Σ L_k(v)·P_k(u)`. *Exact net*: the one NURBS that writes it, degree `2n+1` around the section for `n` differing arc angles (`2n` with no joint). *Piece*: one polynomial stretch of the wall around the section.

**What moved me: exactness does not scale, and a body we already build shows it** (sure).
- The tour's lily lofts its long leaf through 17 stations of narrow arcs, and each sepal through 13. Every station's angle differs (17 of 17 and 13 of 13, recomputed from the demo's numbers). Their exact nets have degree **34** and **26**. They build today at degree 2.
- The measure reader stops at degree 11. The edge certificate stops too, which none of us had said: its composite needs `3·(p+q+1) ≤ 56` (`compose/tensor.rs`, "Degree and size budget"), so `p ≤ 14` at `q = 3`. Wider binomials lift both limits, and leave a degree-34 quotient to read.
- So the exact net is not "5 or 10 times slower" on a tapered blade, horn or duct. It is out of reach.

## 1. What is stored, what is read, what is seen

| Stored | What is exact | Boolean speed | Verdict |
|---|---|---|---|
| **A. The exact net** | everything | falls with every new angle; stops as above | loses on the lily |
| **B. The exact net, plus a low-degree stand-in that readers use** (each reading widened by the stand-in's bound) | every claim is about the exact wall | as D | the best claims, but still stores degree 34, which a STEP file must then print |
| **C. Weights in the average, in more pieces** | every section, so the rims | each cell as dear as the exact net at 3 angles | Ev's form taken literally; loses to D on speed |
| **D. `Approx`: a polynomial fit, plus the sections as its description** | the description, at any `n` | near today's (section 3) | **recommended** |

With D:
- **Certified:** the fit is within the bound of the point wall, everywhere, by a polynomial statement and not by samples. It can be proved section by section: `P_k` less its fit has degree 9 over the arc's own weight, and the errors add through `|L_k(v)|`. No high degree is formed at any `n` (algebra; likely).
- **A strut** (the edge between two walls) stays exact. The fit takes each section's end points as they are, so both walls carry the same stored row, bit for bit.
- **A cap rim** stays the section's own circle. The wall's description holds that arc exactly, and DESIGN `[edges]` already says that where a face is a fit, the relation is read from what the face describes. The rim certificate needs that arm.
- **A coincidence** with another wall is read off the descriptions (same sections, same wall). Read off two fits, it would be known only to ε. Lofts that lie on a cylinder or cone normally have equal angles, and those keep an exact net.
- **An edge cut by a Boolean** lies on the fit. O2 already states the consequence: within `2ε/sin θ` of the described curve at crossing angle `θ`, and "nothing enforces that figure". I would fit to ε/10, so that the wall's share is small. It costs about a third more pieces.
- **Tier 3** derives the certificate again at the run's ε, as for offsets.
- **An offset** takes a NURBS as its base today. It must fit to the described wall, or carry the first bound into the second. This is real work.
- **STEP** refuses `Approx` today. It should print the fit and state the bound in the file, as the writer already does for spiric edges. Until then, a loft that exports today would stop exporting. **This has to land with the change.**
- **The author** sees no pieces: the fit's joints are smooth by its knots, so no cut and no extra wall. An edit rebuilds from the sections, and the document stores its recipe, not the fit. A run at another ε has a different net for the same wall.

**When a net is exact and low:** all corresponding arcs of one angle (degree 3 with joints, 2 without), or lines and polynomial splines. The choice is made on the sections. Unlike the switch I rejected in round 2, it moves the wall by at most the bound, so 100.001° against 100° shows an author nothing.

## 2. How many pieces

Numpy, chord 2 m, sections 1 m apart. Pieces around the whole wall, largest sampled distance (not a certified bound) at most ε. Pieces depend on the widest arc, hardly on the number of sections.

| ε | 60/170/110 | 90/200/120 | five angles | ten angles |
|---|---|---|---|---|
| polynomial, degree 5: 1e-6, 1e-9, 1e-12 | 6, 20, 62 | 9, 24, 72 | 8, 20, 62 | 9, 24, 72 |
| **polynomial, degree 7** | **4, 8, 18** | **6, 9, 21** | **4, 8, 18** | **6, 9, 21** |
| degree 7, fitted to ε/10 | 4, 10, 24 | 6, 12, 27 | 4, 10, 24 | 6, 12, 30 |
| weights in the average, degree 5 | 20, 110, 608 | 24, 129, 717 | 22, 122, 680 | 24, 132, 732 |
| weights in the average, degree 7 | 6, 16, 46 | 6, 18, 54 | 6, 16, 50 | 6, 18, 54 |

- Degree 3 needs 166 to 192 pieces at 1e-9. That is not a serious choice.
- On a 20 mm chord, degree 7 needs 2–3, 4–6 and 10–12 pieces.
- The lily's walls at ε/10 of 1e-6 and 1e-9, degree 7: the leaf 1–2 and 3–4, a sepal 1–2 and 2–3, against exact degrees 34 and 26.
- Along the loft nothing is fitted. The wall is already a polynomial there.
- These fits are only C¹ at piece joints. A marched curve may need more samples there; asking for C³ inside an arc would cost some pieces (not modelled).

## 3. Whose cost is it?

**Mostly the high-degree quotient's, and not the surface's** (likely; from reading the code and fitting four timings, no profile).

- The probe's rim times at degrees 3, 5, 7 and 11 (9.4, 14.0, 25.0, 50.9 s) fit `5.7 + 0.375·p²` seconds within 8%. The part that grows is the part that grows with the net's size, and it is 76% at three angles and 89% at five.
- The section search boxes the wall and its slopes over many small windows (`ssi/enclose.rs`, `NurbsBoxes`). Each slope is one quotient over the *squared* weight, degree `2p` by `2q`, formed once a cell and restricted to every window (`derivative.rs`, `first_raised`, `restrict`). At equal weights the same code reads the plain polynomial, at its own degree.

Coefficient steps to restrict both slopes to one window, `q = 2` (counted from the formulas):

| | today, degree 2 | exact 3 | exact 7 (3 angles) | exact 11 (5 angles) | polynomial fit 5 | polynomial fit 7 |
|---|---|---|---|---|---|---|
| as read now | 1400 | 2450 | 9450 | 20930 | 486 | **888** |
| if the reader used that the weight does not vary along the loft | – | 654 | 2810 | 6470 | – | – |

- **So a fit's window is cheaper than today's.** Against that, there are 4 to 5 times as many cells to form at 1e-9, and whole-wall passes (chart speed, mass, mesh) pay for each. My guess for the rim Boolean is 1 to 2 times today's (unsure).
- **The second row is worth having whatever is decided.** The exact net's weight depends on `u` alone, and the reader raises it along `v` for nothing. By the fit above, the rim Boolean would go from 25 to about 11 s at three angles, 51 to 20 s at five, and **9.4 to about 6.6 s at equal angles**. It is exact, local to one file, and helps every extruded rational wall.

## 4. How common is the slow case?

- **Not slow:** straight-sided lofts, polynomial splines, sweeps of one section, round tubes and cones (every arc one angle), rounded rectangles with 90° corners at any radius. These are most mechanical lofts. The ones with arcs gain one degree where an arc is wide enough to have joints.
- **Slow:** any arc whose angle changes. In mechanical parts that is a minority: a duct going from flat to round, a section with a crowned side that tapers.
- **In organic or fluid shapes it is the rule:** blades, horns, hulls, handles. They also have the most sections, so they are the worst case. In our own tour, four lofted bodies are of this kind (the leaf and three sepals), and the leaf is then unioned with the stem. The teapot's spout and the scaled section stack keep equal angles.
- So Ev's worry is right for a smaller set than "all lofts", and there it is worse than the PR says. (Judgement about ordinary parts; the tour is counted, and only in part.)

## 5. What I would put to Ev

**"The points decide the wall. We store it exactly where that is low-degree, and otherwise as a fit certified within ε that carries the exact definition beside it. Yes?"**

- *Yes* revises one ratified-looking line, C11: "A loft or a sweep defines its surface. The NURBS *is* the wall and approximates nothing". After it, the *sections* define the wall. I did not trace who agreed to C11.
- *No* means the exact net, with the cheaper reader. Lofts of about six or more angles then refuse by name, the lily's leaf among them.

Confidence: points decide the wall, **sure**. The exact net cannot be the only stored form, **sure**. A fit over a stand-in (D over B), **likely**. Degree 7 over 5, **unsure**, and only a means.

**Order of work:** the reader's uniform weight first; then the described kind with its certificate, the rim arm and STEP together; then switch the loft.

**What would overturn it, on the same bodies at ε 1e-9:**
1. The rim Boolean on 60/170/110 with the degree-7 fit takes longer than on the exact net with the uniform-weight reader. Then store the exact net at low `n`, and the fit only beyond, since the two differ by at most the bound.
2. Tier 3 or the embedding certificate refuses a fitted wall that it passes when exact, at 1e-12 above all.
3. The lily's union of leaf and stem (its "wall 8") refuses or slows with a fit. It is the test I would run first, since the exact net cannot run it at all.
