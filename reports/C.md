# Designer C — first report (2026-12-12 20:09Z), verbatim

## For Ev

**Recommendation.** Treat the three rows as one rule that is missing, one region reading that is too coarse, and one sentence of `[topology.tiers]` that is yours to extend. Only the last needs you. None of this was run; it is read from the rows, the code and the clause.

**Terms.**
- *Corner read from one edge*: a face's part of a cell is presented as the cell cut to the face's side of one boundary edge's curve, continued past the vertex. This is sound only if the corner's other edge lies on that side.
- *Straight corner*: the two edges leave the vertex along opposite rays (line running on into a tangent arc).
- *Horn*: the two edges leave along the same ray, with the face as the sliver between them.
- *Tie*: tier 3's kept fact that two edges leave a vertex along one ray and curve apart.
- *Order of contact, bend, dip*: as in `[topology.tiers]` — the sign of the second derivative, and the conceded depth within ε.

**Premise check: the rows are not three stages needing three readings.**
1. **The gap is one decision read at the wrong order.** Whether the other edge lies on the read edge's face side is decided at first order (`leaves_line`). At a tangent joint that rate is zero at the vertex, so it never decides. The one exception is a lens, read at second order from both ends off tier 3's ties (`lens_leaves`). A straight corner therefore falls back to the "two edges as one run" reading, and a horn to nothing. (sure, from the code)
2. **Row 3's "no separator parts them" is a property of the fallback, not of the faces.** In its witnesses the partner plane contains the shared line's carrier. Read from the line, the corner leaves the partner's plane at 90° and has no point on that line past the vertex, so the partner's own surface separates the pair at first order. Neither candidate fix in the row is needed for those bodies. (likely; not run)
3. **Your clause already prescribes this, and a unit for it exists.** PR 8624 says a straight corner is read from the one edge where the other bends to the face's side with its dip within ε, and otherwise as one run. EMBED's unit `a-straight-angle-corner-of-one-face-is-read-one-order-up` is dispatched but not on main, and the brief does not mention it. (sure)
4. **PR 8142's measurement does not cover these bodies.** It dropped the plane horn reader after measuring horns between two arcs. A horn between a line and an arc, across its shared line, is unread. (sure, per the row's trace)

**The answer, as final states.**

**A. One rule: "the other edge is on the read edge's face side" is decided at its order of contact.** Dispatchable; no text changes.
- First order where the rate at the vertex is one sign, as today.
- Second order where it holds zero:
  - at a straight corner, the bend's sign and the dip, with no tier 3 fact (your "proof's tangency");
  - at a horn, the side comes from tier 3's tie, already kept (your "body's tangency", third listed place);
  - the lens becomes the case with a tie at both ends, no longer a reader of its own.
- Makes true: every tangent line–arc vertex of a plane face has a presentation, on both paths.
  - A horn whose line is shared has a piece along that line for the partner's surface to sign.
  - At a horn's tip shared alone, the piece is a side through the vertex, which the existing tied-vertex arm takes.
  - Row 3's shape with a shared line is expected to certify at first order.
- Leaves open: a straight corner at a vertex shared alone against a tangent cylinder (8 asks). It will be presented; whether anything then parts it is unknown. See C.
- Reversible: yes, it is one decision function.

**B. A plane cell's part is the meet of the face sides of the edges it holds.** Dispatchable.
- Where the two faces share nothing in reach, the engine asks distance between each face's part of its cell, and for a plane face that part is borrowed from a single-edge presentation.
- In row 1's witness the cell's top side already is the line, so cutting to the line's side removes nothing. The 1.5e-6 gap to the partner appears only when the part is also cut to the arc's face side.
- Final state: at a convex corner (0 to π inclusive, decided by A's rule) the part is the meet of each edge's cut, the arc's cut taken over sub-ranges so it tightens with the cell. Built as the general rule for any two edges, not a line–arc case.
- Limit: by distance alone this clears only cells farther than about √(2·band/κ) from the vertex (6e-5 m here, against 1e-3 m cells at the floor). Nearer than that the sign certificate has to carry it, as your "three distances" text says. (likely)

**C. Yours: an edge leaving a vertex tangent into another face's corner.** This is the general shape behind row 3.
- The clause defines the body's tangency as "two cells leave what they share along one tangent ray", then lists three places. All three pair an edge with an edge. It omits an edge whose ray lies inside another face's corner, in that face's tangent plane.
- Tier 3's module doc says in terms that this is not read. If the edge bends the wrong way the faces cross, so it is a validity fact, not the proof's choice.
- Provenance: you asked for the principle on PR 8624; the three-place list is agent text you approved with "sounds good!".
- **C1 (I lean here, likely):** add it as the fourth place and extend item 3's tied vertex to cover it. Tier 3 decides the edge's bend off the other face, keeps the side, and refuses in band.
  - Pro: one validity fact decided once; a wrong-way bend is a definite finding; the refusal names the contact with its curvature recourse; "legal only where jet-determinate" holds uniformly.
  - Con: tier 3 must decide that a ray lies inside a corner, including reflex and pinched ones. Where a shared edge ends at the vertex, the fact coincides with the straight corner's own bend, so the question must take it from the fact and not decide it again.
- **C2:** add the fourth place but keep no fact; the question reads bend and dip itself.
  - Pro: smaller.
  - Con: a crossing ends as "uncertified", not as a finding, and it is the only body's tangency with no tier 3 fact.
- **C3:** leave the text. Then a straight corner whose continued edge lies in another face is called "valid whichever way it bends", which is false there, and an in-band one refuses with the wrong message.
- Reversible: C2 to C1 later is additive. C1 to C2 deletes a fact kind.
- Need: not required for the measured shared-line witnesses (A covers them). It is the candidate reading for the 8 vertex-alone asks, and it sets what a failure means everywhere.

**Worked example (row 3, ask 159).**
- Face A is `z = 0`, bounded by the line `y = 1` up to `(0.8, 1)` and then the fillet arc. Face B is `y = 1` and continues past that vertex.
- Today A is read as one run, line plus arc. B's plane touches that run tangentially at the vertex, the rate holds zero, and the pair splits to the floor.
- Under A the arc's bend is toward A (κ = 5, sign decided) and the dip is about 1e-33 m. So A is the cell cut to `y ≤ 1`, with points on `y = 1` only along the shared line. B's plane signs it at 90°: certified.

**Confidence.** One rule plus one region reading: likely. A closes row 3's shared-line witnesses: likely. C1 over C2: likely, and close. Vertex-alone straight corner after A: unsure.

## For the orchestrator

**Errors or omissions in the brief.**
- It omits EMBED's in-flight work on this ground:
  - unit `a-straight-angle-corner-of-one-face-is-read-one-order-up` (branches `embed/corner-order-up` and `embed/straight-corner`; PR 7338 closed unmerged; no open PR found);
  - the shared depth function `topo::order_two::depth_within` on `embed/order-two-depth`;
  - PR 8634 (sign and depth, deletes the levers), stacked on 8537 and 8408.
- None of these is on main: `order_two` and `second_rate_box` do not appear under `crates/topo/src`.
- Decide ownership before dispatching A. Its straight-corner half is that unit. I did not read its branch, so I do not know whether it covers a plane's line into arc (the row names `Harmonic`, `IsoLine`, `IsoArc`) or all three leaving readers.
- "The same vertex at different stages" holds for rows 1 and 3. Row 2's forms 1 and 2 are a different vertex kind (a horn, tie kept) from form 3 and row 3 (straight, no tie).

**Dispatch notes.**
- A, horn half: generalise `lens_leaves` from "tie at both ends" to "tie at each end in reach", feeding `present_plane_corner` and `present_line_corner`. Write it in the sign-and-dip form, not as another reader of the tie's arm that PR 8634 would then delete; that means stacking on, or coordinating with, the contact-depth lane.
- A, expected exits after it lands (all predictions):
  - Form 1: the carrier arm signs the horn's `Zero::Side` piece.
  - Form 2: `tied_apart` receives a `Zero::Through` or `Zero::Point` piece.
  - Row 3: the carrier arm with the partner as separator. Check that `held_to_turns` reads the convex crease for a `corner: true` side piece.
  - Re-measure all 36 + 44 asks. Leave row 3 open until measured, and re-title it if A closes it, since its premise would then be wrong.
- B: `plane_part_corners` calls `present_plane` with no shared cell, and `face_side_of` cuts only a curve read alone, by its hull over all columns, which at a tangent vertex reaches the line. Even after A, the half-plane part does not move row 1's witness; the row's second candidate fix ("clipped to the line's side") is insufficient on its own numbers.
- C goes as an `[ev]` PR editing the list in `[topology.tiers]` and item 3. It does not block A or B. If Ev picks C1, `tied_vertex.rs`'s "What is not read" paragraph and `a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair` bullet 2 are its unit; `geom_brep::enters_material_order2` is the edge-against-surface reading.
- PR 8781 ("a line edge tied along part of a planar face's interior") is an edge–face tie at the gate, by its title only. I did not read it; check it for overlap with C1.

**Not checked.**
- Nothing was built or run. Every "certifies after A" is from reading `first_order`, `sign_on` and `present_plane_corner`.
- The witnesses' geometry is taken from the rows, not re-derived. In particular, I did not establish form 3's cylinder corner or why no tie is kept there.
- The √(2·band/κ) limit in B assumes the "near" test clears a partner cell of the vertex at about the band. If the certificate at the vertex only succeeds on cells smaller than about 6e-5 m, cells beside it cannot clear by distance and row 1 comes back as `Budget(Depth)`. Whether PR 8408's "rest of an edge" ask covers that stretch I did not read.
- Provenance of the three-place list is from PR 8624's body and Ev's comments. The checkout is shallow, so `git log -S` shows only a graft.

**Off the question.**
- `plane_part_corners` borrows a zero-bearing presentation to stand for a region. Together with roughly 80 EMBEDCORNER rows of the form "a cell holding X is read by no presentation", that is evidence the plane reading wants one general form: per-edge face-side cuts, met at convex corners and joined at reflex ones, with the zero as an annotation. `Pair`, `Sectors`, the corner and lens readers would be cases of it. I did not size this; `a-plane-faces-pieces-have-two-spellings-and-an-edges-traversal-two-sources` is the nearest row. Worth a designer pass of its own before more per-shape readers land.
- Main still multiplies rates by lengths in `first_order` (`parts(.., extent, ..)`), `tied_parted` and `lens_leaves`, against the clause's "no rate in it is multiplied by a length". That is covered by the unmerged 8537/8634 stack; no new row.
