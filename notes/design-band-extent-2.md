# Design: a torus band's v extent where the face wraps u (designer 2)

## For Ev

**Recommendation: F1, in its general form. Do not build F2.** (likely)
When a face wraps one periodic axis of a chart that is periodic on both
axes (a torus), read its extent on the other axis too, as one copy that
repeats every whole turn. Decide which side of its rims the face lies on
from each rim's *winding sign*, not from its lines. Keep `vacuous`'s
"covers the whole side" rule as it is.

**Premise check.** The brief's question for F1 is how to choose soundly
between the band and its complement, since both have the same hull. That
ambiguity exists, but only for a *seamless* band: two rims, each lifted
by itself on its own copy of v. A seamed band (its outer loop closes in
the chart, `Boundary::closes`) already has a hull on one sheet that holds
the face, by the same region invariant `Known` rests on. On a torus that
hull is thrown away today too (`within` is `None` on every periodic
axis). So both kinds lose v, and F1 should fix both.

The issue is not in `vacuous`. Its own doc says the rectangle is clipped
to the face's sheet so that "a cell reaching past the face's extent (a
window overhanging a rim by a rounding) is read by the rectangle the
face can be in, not by a strip no edge bounds". The bar's floor cell is
exactly that: it overhangs the band's rim `v = π/2` by `1.42e-13`. The
clip fails because no extent exists to clip to. F2 would be a second
mechanism doing the clip's job.

**F1, the final state.**
- *Fact.* Take a face on a torus-like chart with no singular set, whose
  boundary winds u once and v never. Lift it to the cylinder (u
  periodic, v unrolled). Each rim that winds u is then a closed curve
  that cuts the cylinder into a lower and an upper part. Each copy of
  the face lies between one copy of the lower rim L (face above it) and
  the next copy of the upper rim U (face below it). A connected face has
  exactly two such rims. Rings (holes) lie between them.
- *Side rule.* A rim's side is the sign of its u-winding (`Winding.deck.u`,
  an exact integer) times the face's sense (`Boundary::orientation`, a
  stored bit). The face lies left of each loop, the invariant the extent
  doc already cites (validate's check 6). Nothing is enclosed here, so
  the rule is sound at `Interval`. Lines do not decide the side; they
  check it. `lines_within` still reads every certified parallel's face
  side against the result, so a contradiction refuses `Structural`.
- *Copy.* With hulls `I_L = [a, b]` and `I_U`, each taken whole on its
  own lift (as `Boundary::loops` takes a winding loop), choose the copy
  of `I_U` that lies in the gap `(b, a + τ)` by more than `chart_slack`.
  That copy exists and is unique exactly when the two hulls are disjoint
  modulo a turn. The extent is then `[a, hi(I_U copy)]`. Proof that the
  face lies inside it: the region between L₀ and that copy of U is
  bounded, and its v extremes lie on L₀ or on the copy of U.
- *Not read (axis left free, as today):* rim hulls that overlap modulo a
  turn (wavy rims); an extent within a turn's rounding of a whole turn
  (a thin complement, `whole_turn`); a count of u-winding loops other
  than two on a seamless face; anything on a chart with a singular set.
  If both rims claim the same side, that contradicts the invariant, and
  it refuses `Structural`, as `lines_within` does.
- *Type.* `Extent::{Known, Wraps}` becomes one per-axis value:
  `Free | Within(lo, hi)` (axis not periodic) `| Copy(lo, hi)` (periodic,
  repeats by whole turns). `sheets` then runs its copy logic on every
  periodic axis that has a bound, so `Wraps`'s separate branch goes away.
  `Known` is the case where both axes are bounded. This is the general
  form; today's `Wraps` is the case where one axis is `Free`.
- *What changes elsewhere.* `sheets` feeds `present_chart_in` (stored
  branch) and `unplaced_line`, both EMBEDCHART's. A torus band's
  v-parallels are then placed on the band's copy instead of the cell's
  midpoint. A cell entirely within the complement band reads
  `Sheets::Missed`, so `Vacuous`, immediately. The rim hull and winding
  sign are new `Boundary` data. They are built in the boundary lift in
  `crates/topo/src/clearance.rs` (next to where `loops` is computed),
  which is EMBEDWALK's file: a small additive field, read only by
  `face_extent`. Poses are sphere-only (`posed_extent` takes a radius),
  so no posed path changes. `face_reach::face_extent`, read by
  `splitting/parallel_face.rs`, is a different function with the same
  name, and it is untouched.
- *Reversible:* yes. It adds a bound where today there is none.

**F2, the final state, and why not.** In its stated form F2 is unsound.
`a_touching_edge_is_not_run_on_past_a_reflex_corner` (injective unit
tests) would read `Vacuous` under it while the face may hold a sliver of
the cell two `few_ulps` wide. The precise premise that keeps F2 sound:
the part of the side left uncovered lies wholly beyond the far bound of
the partner line that the run-on stopped at, on that line's non-face
side. "Run-on" means the touching edge's reach extended past the vertex
it ends at. `run_on`'s direction guard is what reads convexity. That
premise can be decided from what `vacuous` has (`run_on`'s partner clip
and its side). The argument: the caller already proves the cell's
interior holds no boundary, so the cell is wholly in the face or wholly
out, and the covered part shows it is out. But F2 then states a second
reason for what the clip is meant to give, it reads only coordinate-line
corners, and no witness needs it once F1 lands. (likely)

**Measured (prototype, not for merging).** I clipped the band's v copy
in `sheets` behind an environment flag. All 10 bar witnesses (`T ∪ P`,
`T − P`, five poses) read `Embedded` at `Interval` at the default ε and
at 1e-6. At 1e-12 the mirrored `T ∪ P` and `T − P` still refuse, on
`Departure` across `15v1`. I did not trace them. They may belong to the
same class as the file's other mirrored 1e-12 pins (`mirrored_and_tight`).
That is unsure, and the cause has to be traced before those two pins
move. `T ∩ P` and `P − T` stay `Embedded` in every pose. (The rest of
the file's results are under "For the orchestrator".)

**Rows to add.** Every rule here has a reason, so each gets a
red-if-wrong row:
- the bar's 10 at all three ε, unpinned (or the two mirrored 1e-12
  re-pinned to their traced cause);
- *crossing negative 1:* the inner band (`v ∈ [π/2, 3π/2]`) of the same
  ring, with a cell in its hull's gap that holds face. It must present,
  not read `Missed`. This is red if the side is taken from the hull
  rather than the winding;
- *crossing negative 2:* a cell past the rim that does hold face (a
  lobe crossing the parallel) must not read `Vacuous`;
- *unit rows on `face_extent`:* a seamed band reads its outer hull on v;
  wavy rims whose hulls overlap leave v `Free`; a thin complement reads
  as a whole turn; rims that both claim one side refuse `Structural`;
- *mutants:* flip the winding sign; take the wrong copy of `I_U` (the
  one a turn lower); drop the slack test on the gap. Each must turn a
  row red.

**The notched 4 (EMBEDSMOOTH's joint-enclosure row).** F1 neither helps
nor hurts them. The half donut is revolved through half a turn, so its
faces do not wrap u: their extent is already `Known`, and their v is
already clipped. (sure) F2 does not help either: their gap is 3.5 ulps,
the joint-bridge scale that F2's premise has to exclude. (likely)

**Ratified text:** none is touched. Both readings are code docs in
`injective.rs`. No DESIGN or README clause states them; I grepped
`docs/DESIGN.md` and `crates/*/README.md`.

## For the orchestrator

- Prototype: an env-gated hack (`TMP_F1`) in `sheets` that decides the
  side from the parallels' face sides (measurement only, never pushed).
  Hack and test print were reverted locally. Test target is
  `sweep --test all`, not the file name.
- Regression run with the hack, default ε, the `a_reflex_corner`,
  `a_torus_wall_corner` and `germ_plane_torus*` tests: 36 pass. One
  fails, the bar's pin, which is expected: it now certifies. I lost the
  output for 6 of the 43 to a `head` cut, so they are unseen.
- The 1e-12 mirrored refusals are untraced. Run the measure branch's
  `TMP_B` floor trace with F1 in place before re-pinning them.
- Unverified: that `Boundary` can carry each rim's lift hull and winding
  without a second lift. `clearance.rs` lifts every loop already
  (`Lift::read` per loop; `winding()` is on the lift), so it should be
  cheap. Coordinate with EMBEDWALK on that file.
- The brief's "a band that touches both v-ends" read as "a thin
  complement" here; on a torus v has no ends. If something else was
  meant (a band with a v seam), that is the seamed case above, which
  `closes` covers.
