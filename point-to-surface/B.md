# Fork: what is a point's distance to a surface, and who reads it? (designer B)

Read on `a67cb29604` (main plus PR 10985's text). Code reading, plus three small scripts for the numbers marked *computed*. No kernel code was run.

## Recommendation

**A point's distance from a surface is its distance to the nearest point of the set the surface is. A reader never gets a stand-in for it. It gets a bound from above, a bound from below, or the one number where both are the same.**

- **On**: some point *of the surface* is shown within ε (a bound from above, with that point as witness).
- **Off**: a bound from below is past Kε. It carries the side, on kinds that have two.
- **Otherwise** it refuses as in band.

This is one reading in `geom`, `Surface::on_carrier`, total over every kind, beside `Curve3::on_carrier`, which already works this way. The implicit residual stops being a length: it is an equation for a root-finder, and nothing holds it against ε.

**Why.** Every kernel question here is one of two claims, and each needs its own bound: "within ε" needs one from above, "past the band" one from below. For a plane, cylinder, sphere, cone, torus or spindle both are one closed-form number. For an elliptic cylinder, a spheroid and a spline no closed form exists, and the tree has already grown the pair for each, separately. So "exact or linearized?" is the wrong choice to offer. The linearized form is neither bound (above the distance outside, below it inside), so it proves neither claim. Confidence: **sure** on the rule and on retiring the residual as a length; **likely** on the API shape.

## The premise, checked

1. **The spindle does not part readers by a feature's size (sure, computed).** The major radius `R` is stored signed, and a point has `ρ ≥ 0`. In that half-plane the whole meridian circle *is* the sheet's arc, so `implicit_residual`, `chart_distance`, `Meridian::signed` and `sheet_distance` all vanish on the same sheet and nowhere else. The census's correction says this of the residual; it holds of the other two as well.
   What does differ is how fast they grow past an apex, where the sheet's nearest point is the apex. With `a = √(r² − R²)` the apex height, the circle's form under-reads by a factor `r/a`. Farthest true distance at which the residual still reads ≤ ε, along the axis, for r = 1 m, ε = 1e-6:

   | R/r | ±0.9 | −0.99 | 0.999 | 0.99998 |
   |---|---|---|---|---|
   | distance | 2.2 ε | 7 ε | 22 ε | 160 ε |

   It grows towards `√(2rε)`, about 1400 ε, as `R` nears `r`. It is worse than second order, but it is not a feature.
2. **A spindle's distance can be signed (sure, computed).** `geom::sheet_distance`'s doc says a sign fails at the apex. It does not: the sign of `√((ρ−R)²+h²) − r` is right everywhere, since each sheet bounds a solid, and `sign × sheet_distance` is continuous and 1-Lipschitz (200,000 random pairs, slope ≤ 1).
3. **"Taken in both forms by successive steps" is now half true (sure).** PR 10706 is on main, so a vertex decided *on* is no longer measured again (`Held::is_settled`, `Asked::Settled`). A vertex read *in band* still is: `vtxfac::held_reads` takes the residual, then `contain` the exact form.
4. **The missing kinds have changed since the census (sure).** `offset_axial::surface_residual` no longer answers zero for a spline (it answers poison). Two kinds arrived, spheroid and elliptic cylinder, and brought two-sided readings: `geom::cover::{to_spheroid, off_spheroid}` (above, below) and `carrier_distance::Nearest { least, most, foot, normal }`. For a spline, `topo::spline_region` already decides on by a foot and off by a lower bound.
5. **So the flaw is one level down.** `implicit.rs`'s module doc says the residual "classifies directly against the run's linear ε", and `Margin::of`'s doc admits it by name. The seven spellings follow from there being no point-to-surface decision to call and a function that looks like one.

**Is it a question for Ev?** Only the text below. That a distance is to the kind's own locus already follows from `[surfaces]` ("the locus is one sheet", PRs 6464 and 10985), and "on by a foot, off by a lower bound" is already on the `geom-brep` page for splines. What is new is making that the rule for every kind, and taking "residual" off the list of readings.

## What it is, kind by kind

`e`, `s` for a cone: signed offset from the generator, and slant from the apex. `F`: the implicit form over its gradient's length.

| Kind | On is read from | Off is read from | Side |
|---|---|---|---|
| plane, sphere, cylinder, ring torus | the exact distance | the same number | yes |
| cone (one nappe) | `√(e² + min(s,0)²)` (computed: agrees with a direct projection to 1e-15) | the same | sign of `e` |
| spindle sheet | the arc's distance; past an apex, the apex's | the same | sign of the circle's form |
| elliptic cylinder | the distance to a wall point (`most`) | the floor (`least`) | sign of `F` |
| spheroid | `to_spheroid` | `off_spheroid` | sign of `F` |
| `Nurbs` | a foot on the patch | every cell of the patch cleared | **none** |
| `Approx` | as `Nurbs`, on the fitted net | the same | none |

- **A spline is answered, not refused.** Its locus is its patch, edges included. It has no side at a point: a sheet need not divide space, and a foot may be on a fold. A reader that needs a side matches on `None` and refuses, as `reduce` does now.
- **`Approx` is its fit.** `[surfaces]` calls it "geometry like every other kind", and how far the fit is from what it describes is a fact its face carries. Adding that to a point's distance would count it twice.
- **The number itself** (`least`, `most`, foot, normal) is a second door. It refuses a spline with a typed reason: a spline's distance has no width until a caller says how narrow. `on_carrier` needs no such width, because the band is one.
- **Spelling.** Use the gap `(n − r)·(n + r)/(n + r)` (`geom_core::radius_gap`). Its numerator expands to the residual's `n² − r²`, so the symbolic scalar proves the same zeros. That was the one real reason to decide on the linearized form, and it is kept (measured in the tree for cylinder and sphere, **likely** for the torus's outer root). The torus's inner `ρ − R` is BOXWIDTH's open row and is no better or worse here.

## What each reader takes

| The reader asks | Takes | Today |
|---|---|---|
| Is this point on the surface, and if not, which side? | `on_carrier` | `reduce`'s sides, `vtxfac::held_reads`, `slit`, `contact_verify`, `read_cover_side`, `one_record`, `held`; `contain`'s four inline tests; `solid_contain::face_holds`; `face_normal`; `certify` and its witness; `variety`; `end_root`; `offset_axial`; `offset_derive`'s corner; `recognize` at the file's band |
| Is it farther than a length? | `least` | clearances, culls, `blend::reach`, `chart_distance` where it decides *off* |
| Is it nearer than a length? | `most` | run and sample certificates; `chart_distance` where every peak is read |
| Where does this curve cross? | the implicit form, its gradient and Hessian | Newton steps, contour and section searches, curvature jets. The root found is then a point, and is asked `on_carrier` |
| Is it on this *face*? | the trim, given the carrier's answer | `contain`, `spline_region` |

- **The answer travels, not only its premise.** A placement is handed what `on_carrier` said. On: it reads the region. In band: it reads the region too, and refuses only where the region does not put the point outside. `contain` then never asks a held point's carrier again, and `Premise::InBand`'s second measurement goes.
- **A spline face still needs every nearby sheet**, not one foot, because its trim may use another. Its cell walk moves to `geom`, `on_carrier` is that walk with no trim, and `spline_region` places each kept cell.
- **What stops it coming back.** The implicit evaluator returns its own type, which no `Margin` door accepts, and the sentence naming it comes out of `Margin::of`. A solver takes the bare number by a named accessor. That accessor can be abused, so this is a strong nudge and not a proof.

**Worked example.** A ball of radius 100 ε, K = 10, and a vertex 9.6 ε outside it. The truth is in band, so the kernel must refuse. Today `vtxfac` reads the residual, `9.6 + 9.6²/200 = 10.06 ε`, calls it definitely off and silently drops the face. Inside, at 10.4 ε, the residual reads 9.86 ε, in band, and `contain` then reads it off: two steps, two answers. Under the proposal the first refuses and the second is off, once. On a wall of ordinary size the sliver is about `ε/2r` of a band, so this is mostly about small radii and spindles.

## Ratified text to change

1. **`[one-way.readings]`, first paragraph**: "of one carrier and a point (its residual, distance, foot and chart coordinates)". Take out "residual". It came in with PR 5083, whose text was agent-written. Ev approved the rule ("sounds good!") and commented on derivation against pinning, not on this list.
2. **Same clause, a paragraph to add**, after "Total":
   > **A point's distance from a carrier** is to the nearest point of the locus that its kind is. The point is on the carrier where a point of that locus is shown within the band of it, and off where a lower bound on the distance is past the band. *Today's means:* where the distance has a closed form the two are one number; elsewhere they are two, and neither stands for the distance. A function that only vanishes on the carrier, as an implicit form does, is for finding roots and is held against no tolerance.
3. **`[surfaces]`**: "Its chart, implicit residual and normal agree at every point". Say "implicit form". Wording only (PR 6464, Ev approved the kind).
4. **`geom-brep` README**, "A surface with no signed distance is given none". Becomes the kind table, pointing at the rule. I traced it to PR 9945's condensation and found no comment by Ev there.

It fits `[verdicts.apart]`: a lower bound alone never shows a touch, which is why *on* needs its own bound. It also fits PR 7948, which proves "every point" from a bound and "some point" at a point. This supplies that per-point value, and needs nothing from that PR.

## The alternatives

- **One exact signed distance, refusing kinds without a closed form.** The row's own wording. It lost because elliptic cylinders, spheroids and splines would each keep a separate way to be asked, which is the defect; and a sign has no meaning on a spline. It is the proposal's special case, so nothing is lost by going general.
- **The linearized form everywhere.** It is coherent: one form, cheap, smooth, no root. It lost because ε is a pointwise distance (`[intrinsic.epsilon]`) and this is not one: 5% out at Kε on the ball above, up to `r/a` out on a spindle, and nothing at all on a spline.
- **Keep both; each site argues that its form is safe** (SELECT's row, as written). It lost because the argument is made about 20 times, by hand, and two safe forms still disagree at the edge.
- **Keep `implicit_residual` as the one door and make it return the exact distance.** The smallest change. It lost because root searches want the smooth form (a distance has a kink at a centre or axis), and one name would still serve two questions.
- **Ask faces, never carriers.** The nearest point of the *face* is what users mean. It lost because sections and certificates hold surfaces and no face. The face question stays, built on this one.

**Reversibility.** All of it is internal. The hardest part to undo is the evaluator's own type, which is mechanical.

## Consequences and order

- Verdicts move only within the slivers above, and near spindle apexes. No Boolean takes a spindle face today (`a-spindle-sheet-has-no-section-with-anything`), so I expect no visible change there (**likely**).
- Cost I did not measure: a square root at sites that had none, and two bounds in place of one on elliptic walls and spheroids.
- Order: the cone's nappe build and ONEROUND's cone readers (PR 11948) first, since both rewrite the cone arm; then the reading in `geom`; then its readers. `s` is only used where it is negative, so a slender cone's far-off apex costs nothing.
- SELECT's row and HONEONE's row are one unit's work. Give them one owner.

## Could not check, and assumptions

- That a torus point's exact gap proves zero at `Sym` wherever the residual does: not run.
- That no `certify` or `one_record` caller reaches the residual's poison with a spline: not traced.
- The site table is from the census and SELECT's row, spot-checked at about twelve sites. PR 7948's code I did not read, only its body.
- The census branch also holds earlier designers' reports on other forks (`fork-sheet-*`, `fork-extent-*`). I read only `point-to-carrier.md`.

## Defects off the question

1. `geom::sheet_distance`'s doc: "the distance is unsigned: a signed one would change sign there". False (premise 2). `crates/geom/src/surfaces.rs`; HONEONE's, or OVOID's/CURVE's by path.
2. `pcurve_cache::chart_distance` decides *off* on a spheroid by a distance from above, which can call a point off up to a thirtieth early. Its doc says so; `off_spheroid` is the bound it wants. PCERT. This proposal closes it.
3. `contain` and `face_normal` decide *on* for an elliptic wall by the implicit form, which outside is as little as a third of the distance. It matters only where the section bends on the scale of ε. At a point 0.0157 off the tip of a 1 × 0.05 section, it reads 0.0099 (computed). INSIDE/REACHHOLD and TOPO by path. Also closed here.
4. The brief's "part by a feature's size", and section 3B of the census, need the correction in premise 1.
