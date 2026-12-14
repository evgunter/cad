# Designer A: round 2, as delivered (2026-12-14, about 01:30Z)

Shown report B by label (`~/.local/share/cad-work/scalar-fork-map-round2/report-B.md`). Harness usage for the round: 130,844 tokens, 23 tool uses, 413 s.

## Round 2: answers to the coordinator

1. **The crux: neither premise holds cleanly. Mine is wrong; B's holds for the wall but not for the check as coded today.** I settled this by reading the code; nothing was run.
   - **The check.** Check 4 of `run_fitted_checks` is `fitted_lane` (`crates/geom-brep/src/pcurve_cache.rs:5371`, "The hull bound holds on the chart's knot rectangle only"). It calls `ssi::certify::chart_domain_limb` (`crates/geom-brep/src/ssi/certify.rs:1310`). That limb is decided at `ssi_chart_domain` and refused under `HullSupChart`.
   - **The rectangle hold skips closed channels.** Its `open` closure (`:1330`) sets the escape to zero on any channel where `spline_net_closes` holds: "only an open channel is held here." So the hold does **not** refuse a net moved whole periods along a closed channel. My premise was wrong.
   - **The remaining term changes under a period shift.** That term is the composite hull of S(P(t)) − C(t). Off the rectangle, `compose::tensor` reads "the boundary cell's polynomial extension" (`crates/geom-core/src/spline/compose/tensor.rs:115`), "not … the chart a period back" (the comment at `:1330`).
     - On a curved closed wall, a wholly moved net would most likely fail that term (the over-refusal the open P1 describes).
     - On the square tube it could pass by coincidence.
     - The open P3 `work/pcert/a-lifted-copy-on-a-closed-spline-chart-has-no-placement-term.md` says the same: such a row "may refuse … or may certify against the extrapolated net. Nothing pins which."
   - **Whose premise the code supports:**
     - Mine is false as stated.
     - B's holds for the wall itself. It also holds for the check that the open P1 `a-closed-spline-charts-image-across-its-seam-is-read-on-the-extension` asks for ("the piece shifted by the knot period"). It does not hold for the check as coded.
     - The code is meant to move toward B's premise.

2. **What moved me.**
   - The crux: my knot-rectangle argument is answered, and I withdraw it.
   - Ratified C4, which I found while checking the crux: "a lifted copy is the row together with a deck element and is never certified again" (`crates/geom-brep/README.md:842`). Ev adopted it on `[ev]` PR 5142 on 2026-10-15: "i think this sounds good" (`docs/DESIGN-FORK-LOG.md` row 145). That is B's meaning, already ratified.
   - Not moved: the carry should be a typed whole-period move, not a closure.
   - My other round-1 argument stands, and B agrees with it: a crossing to `Interval` is not an admission.

3. **The typing fork: B's carry removes my main reason for (i), so I now take (ii).**
   - The lift is the one place in production where a moved fit is used as a `Pcurve` by many readers: `LiftedRow.pcurve` in `pcurves_rings`, `chart_region`, `spline_known` and clearance.
   - With the carry, the lifted fit is admitted. The readings that remain are local:
     - clearance's `row_of` / `row_at_interval` open the fit and enclose the net;
     - the joint decision reads one chart point, `lifted.eval(entry_t)` (`crates/topo/src/pcurves/decision.rs:1938`).
   - A bare net already has its own type, so (ii) as B has it is enough.
   - Without the carry I would still lean to (i).

## For Ev

**Recommendation (CHANGED from round 1): a fit is never mapped, with one exception.** The exception is moving a fit a whole number of periods along a direction in which its wall closes on itself. The moved fit is the same admitted fit, on another sheet.
- Every other operation that derives a row from a row does one of two things: it keeps the fit as admitted (a clone), or it fits again through the fitted lane's door.
- Crossing to another scalar either fits again or opens the fit and reads it. (likely)

Terms:
- *Row*: an edge's curve, drawn in a face's parameter plane and stored on the half-edge.
- *Fit*: a row that the fitted lane drew (a NURBS net) and whose check admitted it. Per your 9208 ruling it is held in `T::Admits`.
- *Wall*: a spline surface. It is *closed in a channel* (`u` or `v`) when its two ends in that parameter meet, like a lofted tube's seam.
- *Knot rectangle*: the parameter range the wall's net is defined on.
- *Sheet*: one copy of a closed wall's parameter plane, a whole number of periods along. The *deck element* is that whole number.
- *Lift*: how a loop that crosses the seam is read. The rows after the crossing are moved onto the next sheet.
- *Reading*: a value computed from a fit and never stored.
- *Carry*: the one method that makes an admitted fit on another sheet out of an admitted fit.

**Why the exception (CHANGED).**
- In round 1 I said the moved fit would fail the door's own check, because it lies outside the knot rectangle. The code says otherwise: the check's hold to that rectangle skips any channel the wall closes in. I withdraw that argument.
- What decides it is C4, which you ratified on `[ev]` PR 5142: "a lifted copy is the row together with a deck element and is never certified again." The moved fit is that lifted copy.
- The geometry agrees. On a closed wall, a point and the point one period over are the same point. So what the check bounded is unchanged: how far the wall, read along the fit, lies from the edge's curve.
- The other designer argued this, and I now agree. (likely)

**Mechanism: the other designer's, with one amendment of mine.**
- `Real` gains one carry, used only by the whole-period move. Its callers are listed in a gate file.
- My amendment: the carry takes a channel, a whole number `k` and the wall's `Period`, and moves the net by `k` periods. It does not take an arbitrary closure.
- A closure-taking carry is a general map with a list of callers. That is the kind of easily misused door you asked to have restricted on PR 8131.
- The gain is modest, and I would accept the closure. (likely)

**Alternative, not recommended: no carry.** A fit that would have to move to another sheet refuses instead. This is coherent and leaves DL5.3 unchanged. It loses the fits on loops that cross a closed wall's seam, such as a lofted tube cut by a slanted plane.

**What every other operation does (UNCHANGED from round 1; both designers agree):**
- `CertifiedEnclosure::admit` becomes private. Today it is public and takes no evidence that a check ran. (likely)
- The door's entry (`admit_net`) returns the fit already in its held form. Then no code outside the door can make an admitted value, and the restricted carry is the only change one can undergo. (likely)
- Rigid motion, edge split and carrying a row onto a rebuilt face all clone the fit. Split checks each child again over its own sub-span.
- If the fit's curve or surface moved, the fit is fitted again, not checked again. (likely)
- Read at `Interval` (clearance): no row is made. The reader opens the fit and encloses the net itself.
- Copy-out to another scalar: the target fits again. A dual target is owed no fit.
- Stretch, the chart reflections and the cone offset refuse a fit with a typed error. No production path reaches them with one.

**The typing fork (CHANGED: now (ii), no longer (i)).**
- In round 1 I asked how a reading of a fit should be typed:
  - (i) a type parameter on `Pcurve` that chooses what its fitted arm holds; or
  - (ii) one `Pcurve` whose maps refuse a fit with a typed error.
- My main reason for (i) was the lift. It is the one place production moves a fit, and many readers use the moved row as a `Pcurve`.
- With the carry, the lifted fit is admitted, so it needs no reading type.
- What remains are local readings: clearance encloses the opened net, and the joint decision reads one point. A bare net already has its own type.
- So (ii) is enough, at much less cost. (likely)

**Worked example.**
- A lofted tube is cut by a slanted plane. The cut's rows are fits, and the loop crosses the tube's seam.
- The lift moves the rows after the crossing by one period. They are carried: still `Fitted`, with the same band.
- Readers take the band as their allowance, as DL5.3 requires.
- Per C4, nothing checks them again.

**A caveat the code shows (NEW).**
- Off the knot rectangle, the kernel's composite (the routine that evaluates the wall along a net) reads the edge cell's polynomial extension, not the wall a period back. This is an open P1 issue.
- Until that is fixed, a carried fit's admission is true of the wall. It is not true of what the kernel computes if a reader evaluates the wall at the moved coordinates.
- Stored rows that cross a seam already have this gap. The carry extends it from part of a row to whole rows.
- It does not change the recommendation. But the unit should add no reader that evaluates the wall at lifted coordinates before that P1 lands. (likely)

**Ratified text (CHANGED).** In DL5.3, after "Only the door that admits a proposal makes one", add:

> Nothing maps one but the carry: a fit moved by whole periods of a channel its wall closes in is the same proposal on another sheet (C4's lifted copy). Otherwise a body keeps an admitted value as it was admitted, or derives it again through its door. What is computed from one at another scalar is a reading of it, held in no `Admits` and never stored. The door's entry returns the value already held, so no other code makes one.

This binds future work, so it needs your sign-off.

**Confidence:**
- Only the whole-period move needs to derive a fit from a fit: likely.
- The moved fit is the same admitted fit (C4): likely.
- A typed carry rather than a closure: likely, but the gain is modest.
- (ii) over (i), given the carry: likely.
- Fit again when the support moved: likely.

## For the orchestrator

**What changed from round 1:**
- the crux argument is withdrawn;
- the moved fit is now carried; before, it was a reading;
- the carry is typed (my amendment to B's);
- the fork answer moved from (i) to (ii);
- the DL5.3 text is revised;
- the P1 caveat is new.

Everything else stands.

**The typed carry:**
- `Period` lives in geom-core (`crates/geom-core/src/period.rs:137`), so the carry can take `(axis, k: i32, Period<T>)`. `Pcurve::shift_branch(k, Period)` already has that shape (DR-307).
- `Period::new` is public, so whether the period is the wall's own still rests on the caller. The gate list still lists that caller.

**Keep lifted fits away from doors.**
- C4 says a lifted copy "is never certified again".
- The P3 says no spline lane pins a refusal of a lifted copy that is handed to a door, and `certify_stated_image` takes a fit handed in.
- Add a row to the unit, or a note on the P3.

**Still to file or fold in, from round 1:**
- `topo::transform::map_isometry` (`UNSTRETCHED`) refuses, as `Corrupt`, the door-built `General`/`Fitted` rows of lines that lie on no iso line.
- `CertifiedEnclosure::admit` is public.
- `restated` checks a fit again when its support moved, rather than fitting it again.

**DL5.3's provenance, which B could not find:** commit `0b074a8afb9`, `[ev]` PR 8100. Agents wrote the text and Ev adopted it. In that PR he remarked that he expected separate types that either bundle the record or do not.

**B's notes I endorse:**
- `certify_general` builds the `Pcurve` inside `enter`, before the check runs;
- `derived_pcurve_of` labels a fit `ChartImage::Stated`;
- `EdgeDescriptionSpec::chart_image` should refuse a fit;
- `real::Unadmitted` and `solved::Unadmitted` clash by name.

**Not checked:**
- whether any reader of a lifted row evaluates the wall at lifted coordinates (how far the P1 caveat reaches);
- that a fit with a nonzero deck element is reachable on a closed spline wall. I believe it is, but ran nothing.

I changed, committed and pushed nothing. The one file I wrote is a scratch copy of this report, at `~/.local/share/cad-work/scalar-fork-map-designer-a/round2.md`.
