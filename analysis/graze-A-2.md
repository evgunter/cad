# Designer A — round two

## 1. What I now hold, and what moved me

I drop the window and my changes to C3 and to C5's "decides once". I now hold B's and C's means: the guard's loop-free stage is the one regularity sweep, run before the boundary pass, with a cell also set aside where the wall is off the partner's face. For the rim I hold B's form of the rule (section 2 says why). Three things moved me, each a fact and not a preference.

- **My reason for a sub-rectangle was wrong.** I wrote that around a hole the loop-free argument fails, so the reach had to be a rectangle. The sweep already requires every set-aside cell to join the rectangle's edge through set-aside cells, and that is exactly what makes holes sound. C's disc proof is correct and needs no window.
- **PR 5990.** I read the thread. The case put to Ev was a boundary graze that the loop test clears and the whole reading refuses, and Ev answered "oh yeah, certainly we can have checks which are better than another more time-intensive check's frontier". PR 6121's order (pass before sweep) undid that. Restoring it needs no change to C3; my window did.
- **The window costs things the set-aside sweep does not.** It gives the guard and the join two classifications of one pair, it re-cuts the surface (f64 knot insertion in my prototype), and its cut sides need their own exemption. My own addendum showed its cull was the expensive part (1.2–1.9 s against C's 0.2–0.5 s whole).

My measurements agree with theirs where they overlap: sixteen grazing pairs, all cleared; the hooked wall never cleared; the down-folded loop never cleared.

## 2. Attacks

I could not run B's or C's code, so these are arguments with the fixture named. The first is the one I would insist on.

**C's (b) has no patch condition, so one (b) cell can let a deep loop through.** C's disc proof says a loop inside both faces "enters no off-face cell". That is false for a (b) cell at the ε level: the wall there may stand up to ε inside the face's range (the row is decided Zero, so it can sit 0.9 ε below the end). A loop can run deep inside both faces through regular cells and pass through that sliver in a (b) cell. The extremum it encloses sits in an excluded cell, and that cell's join to the rectangle's edge can run out through the (b) cell, crossing the loop there. The stage then reads loop-free.
- Fixture: C's own "rises on part of the rim only" wall, z = v(0.3 − u), with the row set 0.9 ε below the face's end and a slope just large enough to be decided, so the sliver is wide in the chart. Put a loop of millimetre size in the u < 0.3 part with one stretch reaching into the sliver at u > 0.3. C's table has this wall declining with the row exactly at the end; the sub-ε offset is the untested case.
- What saves such a loop today is only that the stretch lies within ε of the partner's edge, so the edge sweep "records or refuses" it. That is premise S′ (an edge that comes near a face without meeting it), not S. `section_cert.rs` establishes S′ door by door and lists doors where it fails. Nobody has shown it for a rim edge against a spline face.
- B's rule closes this: an at-end cell is accepted only if its patch holds no regular cell inside the range, so the loop above makes the stage decline. I would put that condition on (b).

**C's (b) on a bound that is not the partner's own coordinate.** C's design text limits (b) to "a bound the partner face reaches along an edge at a decided slope"; C's prototype omits that check, and the wall 4 run offered bounds along x and y. For a direction along which the face's extreme is interior (a sphere's top, a torus's crown, a cylinder's side ruling), the face's points within ε of the bound form a patch about √(2Rε) across: 0.74 mm at R = 0.275, ε = 1e-6.
- Fixture: a sphere face containing its top; a wall whose side row lies in the tangent plane 0.9 ε below the top and which rises from it, dipping through the sphere in a loop under a millimetre wide. Without the edge condition, (b) clears a real loop interior to both faces.
- The condition holds by construction if the bound is a coordinate of the partner's own chart, as B has it (a cylinder's height): moving a face point along that coordinate stays on the carrier and leaves the face through an edge within ε. A support plane does not have that property. So I would state (b) on the partner's chart coordinate and keep arbitrary directions for (a) only, where any direction is sound.

**B's at-end rule.** I found no pose it clears wrongly. Its weak points are elsewhere.
- Its soundness ends at "the whole loop lies within ε of the face's edge". Such a loop can be ε tall and centimetres long along the rim. That is on the edge by D4, but it is the same lean on S′ as above, in its mildest form. It should be named as a premise.
- "The height is one linear function of the net" is true for a cylinder and a plane only. A sphere's latitude or a cone's height of a wall point is nonlinear and ill-conditioned near the axis. Nothing is built or measured there. A partner kind with no well-conditioned coordinate should get (a) alone, where the wall is simply off the face's cover.
- Step 3 (every side a non-strict cell touches must bound the wall's face) is not built, and B says the prototype is unsound without it. It replaces what the pass provided, so it is not optional.

**A sub-ε offset either way.** All three designs agree, and I measured mine. A row within ε of the end, above or below, is treated as at the end and the pair clears; the sliver excused is at most ε tall. Between ε and Kε nothing is excused and the pair declines to today's reading. Past Kε below, the wall really is inside the range and is read. The only thing that flips on ulps is measuring the row against the bound with a strict comparison (my "measured" variant refused at zero offset), which none of us proposes.

**The hooked wall.** Declines under B (12 s), C (`Enclosed`) and mine (loop found at 1e-9, escalated at 1e-6). No attack.

## 3. What the window does that a set-aside sweep cannot, and whether it is worth C3

One thing: it lets the whole reading run on a pair that needs it and also has a graze or tangency off the faces. B names this as a limit of the stage ("still refuses"). With the window, the off-face trouble is outside the domain, so the march can list what is on the faces.

It is not worth the change to C3. The cases are narrow: the stage must decline for a reason on both faces (a decided touch, a node, a loop the witness would place outside the wall's own trim), and the same pair must also graze off the faces. Every such pair is a refusal today and stays one; none is a wrong body. If it ever matters, the right means is not a window: the whole reading's exhaustiveness accounting can take the same set-aside cells as exclusions, which the PR 6121 designers already allowed ("a cull is an exclusion inside the exhaustiveness sweep, not part of the domain"). That keeps C3 as written.

## 4. Final text

**`crates/geom-brep/README.md`, C5.** Replace "The interior-loop guard's loop-free stage is that sweep's verdict outside the touches it decides:" (PR 6121, agent-written, approved as a whole) up to its colon with:

> The interior-loop guard's rule is about two faces, so its loop-free stage asks that sweep about the faces, not the surfaces: whether a closed loop of the section can lie inside both. It runs before the boundary pass and does not ask it, since where the section ends does not bear on whether a loop closes. It sets a cell aside where the wall there is off the partner's face, and a graze, touch or tangency of the surfaces there decides nothing for the guard. Currently a cell is off the face where the wall's height along some direction is decided past the face's cover; and, at an end of the face's range in a coordinate of the partner's own chart (a cylinder's height), where the wall over the cell is decided nowhere inside that range by more than the zero band, and no regular cell inside the range is joined to it through such cells. Every cell set aside joins the rectangle's edge through cells set aside, a cell at an end never serving as a join. The verdict is read outside the touches the sweep decides:

**Same clause.** Replace "The guard clears it where each of those sides bounds the face, and otherwise reads it whole." (PR 6150, agent-written) with:

> The guard asks its loop-free stage first, and clears the pair where that proves no loop and each side of the wall not off the partner's face bounds the wall's face. Otherwise it reads this classification, with its refusals, and the whole section behind it.

**`docs/DESIGN.md` [one-way.readings].** "C3's whole reading of a plane × spline section" becomes "the whole reading of a spline face's section with an implicit surface" (Ev's passage from PR 5990; this widens the example and restores the case Ev ruled on).

**Unchanged:** C3 "No face's trim sizes a domain"; C5 "decides its tangency and coincidence once … and every reader reads that verdict"; C3 "refuses a graze by name" (it is the value's refusal, and the value still makes it).

**Code docs to follow, not ratified:** `section_cert.rs` should name the premise the rim rule leans on, that an edge standing within ε of the other face is recorded or refused (S′) for a rim edge against a spline face, at its site, as the other S′ doors are.

## Confidence

- That the set-aside sweep is the right means over my window: sure.
- That (b) needs B's patch condition and the chart-coordinate form: likely. Both attacks are argued, not run; the two fixtures above would settle them on C's prototype.
- That S′ holds for a rim edge against a spline face: unsure, read only. It is the one premise all three answers share and none has tested.
