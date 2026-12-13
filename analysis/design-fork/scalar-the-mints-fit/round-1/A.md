# Designer A — first report (delivered 2026-12-13, 578.0 s, 275,607 tokens as the harness reports them)

Summary for the row: **admit the fit where it is made** — the fitted lane's general-image entry fits at `f64` and returns the admitted `PcurveCache<T>` (net lifted inside the door, the fitted lane's four checks, the envelope as the bound); the mint's general lane passes it to the walk as `ChartImage::Certified`; pass 2 keeps that certificate; the winding read drops its skip-fitted clause and certifies each row through pass 2. **No new type.** Confidence: likely. Corrected the brief (ChartPeriods are the chart's; joint room has no effect on a spline chart; the winding read never meets a fit in production; stated nets reach `RowDoor::Stated` instead of `certify_general`). Proposes no change to ratified text (C4 already orders rows before the loop); retiring `Pcurve::Fitted` is PCURVE-UNIFY U2's question, a separate `[ev]`.

The report, as delivered (condensed only in layout):

## For Ev

**Recommendation (likely): admit the fit where it is made.** The fitted lane's general-image entry becomes the producer and the door in one call: it fits at `f64` and returns the admitted row, a `PcurveCache<T>` — the net lifted inside the door, the fitted lane's four checks run, the certificate's envelope the bound. The mint's general lane passes that row to the walk as `ChartImage::Certified`, the shape its arc-rim lane already returns. After that: the walk (joints, the periods it decides against, the winding) reads only admitted rows or closed forms; pass 2 keeps that certificate and runs nothing more for it; the winding read drops its "skip fitted rows" clause and certifies each walked row through the same pass 2, holding the pass's fitted door. No `f64` net crosses into `topo`; nothing outside `geom-brep` can hold a fit without its check.

Premise check:
1. The walk does not need the fit before its check (sure): a row's certificate reads that row alone over its edge's interval (C4: "A row certifies against its carrier and chart alone … no caller's window enters it"); a fitted image has no placement for the walk to choose; C4 orders it the other way ("the face's rows lift its loops"; the joint bound "follows from the two rows' envelopes"). Walk-then-certify inverts that; nothing forces it.
2. The mint has no door for its proposal today (sure): the fit reaches its checks through `certify_stated_image`, the door for stated images; `certify_general` and `certify_fitted` have no production caller.
3. The winding read is not reached by a fit in production (sure): W2 refuses spline charts before walking; an analytic chart's fallback is `Projected`, exact, not fitted; `joint_has_room` is true on a chart with no axis and `Orbit::of` only asks whether a sphere twin exists. A latent hole: `loop_windings` is `pub`, accepts any chart, and skips fitted rows.
4. `ChartPeriods` are the chart's (sure). What the walk decides on the fit: the deck integers read off the fit's ends; the collapsed-side reading; the spline joint gap (`spline_gap_closes`).
5. The walk is not the only reader of the unadmitted fit (sure): completion's fill; tier 3's rowless half (`image_of`); `pcurve_of` / `derived_pcurve_of` (`seam_face` reads a chart point off the fit); `walk_runs`. A fix in the walk or its passes leaves these; a fix at the derivation covers every one.

Answers as final states:
- **A, recommended.** One lane call fits then admits, returning `Result<PcurveCache<T>, PcurveCertifyError>`; `nurbs_iso_derive`'s general lane wraps it as `ChartImage::Certified`; a refusal is relabelled as the lane's gap (`minted_refusal`). `certify_general` becomes the admitting door (`f64` net in). Stated `T` nets keep `certify_stated_image`. Makes true: every `Pcurve::General` in `topo` is inside a certificate or a net stated at `T`. Leaves possible: a construction stating a net through `from_f64` (legitimate data, read in review). No new type: the `from_computed` gate already makes an unadmitted `T` net unwritable outside a door. Reversible.
- **A′.** The lane returns the `f64` net and `topo` calls the door on the next line — same verdicts, but `topo` holds an `f64` proposal it could read before admitting. Leans A.
- **B.** Walk on the `f64` fit, then admit (mixed-scalar walk). Rejected: decides on an unadmitted proposal; at `Interval` the element would be the nominal's, not every member's (C6, `[scalars]`).
- **C.** A loop-wide door admitting a loop's fits and joints together. Rejected: a row's check reads that row alone.
- **D.** Keep the order and call the pre-check reads "selections". Not spellable once the fit is `f64` by type. Rejected.

Refusals and verdicts that move under A (likely, by reading; not measured):
- Mint, completion, tier 3's rowless face: in a loop holding a fit that fails its check, the fit's own refusal (the lane's "not yet") comes in cycle order, replacing whichever walk refusal main reports at or after that half (`LoopDiscontinuity`, `Escalated`, `NetStretchUndecided`, `SingularTurn`, `LoopNotClosed`). Right: those joints were decided against a curve that is not the edge's image. A joint failing before that half keeps its refusal.
- Tier 3 step 4: a rowless half whose fit fails leaves its two joints unread; the derivation's refusal is reported beside `MissingCache`.
- `pcurve_of` on a rowless spline half refuses where main returned an unchecked image; `seam_face` reads the seam unplaced. (likely)
- `loop_windings` on a spline chart (no production caller): a failing fit refuses the read; a stated net and a projected net's row now certify with the pass's door — closes `charttail/a-loops-winding-read-certifies-a-projected-nets-row-with-no-fitted-door`.
- Every fit that admits: no change. At a dual: no change.

Not settled by A (unsure; recommends an issue): on a spline chart the joint gap between two admitted fits compares two proposed feet of one vertex; another admissible draw could read it differently, and refusing as `LoopDiscontinuity` presents "the one drawn did not" as a definite defect. Same class as `a-trim-side-is-read-clear-of-the-fitted-image-not-of-the-boundary-it-stands-for`.

Ratified text: none to change. Code docs that restate the old order follow the code: `derive_general_image`'s, `fitted_door`'s, `read_loop`'s skip clause.

## For the orchestrator

- Errors in the brief: as summarised above.
- Same class outside the question: the iso schedule's measured candidates (`computed_foot`, `IsoLine` placed at an `f64` Newton foot through `from_computed`) are walked before their closed-form certificate; the same rule fixes them (a derivation that proposes hands the walk its admitted row). Belongs to `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door`.
- Implementation trap: `iso_schedule` returns `Pcurve` and calls `general().map(ChartImage::into_pcurve)`, which would drop the certificate and send the admitted fit back as `ChartImage::Image`; `iso_schedule` should return `ChartImage`.
- `certify_fitted` / `Pcurve::Fitted`: no producer; checks identical to `certify_general`'s. No `f64` entry for it in this unit; retiring the variant is U2's question (separate `[ev]`).
- Measurements worth running: a corpus diff of refusal words before and after; the cost of tier 3's rowless reads and `pcurve_of` now certifying fits.
- Assumptions: the net entry can be called from `geom-brep` with a lift for `NurbsCurve2`; the climb's interpolant keeps the end feet as nodes (unverified).
- Unchecked: whether `classify_seam` charges the envelope for the normal it reads at a chart point off an admitted fit.
- Not read: the implementer's branch, any `analysis/` branch. Nothing built or run.
