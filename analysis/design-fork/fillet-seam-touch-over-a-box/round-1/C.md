## For Ev

**Recommendation (likely).** When a box is being certified, the touch should carry a symbolic identity, as limb 2 already does. That identity is the sum of squares of the two residuals limb 2 forms for the same edge: the carrier's own description put into each surface's implicit equation, with the carrier's parameter left free. If that sum reduces to zero, the carrier lies on both surfaces at every member of the box, so the separation is zero at every member, and the touch reads `Zero` at any box width. Everything else is read numerically, as today. In the final code, one function forms the carrier-on-surface identity for each (carrier, surface) pair, and limb 2 and the touch both take theirs from it. The door that attaches such an identity to a margin gets two callers instead of one. The rule each caller must meet becomes "the identity reducing to zero implies the margin's real value is zero at every member". A probe confirms this works (below).

Terms used:
- **Tangent edge** (`TangentIntersection`): an edge along which two surfaces touch rather than cross, for example a fillet's straight seam where the fillet cylinder meets a plane wall.
- **Carrier**: the curve the edge is stored on, here a line.
- **Limb 2**: the check that the carrier stays within ε of one surface between samples.
- **The touch**: the check that the two surfaces' signed separation along their shared normal, `s = ±d₁ ± d₂`, stays within ε along the edge. Each `dᵢ` is the carrier's signed distance from surface `i`.
- **Box**: a parameter box. Each member of the box is one ordinary model.
- **Symbolic identity**: an expression in the document's parameters whose normal form, if it is the zero form, proves the margin is zero for every member (ERROR-DESIGN E12).

**Premise check.**
- The brief's trace holds. The defect is one level more basic than "the reader subtracts two enclosures of one parameter" (sure):
  - The touch never reaches the symbolic tier at all. `tangent_touch_limb` returns a bare `Interval`, and `certify.rs` decides `Margin::of(that Interval)` even when the build runs over a box. The identity test has no expression to ask about.
  - Limb 2 was in the same position until fork row 204 gave it the free-parameter identity. The touch arrived later (PR 7880) and did not get one.
- E12 already rules out "nothing changes" (sure). With nothing changed, a seam certifies only below a box width of about 2.5·ε (the margin is about 0.4·h wide). E12 says a certifier like that is "correct and useless".
- Fixing the reader's arithmetic cannot close this (sure). The touch is an enclosure taken over parts of the carrier's own parameter range. It is a measured bound, not a value with an expression, so the read door declines on it by design (`sym/read.rs`). The only thing that can decide a measured bound `Zero` is an identity attached by the code that formed it.

**Why this is right as a final state.**
- The touch is decided only after limb 2 has passed for both surfaces. Limb 2's two identities say exactly when the carrier lies on each surface at every member. Their conjunction implies `s ≡ 0` (sure).
- A sum of squares of real expressions is the zero form only if each term is (sure). `free_residual` already joins a spline's spans this way, so this adds no new kind of claim.
- One source: the touch's identity is built from the same function as limb 2's, so the two cannot drift apart.
- Soundness is unchanged. The numeric channel is still read first, so an enclosure that proves the touch non-zero can never be turned into `Zero`.
- Other tangent edges: any edge where limb 2 proves both surfaces by identity is now read by the touch as well. That covers a fillet against a plane or a cylinder, and a revolve's seam (likely).
  - It also inherits limb 2's limits. A torus operand whose residual the term budget freezes stays numeric (`work/shell/torus-residual-rho-is-not-reached-by-the-normal-form`). Squaring doubles the degree, so a torus pair may freeze earlier than limb 2 alone does (unsure; unmeasured).
- Reversible: removing the identity restores today's behaviour.

**Alternatives, and why each lost.**
1. **Derive the touch from limb 2's verdicts** (skip the read when both limb-2 checks decided `Zero` symbolically).
   - Limb 2 would have to report *how* it decided, so a certificate would branch on the tier's internals.
   - E12 also requires that a symbolic zero be counted as its own outcome, never as a missing sample.
   - It says the same thing as the recommendation, through a worse channel.
2. **Spell the separation itself symbolically** (each signed distance in closed form, the cylinder's as a difference of squares, as the plate did in M10-10).
   - This identity is exact: it is zero even where the pair touches but the carrier sits off both surfaces.
   - That extra case never certifies anyway, because limb 2 refuses it first. So it buys nothing.
   - It needs a signed-distance spelling for every analytic surface kind (cone, torus) that does not exist yet. That is a mechanism nothing needs.
3. **Register the equality at construction** (`register_equal` between the seam and the cylinder's centre and radius).
   - The construction is not at fault: both spellings already share one parameter.
   - A registration is an axiom, and E12 limits it to identities of one object.
   - It would have to be repeated at every construction that makes a tangent edge.
4. **Drop the touch as redundant with limb 2.** It is not redundant (sure). Limb 2 bounds `|dᵢ| ≤ ε` for each surface, which gives only `|s| ≤ 2ε`. C7 decides the touch at ε as a fact about the pair.
5. **Leave it.** Ruled out by E12, above.

**Ratified text.**
- No decision changes (likely). This is E12 applied, as fork row 204 was. That row records Ev's words: "things are supposed to be correct to within epsilon everywhere". Its "one caller" restriction was a designer's condition that the orchestrator accepted, not Ev's text.
- C7 (`crates/geom-brep/README.md`) gains one descriptive sentence: over a box, the touch carries the two operands' free residuals as its identity. That is a re-wording that lands with the code change.
- The door's doc (`predicate.rs` `Decide::free_identity`) and the gate's header (`scripts/gates/free-identity-allowlist.sh`) are code text, not ratified text. Both say "only limb 2" and "zero *exactly* when the margin is". The second should read "zero form *implies* the margin's real is zero at every member"; soundness only needs that direction. The gate itself calls a new caller "a design decision", which is why this is asked.

**Measured.**
- I took the probe myself on main `d86c590da1`. The touch's interval was hulled into the scalar and given the sum-of-squares identity, only at an exact-witness scalar.
- `sweep` `a_boxed_filleted_rectangle_keeps_its_fillet_axes`, with its ignore removed, **passes** (19.5 s).
- All 187 `geom-brep` tests matching `tangent|touch` pass.

## For the orchestrator

- **Probe diff** (69 lines, not pushed): `/home/user/designer-scratch/touch-identity-probe.diff`.
  - It adds `edge_nurbs::tangent_touch_margin`: `T::from_computed(lo).enclosure_hull(T::from_computed(hi)).free_identity(|f| r1·r1 + r2·r2)`, with each `r` from `free_residual`.
  - `certify.rs` decides that margin when `T::WITNESS == Exact`, and the `Interval` as before otherwise.
  - For the final shape, move the witness split into `tangent_touch_limb` (return a `T` margin, as `limb2_enclosure_as` does). Have one function form the per-operand identity. Update the gate header and the door's doc, and add C7's sentence.
- **Not run.** The whole sweep suite (my run with `tangent|fillet|touch` timed out at about 10 min), the M10 drive rows, and the K-funnel counts. Run the full gate on the implementing PR.
- **Off-question, pre-existing.** `sweep` `a_cone_apex_meets_a_vertex::an_hourglass_touches_at_the_apex_alone` fails on main `d86c590da1` without my change (panic at line 160 of its test file). Check whether it already has a row; file one if not.
- **New `from_computed` site.** The probe hulls a bound into `T` with `from_computed`. That joins the open row `a-bound-a-sym-identity-is-proved-over-has-no-allowance-spelling` (cited at `limb2_enclosure_as`); add the touch's site to it.
- **Unchecked.** Whether the squared identity freezes under the term budget on a torus or cone pair. A probe would take a fillet against a torus, or a revolve seam on a torus, over a box. If it freezes where limb 2 alone does not, the join should become two identity tests rather than one squared form.
- **Brief accuracy.** The brief and trace are accurate. One addition: the touch's `Interval` margin bypasses the scalar entirely. So today K records it as an `Interval` decision even at `Sym`, not as an undecided symbolic one.
