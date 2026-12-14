# Designer A: first report, as delivered (2026-12-14, about 01:16Z)

Harness usage: 352,954 tokens, 90 tool uses, 1,029 s.

## For Ev

**Recommendation: nothing maps an admitted fit.** `Real::Admits` keeps no map and one maker. Each operation that derives a row (a stored chart image) from a row does one of two things with a fit. It keeps the fit as it was admitted: a clone, the same admitted value, with its certificate carried or checked again. Or it derives the fit again through the fitted lane's door. Anything else computed from a fit is a **reading**: the bare net, held in no `Admits` and never stored. This covers the fit moved to another sheet of a closed chart, and the fit read at another scalar. (likely)

Two changes make this hold by type:
1. **A reading of a fit gets a type of its own.** This is the one real fork, set out below. I lean to option (i).
2. **The maker becomes the admitting entry itself.** Today `CertifiedEnclosure::admit` is public and takes no evidence; nothing outside geom-core calls it. So "only the door that admits makes one" holds by review alone: at a certifying bound, any code could wrap any net. Instead, make `Admits` constructible only from what `geom_core::solved::admit_net` returns (`Admitted`, which only that module makes), and remove the public `admit`. With no other maker, no map of an admitted value can even be written. (likely)

**Premise check.** The question assumes that rows are derived from rows at `T` and that fits need those maps. I listed every production caller. No production path makes a stored fit out of a stored fit:
- `PcurveCache::stretched` already answers `None` for every net.
- `mirrored_v` touches plane rows only.
- Copy-out has only test callers.

A fit is moved in production in exactly two places, and both are readings:
- the loop lift's whole-period shift on a spline chart that closes on itself (a lofted tube, say);
- the clearance read, which crosses rows to the interval scalar.

So the real question is not "what map does `Admits` need" but "what type does a reading of a fit have".

**Why not give `Admits` a map** (considered and rejected):
- A fit moved by a whole period lies outside the chart's knot rectangle. The fitted check holds an image to that rectangle, so the door itself would refuse the moved net. The moved net can be read but not admitted, and holding it in `Admits` would claim a check that fails.
- A fit from an `f64` body, read at `Interval`, would claim through `Interval`'s `Admits` that every member was checked within the band. No check ran at `Interval`.
- A general map on `Admits` lets anyone holding one fit mint another. That is the kind of easily misused door you asked to have restricted on PR 8131.

**Each operation, and what it makes of a fit** (production callers in brackets):
- **Rigid motion, either hand** (`map_isometry`, `moved_by`, `mirror`): an isometry leaves a spline chart's UV coordinates unchanged, so the row is cloned and its certificate carried, as for every row. The mirror then drops rows for completion, as it does today. Needs nothing.
- **Edge split** (`split_cache`): a fit's two children restrict the parent verbatim (a clone) and are checked again over their sub-spans. The door that checks again takes a fit it is handed and makes none (`certify_stated_image` today).
- **Row carry and graft** (`restated` in the mint's `carry_rows`; `combine`): clone; the held certificate is read where its inputs are unchanged.
  - Where the carrier or surface moved, a fit should be **fitted again, not checked again**. It was drawn for the old inputs, and a failed check would report "the one drawn did not serve" on a face the lane can image. (likely)
- **Stretched line** (`PcurveCache::stretched`, for a line straightened after a chain of moves): answers `None` for every net, so the move refuses as `Corrupt`.
  - That refusal is wrong: the general lane fits slanted lines (on no iso line) on spline walls, and today's `General` rows are hit too.
  - It should drop the row and derive it again. This is a separate defect.
- **Chart reflections** (`mirror_v`/`mirrored_v` via `revert`, plane rows only; `reflected_image`, analytic charts only; `sphere_twin`, spheres only): no fit lives on those charts. A fit is refused, as a spiric wall image already is, or excluded by type under (i).
- **Cone offset** (`replace_face::shift_chart_v`): already refuses a fit, because shifting it "would author a fit this door has no certificate for". That is the precedent for this whole recommendation.
- **Loop lift and the walk's joints** (`Deck::apply` → `shift_branch` / `translate`):
  - read by `Lift::read`, which clearance, `spline_trim`, `spline_known`, `cover` and ring placement use, and by the walk's joint decision on a closed net;
  - this is the only production path that moves a fit; it produces a **reading**.
- **Read at another scalar** (`Pcurve::map_scalar` in clearance's `row_of` and `row_at_interval`): a **reading** at `Interval`.
- **Copy-out** (a row crosses as `RowImage`, then `earned`; test callers only):
  - a fit crosses as nothing to carry; the target's fitted lane fits and admits it again, and a dual target is owed none;
  - this is how copy-out already re-earns an approximating surface through the base's offset fit.
- **The surface analogue:** `ApproxSurface::map_scalar` carries its fit to every scalar because that fit is the face's geometry. A fitted pcurve only stands in for the carrier's image, which is why it alone has no map.

**The fork: what type a reading of a fit has**
- **(i) `Pcurve` takes, as a type parameter, what its `Fitted` arm holds.** Three values of it:
  - a row's image: the fit in `T::Admits`, made only by the fitted lane;
  - a description's image: no `Fitted` arm at all. A description states no fit, which is what U2's `General` means;
  - a reading: the bare net.

  Every map accepts any of the three and returns a reading, or a description's image where no fit is held. A reading becomes a row only through a door, and a reading of a fit becomes one through no door.
  - Pros: nothing is checked at run time; every map is total; storing a moved or crossed fit does not compile; readers still tell a fit apart by its arm.
  - It is the shape you said on 8100 you would have expected: separate types that do or do not bundle the record.
  - Cons: a type parameter on a widely used enum and on the types that hold it (`LiftedRow`, `ChartImage`, `RowImage`), plus conversions where a row meets a reading.
- **(ii) One `Pcurve` type.** Every map refuses a fit with a typed error. The lift holds either an image or a moved net. Clearance opens the net itself.
  - Pros: a smaller change.
  - Cons: the maps' fit cases are answered at run time and never reached. Crossing a description's image to another scalar has no answer for a fit, so it would be `unreachable!`. Readings are typed only inside the lift.
- I lean to **(i)** (likely). (ii) can be grown into (i) later.

**Worked example.** A lofted tube is cut by a slanted plane. The cut's rows are fits on the tube's wall, and the loop crosses the wall's seam, so the rows after the crossing are lifted one period.
- Today the lift builds `Pcurve::Fitted(net moved by one period)`, a value no door admitted and the fitted door would refuse.
- Under (i), that lift is a reading. The trim reader sees `Fitted`, so it takes the band as its allowance (DL5.3: a decision takes the bound the check decides against). Storing the lifted value as a row does not compile.

**Ratified text.** DL5.3's proposal paragraph was written by agents and adopted on `[ev]` PR 8100. I would add, after "Only the door that admits a proposal makes one":

> Nothing maps one. A body keeps an admitted value as it was admitted, or derives it again through that door. What is computed from one, on another sheet of its chart or at another scalar, is a reading of it: it is held in no `Admits` and is never stored. The door's entry returns the value already held, so no other code can make one.

This binds future work, so it needs your sign-off.

**Confidence:**
- no production caller needs a map on `Admits`: likely (the list above; I may have missed a caller);
- moved or crossed fits are readings, not admissions: likely;
- the maker by type: likely;
- (i) over (ii): likely;
- a fit carried across moved inputs is fitted again: likely.

## For the orchestrator

- **Context I filled in:**
  - The unit file is not in the tree at `a17dc88fd3`; I read it from `origin/main`.
  - The 22:05Z log entry is only on `scalar/orchestrator`, so I read it there.
- **Errors in the brief or unit:**
  - `Pcurve::map_points` does not exist. `Pcurve::map_affine`, `translate`, `mirror_v` and `shift_branch` share `map_chart`, whose net arm calls `NurbsCurve2::map_points`.
  - `PcurveCache` has `mirrored_v`, not `mirror_v`.
  - `PcurveCache::stretched` never maps a net.
- **Not checked:**
  - That a fit on a closed spline chart with a non-identity deck element is reachable. I believe it is (closed lofted walls; the general lane runs on any spline chart), but I ran nothing.
  - Whether a move's finish (`moved_and_asked`) would derive a dropped row again.
  - Whether copy-out at `Sym` that fits again mints fresh unknowns that `stored_differences` then reports. Copy-out is test-only.
- **Readers (the unit's re-sort):** under DL5.3, a reader of a fit takes the band, never the measured envelope. So a reading does not need to carry the envelope, only its arm.
- **To file, or fold into the unit:**
  1. `topo::transform::map_isometry` (`UNSTRETCHED`) refuses a straightened line's `General`/`Fitted` row as `Corrupt`. `Pcurve::stretched` answers `_ => None`, and its doc says "no line carries" a NURBS image. But the general lane in `nurbs_iso_derive` (`topo/src/pcurves/mint.rs`) fits slanted lines that lie on no iso line. Should drop the row and derive it again. Not filed under `work/`.
  2. `CertifiedEnclosure::admit` (`geom-core/src/real.rs`) is public and evidence-free, with no caller outside geom-core. Same class as 9209 review finding 1 on `admit_net`.
  3. `PcurveCache::restated` / `restated_record`, reached from `carry_rows`, checks a held fit again when its inputs moved, rather than fitting again.
- **Ev's earlier remarks this leans on:** PR 8131 (prefer restricted methods to easily misused ones), PR 8100 (expected separate types that do or do not bundle the certificate), PR 8020 (cases told apart by type rather than convention).
- **Future migration:** U2's migration puts #498's fits into descriptions as `Fitted`, and descriptions are crossed to other scalars and mapped. Under (i), that becomes a visible choice of holder rather than a silent one.
