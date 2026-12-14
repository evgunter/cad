# Designer B: round 2, as delivered (2026-12-14, about 01:25Z)

Shown report A by label (`~/.local/share/cad-work/scalar-fork-map-round2/report-A.md`). Harness usage, cumulative: 252,831 tokens (round 2 alone about 30,552 tokens, 9 tool uses, 102 s).

## For Ev

**Recommendation now (likely): nothing maps an admitted fit, and there is no carry door.** I withdraw the one exception my first report asked for. The two reports now hold one final state:
- A body keeps a fit as it was admitted (a clone), or derives it again through the fitted lane's door.
- Anything else computed from a fit is a *reading*: the bare net, in no `Admits`, never stored. That covers the fit moved to another sheet of a closed wall, and the fit read at `Interval`.
- A reading has a type of its own, so readers still see that it is a fit.

Terms: a *row* is the chart image stored on a half-edge. A *sheet* is one copy of a closed wall's chart, a whole number of periods along. A *lifted copy* is a row moved to another sheet. The *knot rectangle* is the spline wall's own parameter domain.

**What changed from my first report.**
- **Dropped:** the carry method on `Real`, its gate file, and my change to DL5.3's sentence.
- **Adopted:** a sheet-moved fit is a reading; the other report's sentence for DL5.3, with one correction to its reason (below); its option (i) for how a reading is typed; and "fit again where the inputs moved".
- **Unchanged:** clone for motion and split; the target fits its own at another scalar; the public `admit` goes private and the admitting entry returns the held form; `stretched` on a fitted line row should derive again and not answer "corrupt".

**1. The crux, in the code. Neither premise is what the code does; the other report's conclusion is the right one.**
- The fitted check's fourth step is `pcurve_cache::fitted_lane`. It holds the image to the wall's knot rectangle through `ssi::certify::chart_domain_limb`.
- That hold is **waived on a channel the wall closes in**. The code says so: "A channel the net closes in is a seam an image may cross … so only an open channel is held here." A sheet move only happens on a closed channel. So the rectangle hold would not refuse the moved net. The other report's stated mechanism is wrong at this head. (sure)
- My premise fails too. The check does not read the wall a period back. Past the rectangle it reads the boundary cell's polynomial extension (`geom_core::spline::compose::tensor`, "Domain posture"), which is no point of the wall. On a curved closed wall the hull bound (`hull_limb`) would then refuse a moved net that is geometrically fine. On a flat-sided tube it passes by coincidence. Open issue `work/pcert/a-closed-spline-charts-image-across-its-seam-is-read-on-the-extension.md` (P1) records exactly this. So "what the check bounded is unchanged" is true of the geometry and false of the check as written. (sure)
- What decides it is ratified text I had not read. `crates/geom-brep/README.md`, C4: "A row is its placed image: a lifted copy is the row together with a deck element and is never certified again." On analytic charts check 4 refuses a lifted copy on purpose (its placement terms). A lifted fit held in `Admits` would say a check admitted it. By C4 no check ever runs on it. (sure on the text; likely that it settles this)

**2. What moved me.** C4, and the other report's typed reading. My reason for the carry was that the many readers of a lifted row must still see a fit. A reading with a `Fitted` arm gives them that without claiming an admission. So my argument is answered, and the carry would have been the one maker besides the door, for no gain. The other report's `Interval` point also stands: `Interval`'s `Admits` would claim a check at `Interval` that never ran.

**3. How a reading is typed: (i), a type parameter for what `Fitted` holds (likely).**
- (i) is the type-level form of the premise in my first report: `Pcurve` does two jobs, the stored row and what readers derive from it.
  - A row holds `T::Admits<net>`.
  - A description's image has no `Fitted` arm. That closes, by type, the hole I listed: `EdgeDescriptionSpec::chart_image` accepts a fit today.
  - A reading holds the bare net.
- Under (ii) the fit arms of `map_scalar`, `map_affine` and `translate` are run-time refusals that nothing reaches, and the lifted row needs a second holder that every reader of a lift must unpack.
- My carry door bore on this only by hiding it. With a carry, a lifted fit stayed a row, so (ii) looked sufficient. Without it, (i) is what keeps the kind visible.
- **One gap in (i) as stated: "every map returns a reading" is not total for scalar crossings.** A reading of a fit at a dual would be the net with zero tangents. DL5.3 rules that out: a proposal has no derivative the model determines. So:
  - crossing an image that holds no fit is total at every scalar;
  - crossing a row or a reading to a reading needs a target that certifies (clearance's `Interval` does);
  - crossing a row for copy-out answers "a fit: derive it here".
  No production caller embeds a row at a dual, so nothing is lost. (likely)

**Each operation, final.**

| Operation | From a `Fitted` row |
|---|---|
| Rigid motion, reflection | Clone. If the carrier or wall then differs from what the certificate read, fit again. |
| Edge split | Clone, and the check over the sub-span. Inputs are unchanged. |
| Row carry, graft (`restated`, `combine`) | Clone where inputs are unchanged; fit again where they moved. |
| Stretched line | Fit again. Today it answers "corrupt". |
| Chart reflections, sphere twin, cone offset | No fit lives there. Excluded by type under (i). |
| Sheet move (the loop lift, the walk's joints) | A reading. |
| Read at `Interval` | A reading. |
| Copy to another scalar | The target's door fits its own. None at a dual. |

**Worked example.** A lofted tube cut by a slanted plane; the cut's loop crosses the seam.
- The body stores each fit as admitted, with a deck element.
- The lift hands readers the fit moved one period as a reading. Its arm is `Fitted`, so the trim reader takes the band as its allowance.
- Storing that reading as a row does not compile.
- Nothing is certified again, as C4 says.

**Ratified text.** DL5.3 gains the other report's sentence after "Only the door that admits a proposal makes one": nothing maps one; a body keeps it or derives it again; what is computed from one is a reading, held in no `Admits` and never stored; the door's entry returns the value already held. I would add, for lifted copies, a pointer to C4 in place of any reasoning from the knot rectangle. C4 itself needs no change.

**Still open between the reports:** nothing of substance. Only the reason given for the sheet move differs, and the code decides that for C4.

**Confidence.**
- No carry; a moved or crossed fit is a reading: likely.
- The crux as stated in 1: sure on what the code reads; I ran nothing.
- (i) over (ii): likely.
- Fit again where inputs moved: likely.

## For the orchestrator

**Correction to my first report.** I said the whole-period move leaves "what the check bounded" unchanged and so may carry the admission. That was reasoned from the geometry, without reading `fitted_lane`'s rectangle hold or C4. Both are cited above. The carry door, its gate file and my DL5.3 wording are withdrawn.

**Correction to report A, for the PR body.** "The fitted check holds an image to that rectangle, so the door itself would refuse the moved net" is not what this head does on a closed channel. `chart_domain_limb` zeroes the escape where `spline_net_closes` holds for that axis. What the door would do with a moved net on a closed wall is unpinned: it over-refuses on a curved one, and certifies against the extension on a flat one. If that sentence goes to Ev, it should rest on C4.

**Open issues that bear on the unit (both already filed, neither by this fork).**
- `work/pcert/a-closed-spline-charts-image-across-its-seam-is-read-on-the-extension.md` (P1). It also says the mint states a seam-crossing side as one net running a period past the domain. So a stored fit on a closed wall may itself leave the rectangle and be admitted against the extension. That is a soundness hole in what "admitted" means there, independent of the arm.
- `work/pcert/a-lifted-copy-on-a-closed-spline-chart-has-no-placement-term.md` (P3): the spline lanes carry no placement term, so whether a lifted copy certifies is unpinned. Under "a lifted copy is a reading" this stops mattering for fits, since a reading reaches no door.

**For the unit under (i).**
- `LiftedRow.pcurve`, the image in `ChartImage::Image` and `Stated`, and `derived_pcurve_of`'s result become readings. `PcurveCache.pcurve` is the row holder. `EdgeDescription::Chart`, `StatedImage`, `SharedRow` and `EdgeDescriptionSpec` take the description holder.
- `Body::stated_pair_image` hands a spline-wall row to the edge door as a `StatedImage`. For a fitted row that has to become a reading, or the edge door has to take the row. My first report's ordering point for copy-out still applies: the base needs its own row before the edge is attached.
- The fitted checks must read the net, not a `&Pcurve`, so the wrapper is made only after the check. `fitted_record` already splits a row into `(image, FittedOnly)`.
- `shift_along`, `map_chart` and `map_scalar` take any holder and return a reading. The scalar crossing's fit arm needs a certifying target, as in 3 above.
- `PcurveCache::restated` re-checks a held fit when its support differs (`restated_record` falls to `stated_record`). Under "fit again where inputs moved", that branch calls the lane for a `Fitted` row. After a rigid move the certificate is kept with its support dropped (`kept`), so the next `restated` takes that branch.

**Not checked.**
- I did not run the moved-net case; the reading of `fitted_lane` and `chart_domain_limb` is by source.
- I did not confirm which PR ratified the C4 sentence. `docs/DUAL-REVIEW-LOG.md` DR-307 attributes it to `[ev]` PR 5142's answer, unit B2b, PR 5343. The GitHub server did not connect.
- Report A read the 22:05Z log entry on `scalar/orchestrator`; I have not.

**Housekeeping.** Read-only this round. Scratch is unchanged: `~/.local/share/cad-work/scalar-fork-map-designer-b/` holds `files` and `log.md`. The worktree is clean.
