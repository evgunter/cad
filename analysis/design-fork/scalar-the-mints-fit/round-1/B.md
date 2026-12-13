# Designer B — first report (delivered 2026-12-13, 270.8 s, 158,791 tokens as the harness reports them)

Summary for the row: **admit the fit where it is derived** (the general lane proposes and admits in one step and returns `ChartImage::Certified`); **an admitted fit is its own `Pcurve` variant** (`Fitted` holds `T::Admits<…>`, `General` is a stated net only); the winding read runs the mint's pass 2. Confidence: likely. Rejected the framing in part ("the question as asked is about ordering, and ordering is the smaller half": `General` means two things). Proposes changing ratified text: `docs/PCURVE-UNIFY-DESIGN.md` U2, and the `Pcurve` docs' OQ4 distinction (agent prose); no change to DL5.2, DL5.3, C6.

The report, as delivered (abridged only where marked):

## For Ev

**Recommendation (likely).** Admit the fit where it is derived, so the walk never holds an unadmitted one, and give an admitted fit its own `Pcurve` variant so the type says which rows are proposals.

Premise check:
1. The question as asked is about ordering, and ordering is the smaller half. `Pcurve::General` means two things on main: a stated net (model data, held at `T`, with a tangent at a dual) and a fit (a proposal with no derivative). DL5.3 already says a variant holding a proposal holds it in `Real::Admits`, which has no values at a dual. One variant cannot do that, because a dual body does hold stated `General` nets. Consequently no reader can apply DL5.2's "nothing is decided from an admitted proposal beyond what its check bounded". (sure)
2. The row's "`certify_general` / `certify_fitted` take that `f64` net" is right only for the fit. Stated nets stay `T` and reach their check through `certify_stated_image`. `certify_general(Arc<NurbsCurve2<T>>)` has only test callers outside that route, so it can become the `f64` door. (likely)
3. The winding read's gap is by type, not reached: its one production caller is W2's `one_sheet`, which refuses plane, sphere and spline charts before walking; fits are derived only on spline charts. (likely)
4. The mint already has the shape: `ChartImage::Certified(PcurveCache)` exists, and the arc-rim lane already returns it from the derivation. (sure)

Final state recommended:
- The general lane proposes and admits in one step: `FittedLane` gets one method that fits at `f64`, hands the `f64` net to the pcurve door and returns the `PcurveCache<T>` (admitted image with certificate; the envelope is the bound DL5.2 asks the door to return). `nurbs_iso_derive`'s general lane returns `ChartImage::Certified`. `derive_general_image` returning a bare net goes; `topo` never holds a fit.
- An admitted fit is its own variant: `Pcurve::Fitted` holds `T::Admits<Arc<NurbsCurve2<T>>>`, made only inside the door; `General` is a stated net and nothing else. (`Fitted`'s main meaning, an SSI trace projection with a construction-identity parameter, has no producer and no reader of that identity.)
- The walk is unchanged in code and changed in what reaches it: model-determined closed forms, stated nets, or admitted fits. A joint element is a coordinate of the stored rows, not a model decision. (likely)
- Pass 2 keeps closed-form and stated rows ("derive, then certify", DL5.3's two-function door); fits skip it already admitted. Not every row's certificate moves ahead of the walk.
- The winding read runs the mint's pass 2 with the scalar's fitted door, in place of its private routing.
- At a dual nothing changes.
- Unrepresentable afterwards: a fit at `T` no door admitted; a dual body holding a fit; a walk item that is an unadmitted proposal. Still possible: lifting an `f64` net into `General` by hand through `from_f64`. Reversal is easy.

Verdicts that move:
1. A fit whose certificate refuses: main decides the joints either side first (`LoopDiscontinuity` or an escalation from a net that does not serve); new, the fit's refusal is a derivation refusal in cycle order (its lane's gap, `minted_refusal`). Right: a joint verdict about a refused proposal is about nothing. (sure)
2. A face with both a joint miss and a refused fit reports whichever comes first in the cycle. (likely)
3. The winding read on a cylinder/cone/torus face with a spline-carrier edge: main refuses for want of the fitted door, W2 answers `Unread`; new, it certifies and W2 reads the sheet. The one verdict that changes on documents that build today. (likely; not measured)
4. A stated `General` in the winding read is certified where main skips it. Unreached in production. (likely)

Unsure point: a definite chart-space gap at a joint into an admitted fit (`spline_gap_closes` → `Discontinuity`) reported as a body finding can only mean the fit's end foot landed on another sheet; leans to re-wording that refusal for a joint touching a `Fitted` row. (unsure)

Worked example: an iso row e1, a fitted diagonal e2, then e3, e4; e2's last pole lands one fold over. Main reports `LoopDiscontinuity` at e3 and never runs e2's check; new, e2 is admitted or refused before any joint is read.

Ratified text it would change: `docs/PCURVE-UNIFY-DESIGN.md` U2 ("#498 inherits `General` as its named home", ratified on PR #514) — the fitted loci move to the admitted-fit variant; PR 7641 is the later redesign. The `Pcurve` docs' OQ4 distinction (agent prose). No change to DL5.2, DL5.3, C6.

The alternative: keep one `General` and only move the admission into the derivation — satisfies "admitted before the walk" but leaves a proposal and model data indistinguishable, and a dual able by type to hold what DL5.3 says it cannot. A strict subset; defensible as a first landing only.

## For the orchestrator

- Checked on main `afcd414e08`, read only: `mint.rs`, `decision.rs`, `tier3.rs`, `pcurve_cache.rs`, `stated.rs`, `boolean/ops.rs` `one_sheet` and `walk_refusal`, DL5.2, DL5.3, C6, DL3, the row.
- Corrections to the brief: the winding read's gap holds by type only (`one_sheet` refuses `Nurbs`/`Approx` charts before `loop_windings`; other callers are tests). The general lane of `nurbs_iso_derive` is the sole producer of a fit in a walk.
- Measurements that would decide something (not run): (1) W2 on a cylinder/cone/torus face with a spline-carrier edge — does `read_loop` refuse `FittedLaneUnsupported` and `one_sheet` answer `Unread` on main? (2) any corpus face reaching `LoopDiscontinuity` or an escalation at a joint adjacent to a fit whose pass 2 would also refuse; (3) any document reaching `spline_gap_closes` → `Discontinuity` with both rows certifying.
- Could not check: how `T::Admits<C>` travels through `Pcurve::map_scalar` / `map_points` / `stretched` (`Real::Admits` has no user in geom-brep or topo on main); readers that treat `Fitted` and `General` differently today (`speed_bound`'s `NoSpeedBound::Fitted`; the no-lane refusal's `FittedOnly` / `incidence_ended_unwitnessed`; `mesh/src/chords.rs` and `props/quad_lane.rs` match on `General`) — assumed an admitted fit takes today's `General` behaviour; U2's provenance beyond the doc header; PR 9200 and BOXFINISH branches not read. The `f64` door should take `FittedLane<T>` itself, not an `Option`.
- Off the question: `nurbs_iso_derive`'s arc-rim lane falls to the general lane on five certificate refusal kinds — a certificate's verdict selecting a construction (DL5.3); `read_loop` duplicates `certify_walked`'s door routing under a different rule; stale docs on `derive_general_image` and `fitted_door`.
