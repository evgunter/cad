probe-5 (M30) interim, item 1. Main 13a8c849f, default eps, CI opt-1 profile, local, measured. Ran whole: editor-core CI set 3,261 tests (20 red only under the probe: they count evaluations/finishes, one OOM-killed; all 20 pass with it off). Tour CI set 99 green; the 1e-12 eps row's 2 child processes excluded (not default eps).
Box: the f64 run's own box, else the drive witness's (toleranced axes at [0,0], rest fixed). Distinct build = content pin + box + resolver + sweep. M13 deduped by log+record hash, so counts are not comparable; rates are.
editor-core: 3,572 builds, 3,259 at the nominal (1,841 tests reach a top-level f64 eval).
- Sym<Interval> escalates at the nominal: 233 (7.1%). 90 of those also escalate at f64, so 110 (3.4%) are f64 decided with every node built. M13 (Interval): 2,394/11,028 (22%).
- Plain Interval, same tree and population: 316 (9.7%; 182 f64-clean).
- Standing differs from f64 at Sym: 39. Fillet 18 (SurgeryInvariant 'no spine-regularity token', no escalation logged; Interval builds all of them), Loft 7 (CarrierWeight/KnotNotAPoint, no escalation), Split 7, Measure 3 (MeasureUnsupported gap), Profile 2, Union 1, Datum 1. Interval: 27. M13: 246.
- First predicate (Sym): curve_pair_pose_parallel 126 (margin Invalid), germ_side 29 (a proven Zero a nonzero gate refuses), curve_carrier_gap 20, mate_chart_pole 15. chart_singularity_nearer (54 at Interval) and pcurve_span_covered (27) are gone at Sym.
Tour: 583 nominal builds. Sym escalates 3 (0.5%: cut plate's Subtract, curve_carrier_gap); Interval 42 (7%); M13 51/95 (54%). Standing differs at Sym 33 (all Fillet SurgeryInvariant), at Interval 1. Off nominal, the plate-verdict grid's 512 zero-width boxes all escalate (curve_carrier_gap) at both scalars.
Driven documents: 66 + 1; none of their builds escalate.
Next: items 2-5.
