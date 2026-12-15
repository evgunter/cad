# Designer 1 — a straight corner of two lines one only to a rounding
## For Ev

**Recommendation (likely): none of S1/S2; a fourth reading, S3 in its general form.** Keep the
two-line corner's two pieces whatever its angle, and give the off-edge piece (zero = the shared
vertex `V` alone) its own separator: a plane through `V` against the partner re-presented
against `{V}`, while the piece on the shared edge is parted against the partner's own
presentation. This is `notch_apart`'s rule (the torus notch, already on main), made general.
Nothing new is conceded, no angle is asked, and DESIGN is untouched. It is ours to decide.
Then the straight arm PR 9317 added (`present_plane`'s `straight`, `Zero::Past` from a plane)
has no work left and goes, which restores the contract "which side of straight a corner lies on
is never asked". Ev's call only if S1 were chosen: it changes DESIGN's certified-pair clause
("a distance, decided within ε where the proof concedes it **beside what the cells share**").
## For the orchestrator

### 1. Premise check (sure)
The row's diagnosis, "certifying it needs a reading of a corner straight to the band", is wrong
about where the problem is. The two pieces (`pieces`, a `Pair`) already cover the sector
exactly, convex, straight to a rounding or reflex. Nothing in the presentation is missing. What
is missing is a **separator for one piece pair**. In `first_order`, both piece loops are
all-or-nothing:
- `every_piece_pair(.., pieces_parted)` reads every pair against the shared cell. The off-edge
  piece `B` (cone of `m` and the unshared `e1`, `Zero::Point(V)`) under the plane through the
  shared line has a rate along `e1` of about θ ≈ 1e-16: unsigned.
- The one-shared-vertex arm reads every pair against `{V}`. The on-edge piece `A` and the
  partner's piece along the shared edge `s` share the ray `s`, so no plane through `V` parts them.
No path reads `A` against the shared cell **and** `B` against `{V}`. `notch_apart` does exactly
that mix, but only for `present_notch`. The witnesses are evidence of a separator rule that is
special-cased, not of a presentation that is missing. PR 9317's straight arm patched this in the
exact case by changing the presentation, which is why it depends on the pose (dyadic vs
non-dyadic offset, `one_line_as_values`).
### 2. The readings as final states
**S3, general (recommended).** Rule: where the pair shares an edge and a vertex `V`, and a piece
of one face has zero `Point(V)`, that piece is parted from **every piece of the partner presented
against `{V}`** (unposed, as `notch_apart` and the one-shared-vertex arm do), by
`planes_through(.., alone)`, which gives `wedges_apart` for Point/Point. Every other piece is
parted from every piece of the partner's own presentation (`pieces_parted`). The same applies
with the roles swapped.
- *Soundness at Interval* (from `notch_apart`'s argument, likely): the face's part of the cell is
  in ∪ its pieces, and each presentation of the partner holds the partner's part of the cell. So
  a coincidence lies in some (piece, partner-piece) pair, and that pair has been signed apart off
  its zero sets. Against `{V}` the zero sets meet only at `V` (`On` lists `V` alone, and a zero
  carrying an edge reads nothing, `On::holds`). `wedges_apart` only chooses; `sign_on` decides at
  the band. A poor normal costs a certificate, never a wrong one.
- *The reflex-a-rounding-past-straight hazard*: absent by construction. No half-plane is read;
  `B`'s cone runs to `e1` itself, so the sliver past straight is inside `B`. If a partner reaches
  into it, the cones `B` and the partner's piece share a ray to within a rounding. The hull of
  `{m, e1, −s, −e_p}` then holds the origin, and nothing parts them.
- *Where it fails, correctly*: a partner whose corner at `V` holds `e1`'s ray (a real contact off
  the shared cell). In a valid body that is impossible unless `e1` is shared too: an edge along
  the same ray from `V` coincides with `e1`.
- *General form*: one rule for the plane's two-line corner, the torus notch, and any future
  `Point(V)` piece beside a shared edge. `notch_apart` becomes an instance of it (its
  `present_notch` supplies the pieces).
**Retire the straight arm (likely; the same final state).** With S3, the exact straight corner
with one edge shared certifies as two pieces too, and the both-shared case is the chain plane
over two `Side` pieces. Then `straight`, the plane's `Zero::Past` source, `past_read`'s
"second source" paragraph and `shared_normal`'s straight note all go, and the verdict no longer
depends on whether the offset is dyadic. Keep the straight arm only if the re-measure (§4) finds
a pair it certifies that S3 does not. I found none in principle (sure that the coplanar flush and
wall-on-`s` partners part under the wedge; unsure about curved partners, not traced).
**S1, straight to the band (rejected, sure).** It reads the half-plane where the lines enclose one
line within the band, and concedes the strip between the line and `e1`. Its faults:
- It leaves unread a sliver beside an **unshared** edge, whose width grows with the cell's reach
  (θ·r): a rate times a length, which DESIGN's certified pair forbids ("No rate in it is multiplied
  by a length"). It is not beside what the cells share, so it needs a DESIGN change.
- `sign_on`'s own doc already refuses a banded `Past` side ("past_read's argument holds a side past
  a cell the separator vanishes on, not one it is only near").
- Hazard: a partner crossing only inside the sliver (depth ≤ band) is certified Embedded. Worse,
  the near-straight partner itself reads as a half-plane, so both read straight and the line plane
  parts an overlap. The crossing negative below goes red under it.
- It adds a second, angle-like decision of straightness, beside the stored-line one.
**S2, canonicalise upstream (rejected as the fix, sure).** It is feasible only where both carriers
descend from one edge (a split piece keeping its parent's line). The union-flush pair's
`26v1`/`34v1` come from different sources (a turn's `(3.06e-17, 0, 1±1e-16)` against an exact
`(0,0,1)`), and the non-dyadic offset rows have two independent origins. Making those one value
would be a band decision at the mint, which DESIGN's `[tolerance]` forbids as a second place.
A split piece keeping its parent's carrier may be worth having for its own sake (one source of
truth), but it does not close the class. Unchecked whether sweep/topo splits do that today.
### 3. What changes in certification
Nothing is conceded beyond what the one-shared-vertex arm and `notch_apart` already concede (the
touch, cover and sheet's overlap within few ulps; the conic-end vertex tolerance). No tolerance
changes. The module's "ε concessions" list is unchanged. Ours to decide; no `[ev]` PR is needed.
Ratified text: none touched. DESIGN's straight-angle paragraph ("It asks no angle") is better met.
(`git log -S` provenance: the certified-pair clause arrived through merges #8926/#9114; the clone
is shallow, so I did not trace it to Ev's own words. It matters only for S1.)
### 4. Callers whose behaviour changes (`crates/topo/src/injective.rs`, at `4ee47a1c`)
- `first_order` ~18300–18395 (piece loop and one-shared-vertex arm), `pieces_parted` 18461,
  `notch_apart` ~18492: the per-piece vertex rule; `notch_apart` folds into it. **EMBEDSMOOTH**
  (separators); `present_notch`'s side is EMBEDCHART's and is read, not changed.
- `planes_through` 19674 (the `([], [])` arm, `wedges_apart` 19579): unchanged, newly reached with
  a shared edge near. EMBEDSMOOTH.
- `present_plane`'s `straight` 7997–8094 and its doc 7271–7294: retired. **EMBEDCORNER**.
- `past_read` 17835 doc, `Zero` doc 2649–2740, `shared_normal` ~3430 note: the plane's Past
  source goes. EMBEDCHART (Zero/past) and EMBEDCORNER.
- `cusp` (`shared_normal` on a `Past` side): it sees a `Pair` again at straight corners, as it
  already does in the rounding poses. **EMBEDGATE** re-measures its 10 PR 9341 witnesses.
- Off-question, sibling (P2, no witness; file in EMBEDSMOOTH): the chain arm in `planes_through`
  ~19800 is admitted by `one_line` (directions as one value). So a **both-shared** chain turned off
  the axes falls to the two-line arm's `d × e`, which is zero to a rounding. Admit it by
  `line_alike` + `chained`, with the non-exact rims `Banded`. That is the existing concession
  beside a shared edge, so it is DESIGN-conformant.
### 5. Rows
Must hold:
- the keel `a_fate_corner_inside_an_edge_of_its_faces_division_builds`, turned about z;
- `union_flush_onto_edge_contact::a_pinch_line_in_a_face_flush_with_both_bricks_builds_in_every_op`;
- `…::every_tied_strut_witness_holds_with_its_vertex_pairs_reversed`;
- PR 9317's 10 built witnesses;
- `two_straight_faces_overlapping_across_both_rims_are_never_parted_in_any_pose` and
  `a_partner_overlapping_a_straight_face_across_one_rim_is_never_parted`. Their `!parted` asserts
  hold. Their reading assert becomes "a `Pair` in every pose", and `one_line_as_values` is deleted
  (if the arm is retired).
New:
- `a_straight_corner_sharing_one_edge_is_parted_in_every_pose`: `straight_posed` against a real
  corner partner (a coplanar quadrant below, and a wall on the shared rim), all 32 poses including
  `(0.1, 0.3, −0.7)`, plus the stored-direction leg `(3.06e-17, 0, 1±1e-16)` against `(0,0,1)`.
  Parted. It replaces `a_straight_corner_sharing_one_edge_is_parted_by_its_side_run_past`.
- **Crossing negative** `a_corner_a_rounding_past_straight_is_never_parted_from_a_partner_in_its_sliver`:
  - the face is `+x` round to `180°+δ`, rim `+x` shared;
  - the coplanar partner is `+x` clockwise to `180°+δ/2`, so it overlaps the sliver;
  - δ = 1e-7°, and δ at a rounding (rim directions `(−1, −2e-15, 0)` and `(−1, −1e-15, 0)`, and
    the non-dyadic pose);
  - asserts `!parted_either_way_at`;
  - control: the same face against a partner ending at `−170°`, which is parted.
- `an_off_edge_piece_is_parted_against_the_partner_at_its_vertex_alone` (unit, on the rule).
Mutants (each must red a named row):
- M1: drop the per-piece vertex rule → the 3 witnesses and the new parted row.
- M2: part the `Point(V)` piece against the partner's **shared-cell** presentation under the
  wedge (no re-presentation against `{V}`) → the crossing negative and
  `a_partner_overlapping_…_one_rim`.
- M3: the wedge's `On` lists the shared edge too → `a_partner_overlapping_…` (quadrant leg).
- M4 (S1 as a mutant): `straight` admitted by `line_alike` in place of `one_stored_line` → the
  crossing negative's rounding leg.
- M5: apply the rule to a piece whose zero is a `Side` → the crossing negative.
- The `gordan` `> 0.0` check decides nothing (`sign_on` decides), so mutating it is not a soundness
  mutant. Say so in the PR.
### 6. Cost
M. It splits:
- (a) the rule plus the rows, EMBEDSMOOTH, M;
- (b) retiring the straight arm, EMBEDCORNER, E, after (a) and a census re-measure on the gate
  merge (`embedchart/collinear-chain-measure-cusp`) showing that no Embedded moves;
- (c) the sibling chain-arm row, C/E.
### Not checked
I did not run the witnesses: they live only on the gate merge, and I did not build it. That the
partners at `9v1`/`8v1` are real corners whose cone avoids `e1` is inferred, not measured: PR
9317's exact poses certify via `past_read`, which would be unsound otherwise. The
one-shared-vertex arm's unposed re-presentation (`work/embedcorner/the-one-shared-vertex-arm-reads-no-posed-presentation`)
carries over to the rule. A posed pair may need that row first.
