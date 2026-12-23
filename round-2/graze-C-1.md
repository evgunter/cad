# Designer C: a carrier graze past a face's end

**Recommendation (likely).** The guard's rule is about two faces, so its first stage should be a proof about two faces. Run the existing regularity sweep over the wall's rectangle, and let it set a cell aside for a second reason: *the wall there is off the partner's face*. A closed loop inside both faces can't enter such a cell. If every cell left is regular, no such loop exists and the pair clears, whatever the surfaces do elsewhere. If not, today's reading runs unchanged, with all its refusals. The stage doesn't ask the boundary pass: where a section ends has no bearing on whether a closed loop exists. **With it, klein wall 4 (`subtract`) builds at ε = 1e-9** on a local merge of PRs 9891 and 9817. Without it, that merge refuses at the guard on 4v1 / 3v3.

Terms. **φ**: the partner's implicit form composed with the wall's chart. **Sweep**: `spline_implicit/sweep.rs`; it splits the wall's rectangle into cells that are *excluded* (φ off zero) or *regular* (φ's gradient off zero), and *joins* excluded cells to the rectangle's edge. **Cover**: the region a face can occupy (`topo::cover::face_cover`). **Bound**: a unit direction n and the cover's greatest height h along it. **Clear**: the guard finds no hidden loop.

## Corrections to the premise (measured)

1. **Removing the graze refusal alone does not clear klein.** With the boundary pass skipped, the sweep on 4v1 / 3v3 declines at the rim's crown corner (9.5 s, 5297 cells). The graze is the first of two obstacles; the tangency at the rim is the second.
2. **The wall is not tangent to the neck along the rim.** They meet at about 1.24° at the u = low end, falling to 0 only at the crown. The wall dips inside the cylinder by up to 0.22 mm and crosses back out near z = 3.04 to 3.05, so there is a real section arc past the face's end. The crown side lies in a plane tangent to the cylinder and touches it at two points: the rim's corner and the reported graze.
3. **"Slope margin exactly 0" is not a measurement.** `boundary.rs::graze` writes the constant 0.0.
4. **The wall is not a piece beside one rim.** It is one face round the whole loop, from z = 3 up to about 4.2 and down to 0.6, so no single plane separates it from the neck. Half of the 16 refusing pairs are at the rim z = 0.6.
5. **Wall 3 does not stop here, and 9891 alone does not reach here.** On 9891's branch, union and subtract both stop at `GermFrameUnsupported { Cone, Nurbs }`. Merged with 9817, subtract reaches this refusal, but union stops at `EdgeUndescribed` (edge 59v3, `ssi_tube_transversality_straddle` in band), with or without my change. That needs its own item.

## Final state

- `geom-brep` gets one door: *is this wall free of closed loops against this partner, outside the cells a caller's bounds set aside?* `topo` passes the bounds, read off the partner's cover. The section value, its domain and the join's reading don't change.
- A cell is **off the face** when, for some bound (n, h), either:
  - **(a)** the wall's height along n over the cell is decided above h; or
  - **(b)** the cell touches a side of the wall whose whole row is decided at or above h (Zero or Positive), *and* the wall's slope away from that side along n is decided positive over the cell. (b) applies only to a bound the partner face reaches along an edge at a decided slope, such as a cylinder face's end.
- (b) is what handles the shared rim. Beside it the *distance* past the end shrinks to nothing and can never be decided, but the *slope* does not. This follows Ev's preference in PR 9892: ask the well-posed question and trust its answer, with no margin added near the rim.
- Every excluded or off-face cell must join to the rectangle's edge through such cells. Each side of the wall that is not wholly off the partner's face must bound the wall's face (today's W1′ test).
- If the cells left over are all within the zero band of the partner, the stage does not clear: that is a coincidence, refused as today.
- Candidate directions come from the partner's edges and axis. For (a) any direction is sound, so a poor choice only makes the stage decline.

**Ratified text.** I would change three sentences.

1. `crates/geom-brep/README.md` C5: "The interior-loop guard's loop-free stage is that sweep's verdict outside the touches it decides: …". Agent-written, PR 6121; Ev approved the PR as a whole, "still unconfident about the design but see no issues". Replace up to the colon with:
   > The interior-loop guard's loop-free stage asks that sweep about the two faces, not the two surfaces: whether a closed loop can lie inside both. So it also sets aside the wall where it is off the partner's face, and a graze, touch or tangency of the surfaces there does not bear on it. Where the section ends does not bear on it either, so it does not ask the boundary pass. The verdict is read outside the touches the sweep decides:
2. The same clause: "The guard clears it where each of those sides bounds the face, and otherwise reads it whole." Agent-written, PR 6150. Replace with:
   > The guard asks its loop-free stage first, and clears the pair where that proves no loop and each side of the wall not off the partner's face bounds the wall's face. Otherwise it reads this classification, with its refusals, and the whole section behind it.
3. `docs/DESIGN.md` [one-way.readings]: "C3's whole reading of a plane × spline section" becomes "the whole reading of a spline face's section with an implicit surface". This only widens the example. Ev settled this passage in PR 5990, and **the case Ev ruled on there was a boundary graze that the loop-free test clears and the whole reading refuses**. PR 6150's review later put the boundary pass first, which undid that case. The change restores Ev's ruling.

C5's "decides its tangency and coincidence once" stays true: the new stage never says whether surfaces are tangent. C3's "No face's trim sizes a domain" (PR 6121) also holds: the bounds size no domain, and only the guard's fact reads them.

## Worked example 1: klein 4v1 / 3v3

The neck's face ends at z = 3 and the wall's first row is on that plane, so the row is decided Zero. The wall rises from it at a decided slope, so the rim cells are off the face by (b), the tangent corner included. Cells higher up, the graze at z = 3.053 included, are off by (a). The rest are regular or excluded. **Loop-free: 55 cells, 20 off the face, 0.2 to 0.5 s.** All 32 cylinder / loop-wall pairs, including the 16 that refuse today, read loop-free at ε = 1e-6, 1e-9 and 1e-12.

## Worked example 2: a real small loop just off a tangent rim

Partner: unit cylinder, face z ≤ 0. Wall: radius 1 + v²·((u−½)² + (v−v₀)² − r²), up to a scale factor. It is tangent to the cylinder along the whole rim v = 0 and has a real closed section loop round (½, v₀).

| wall's height z(u,v) | loop | result at all three ε |
|---|---|---|
| −v | on both faces; six cases, down to v₀ = .003, r = .001 | declines |
| −s·v, s = 1e-3, 1e-6, 1e-8 | on both faces | declines |
| 0.2v − v² (rises, then folds back) | v₀ = .3, on both faces | declines: `Enclosed` |
| 0.2v − v² | v₀ = .2, straddles the end | declines: `Enclosed` |
| v(0.3 − u) (rises on part of the rim only) | on both faces | declines |
| 0.2v − v² | v₀ = .05, past the end | loop-free |
| +v | past the end | loop-free, 1 cell |

The third row is the fixture to land: the wall rises off the rim, so cells are set aside there (36 in all), and the loop is still caught. In the first row the wall goes *down* from the rim, so nothing is off the face and the tangent rim itself makes the sweep decline.

## Why it is sound

Suppose a closed loop γ lies inside both faces. It enters no excluded or off-face cell, so it runs through regular cells only. γ bounds a disc in the wall's rectangle. A set-aside cell inside the disc would have to join to the rectangle's edge without crossing γ, which it can't. So the disc is all regular cells. But φ is 0 all round γ, so it has an extremum inside, where its gradient vanishes: a contradiction.

**Beside the rim.** In a (b) cell the wall is nowhere lower than its first row, so nowhere below the face's end by more than the zero band. Any part of γ there lies within the zero band of the partner face's edge, which D4 counts as on the edge, not inside the face. That step needs the face to reach the bound along an edge at a decided slope. Without it (a sphere's pole, a cylinder's side generator) a real loop about √(2Rε) wide could fit under the bound, hence the condition in (b).

**Contacts on the faces are not lost.** A tangency on both faces leaves cells neither regular nor off the face, so the stage declines and today's refusal stands. A graze on the wall's own side, on both faces, is an edge × face contact, which the guard's premise S already assigns to the edge sweep.

## What else changes

- **Clears, refused today, off the face:** spline × implicit pairs whose graze, touch or tangent rim is off the partner's face; and coincident surfaces whose faces meet only at a shared rim (synthetic: 1 cell).
- **Clears, refused today, on the face:** a side graze where the surfaces cross. The row `a_graze_is_refused_by_name` flips; it is the PR 5990 case.
- **Unchanged:** analytic pairs, spline × spline, the join's section reading and its refusals.

## Alternatives, and why each loses

1. **Locate the graze and ignore it if off a face.** Leaves the rim tangency (correction 1), and adds a rule per kind of contact.
2. **Run the sweep before the boundary pass, on the surfaces only.** Declines at the rim, as measured.
3. **Part the faces by a plane in the narrow phase.** No such plane exists for klein (correction 4).
4. **Ask for the section of a window cut to the faces.** Breaks C3's domain rule, gives the guard and the join different sections, and the cut sides can graze in their turn.
5. **Exempt pairs that share a rim.** Clears worked example 2. Unsound.
6. **Skip a margin around the rim.** Works around rounding, and a loop inside the margin is lost.
7. **Leave it.** Safe, but refuses valid parts and contradicts the PR 5990 ruling.

## What would prove me wrong

- A pose with a real loop on both faces that this stage calls loop-free.
- An edge × face contact at a side graze that the edge sweep neither records nor refuses. Then clearing on-face grazes is wrong, though clearing off-face ones is not.
- Common poses whose wall leaves the rim *tangent to the end plane* (z = v²). The slope is zero there, so they still refuse (measured), and this answer would cover less than it seems.

## Confidence

- **Sure, measured:** the corrections; klein's 32 cylinder pairs; wall 4's `subtract` returning a body; no fixture with a loop on both faces cleared.
- **Sure, by argument:** the disc proof. **Likely:** the beside-the-rim step. It is new and deserves an adversarial reviewer.
- **Measured on klein only:** its 16 cone and 16 torus pairs also read loop-free, at 1e-9. **Inferred:** spheres and planes. The loop fixtures all use a cylinder.
- **Read, not tested:** premise S covering a side graze; the provenance above.
- **Prototype gaps:** it omits the all-in-band check, the W1′ side test and (b)'s edge condition. The pair-level runs used only the cylinder's end planes, so they meet that condition; the wall 4 run also offered bounds along x and y.
- **Not run:** five loop fixtures at some ε, whose charts the kernel refuses to build there; the repository's tests with the change; wall 4 at other ε; any check of its body beyond `subtract`'s own.

Nothing is pushed or posted. The prototype is in my container if you want another pose run. I'm available for further rounds.
