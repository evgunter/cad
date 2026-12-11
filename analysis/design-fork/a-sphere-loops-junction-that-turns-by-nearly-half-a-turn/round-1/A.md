## For Ev

**Recommendation (likely).** Decide both poses at the run's band, as the rest of the kernel does, and remove both rounding-charge sites. The design has three parts:

1. **The cusp is decided at the band, once, for every reader.** `Cusp` and `require_turn_read` go. `sphere_loop` has one premise, `props_sphere_loop_cusp`, which mass properties and the pole reading share. Its lever becomes the shorter of the two arcs' reach from the junction, which is the README's own rule for "a verdict on the turn between two directions out of one point". It is levered at the sphere radius today.
2. **An in-band cusp is reported loudly.** `sphere_pole_left` returns `PoleLeft::Banded(cause)` for it, which reaches the user as `SideUnread::Banded` with `LOOP_SIDE`'s recourse ("…or widen the face where its boundary passes it"). It does not fall through to another reading. Only a cusp decided Zero, an exact slit tip, still goes to the chart walk, as it does today.
3. **The pole's circulation about an arc is posed on the pole's signed distance to the arc's carrier circle, decided at the band.** Today it is the pole's height over the carrier plane, held against that height's own rounding. On the definite arm the sign of the distance is the circulation. In band the circulation stays unread, and `pole_turning` needs it only for an arc whose image sweeps half a turn or more, where it already returns `Straddle` (a loud refusal).

After this, nothing in `sphere_pole_left` holds a rounding charge, and at `Interval` the same decisions read an enclosure against the same band.

**Premise check (sure).** The reason the code gives for `Cusp::Rounding` is wrong under the kernel's own tolerance contract. The doc says: "a lens a band wide turns by nearly half a turn at each tip, and the side its loop leaves a pole on is still its turning's." That is true of the stored numbers read exactly, but not of the shape the contract describes.

Take a lens: two circle arcs meeting at two tips, of width w. Reflect each arc across the great circle through the two tips. The result is still two circle arcs through the same tips, each point moved by at most w, and the loop now runs the other way round. Every pole far from the lens has therefore moved from its right to its left.

- For w ≤ ε, both lenses lie within ε of the stored data, so the side is genuinely undetermined.
- For ε < w < Kε, the lens is in the sliver band, which `[verdicts]` escalates as "semantically indeterminate".

So the question "right for a lens narrower than the band" has only one sound answer: loudly unread. The brief's second framing ("the seed said decide at the band; the doc says that would refuse a band-wide lens that should read") is settled by this. Such a lens should not read.

**Two more facts that point the same way (sure):**

- **Two readings of one loop disagree today.** The geom-brep README says `locate` reads a pole's side "from this lane's own stereographic turning", the reading props uses. But props reads the loop at the band (`Cusp::Band`) and `locate` reads it at the rounding (`Cusp::Rounding`). As a result, import and tier 3 accept and orient a band-narrow lens face that mass properties then refuses. Part 1 makes it one reading.
- **Part 1 alone would not help.** Today an in-band cusp under `Cusp::Band` is an `Escalated` error. `sphere_pole_left` turns every `sphere_loop` error into `NoClosedForm` (`let Ok(lp) = … else`). `chart_singularity::Sides::left_holds` then falls through to `walk_loop`, which reads the same sliver by its chart area against an error bound that does not involve the band, and so can still read it. That is why part 2 is needed.

**Provenance of ratified text (sure).** The lens sentence and `Cusp::Rounding` come from an agent's fix pass (commit 96a64f2866, 2026-10-30, "restcurve fix pass"). They are not your words. The principle they conflict with, `[simple.conditioned]` and the "Float rounding" section, is your ruling (PR 6329, reaffirmed on PR 8299). Nothing ratified changes. The code doc changes to state the band reading.

**Alternatives, as final states:**

- **A. Recommended (parts 1–3).**
- *What it makes true:* one premise for "can this sphere loop be read", shared by props, import and tier 3. No `f64` site reads a rounding charge. Every band-narrow lens is refused with a recourse that names the fix: widen the face, or tighten ε below w, since an in-band reading quotes its size.
- *What changes:* the test `thin_lens_far_from_poles` (`tests/chart_singularity_sweep.rs`) asserts that a lens of width 1e-9 on a unit sphere reads at bands up to 1e-5. It must expect `Banded` wherever the width is under the band. That test pins the reading this design calls unsound.
- *Reversible:* yes; it removes a mode rather than adding one.
- **B. Keep the tip reading but drop the charge.** The cusp is read only where `d + a` is exactly zero at `f64`, and at `Interval` against its enclosure.
- *What it makes true:* it satisfies the letter of "nothing holds a charge".
- *Why it loses:* it answers a question the contract says has no answer. It is also ill-conditioned exactly at the cusp, the pose `[simple.conditioned]` says must be decided first.
- *Concrete failure:* a lens whose tip angle is near 1e-16 can have both tips' signed turns flip at `f64`. The turning then reads −2π where it should be +2π, and the face's side comes out wrong silently. A single flipped tip gives 0 or ±4π, so one flip is caught or harmless; two are not.
- Not recommended.
- **C. Status quo.** Two `f64` rounding charges, against your ruling. Not recommended.

**Worked example.** Unit sphere, band (1e-6, 1e-5). Take a lens of width 1e-7 and length about 1, far from both poles, with arc lengths ≈ 1. The cusp margin is about the tip angle × the arcs' reach ≈ 4·1e-7, which is in band, so the result is `Banded`. Recourse: tighten the tolerance below about 1e-7, or widen the face. At width 1e-3 the margin is far past the band, the reading proceeds as today, and both poles are read outside (or inside, by the sense bit).

**Load-bearing claims:**

- A lens narrower than ε is within ε of its reversal, which puts every far pole on the other side. Sure.
- `sphere_pole_left` swallows band escalations into the walk. Sure: `classify_as` maps an in-band result to `PropsError::Escalated`, and `let Ok(lp) = … else { return PoleLeft::NoClosedForm }` drops it.
- Levering at the sphere radius overstates the margin for arcs shorter than R. Likely: by the README's lever rule, not by a measured case.
- On the definite arm, the signed distance to the carrier circle is well conditioned where the raw height is not. Likely: the height over the plane is about distance × r/R, so near a small circle on a large sphere it is lost in the rounding of `axis·(p − c)`.
- Leaving the circulation unread in band costs a refusal only where an arc's image sweeps at least half a turn. Unsure whether that is reachable with the pole a band off the arc. If it is, it refuses loudly; it never guesses.

## For the orchestrator

- **No tests pin the two readings by name.** `git grep chart_singularity_cusp`, `chart_singularity_pole_plane` and `sphere_pole_left` under `crates/` finds only the definitions, the README and two work items. The tests that bear on them are `thin_lens_far_from_poles`, which flips under the recommendation, and `small_arc_stars_read_their_poles_in_closed_form` (both in `crates/geom-brep/tests/chart_singularity_sweep.rs`), whose "a few undecided at most" ratio may move.
- **Formula detail for part 3.** One form: the chord from the centre point of the smaller cap (the sphere point on ±axis, on the side whose cap is at most a hemisphere) to the pole, less that same chord to the arc's stored start. It is a length bounded above by the pole's distance to the circle, and within a constant factor below it when the smaller cap is used. An implementer should check the lower bound. Using the larger cap shrinks the margin quadratically.
- **Part 2 has to separate two outcomes of `sphere_loop`.** An in-band cusp (`Escalated`) becomes `Banded`. A definite Zero cusp or another premise refusal stays `NoClosedForm`, which goes to the walk. Most likely this needs `PropsError::Escalated` matched in `sphere_pole_left`.
- **Off the question, not filed:**
- (a) `pole_turning`'s `props_sphere_pole_arc_leads` and `sphere_pole_left`'s two `chart_singularity_pole_turning` reads decide exact signs at `Band::enclosure_sign()` at `f64`. The turning reads have margin about π, so they are fine. The `lead` read is ill-conditioned near zero and deserves the same scrutiny under the no-charge track. Unsure it is a defect.
- (b) `walk_loop`'s certified area error includes `f64` rounding ("rounding included"), a further `f64` rounding charge the track should list if it has not.
- (c) `require_cusp_free`'s lever (the sphere radius `arm`) versus the README's two-direction lever rule. It belongs on the band-lever track; it lands with this design if adopted.
- **The importgate issue** `import-chart-image-keeps-two-edges-that-retrace-each-other` (P4) concerns exact retracing pairs. Those are Zero cusps and stay on the walk path under this design; no change.
- **Assumed:** no caller depends on `sphere_pole_left` reading band-narrow lenses (production callers are `step-import` normalization and `topo::validate` tier 3, through `chart_singularity::locate`/`holds`). I checked the callers, not the corpus.
