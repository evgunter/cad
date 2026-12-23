# Review of PR 10026 (pcert/closed-seam-image), head d0b1c6058 vs merge base a835d55c0
    
    ## Verdict: APPROVE-WITH-FIXES
    
    No false accept larger than the band's zero was found. Two things need doing before merge: one corner where the closure gap is dropped (MINOR 1), and three pointwise readers the sweep missed that are neither fixed nor filed (MAJOR 1; the spec says "fix or file each").
    
    I did not read any other pcert/review-* branch. Probes are on `(review branch)` .
    
    ## Findings
    
    **MAJOR 1 — the sweep of pointwise readers is incomplete: three readers take a stored row's raw coordinates into `chart.ders` on the extension, silently. BY-INSPECTION (likely).**
    - `geom-brep/src/edge_wedge.rs:617-624` (`SideImage::at`) → `dihedral_side.rs:784` `chart_station_jets` → `chart.ders(u, v)`. Reached by check 4's wedge (`topo/src/edge_wedge.rs:44-80`, `validate.rs:9252`) and `rim_wedge.rs`.
    - `topo/src/sector_face.rs:528-546` → `chart_normal_beside` (`dihedral_side.rs:1051`): `chart.ders(u, v)` at the row's end, with no gate that decides the point onto the vertex (unlike `spline_outward_normal_at`).
    - `geom-brep/src/offset_meters.rs:1209-1220` (`window_normal_turn`): clips the row's chart box to the knot domain on the premise "the image lies on the chart, so in its domain". A box across the seam loses its part past it, so the turn bound is no longer an upper bound.
    - The PR's own topo fixture stores rims over `[-0.05, 0.3]` and `validate_geometric` returns only `VolumeUncomputable`, so the wedge and sector checks passed on those rows. On main these rows did not mint on a curved wall, so this change is what makes the readers reachable. The volume refusal currently stops the body finishing; once that lane reads the cover these are live with no tracker row.
    - `eval_in_cover` has exactly one caller (`pcurve_cache.rs:10807`).
    
    **MINOR 1 — the closure gap is dropped for a span that lies along a seam, on a domain whose length is not exact. DEMONSTRATED at the composite; masked at the certificate in my probe.**
    - `tensor.rs:694-699`: `cover_cells` uses the open rule first. With an inexact shifted break (domains `(0.1, 0.8)`, `(0.3, 1.0)`, `(-0.7, 0.4)`), a window `u ≡ d1` meets only cell 0 a turn up; `u ≡ d0` meets only the last cell a turn down. The other side is then charged at the span's two ends only (`tensor.rs:913-953`).
    - Probe `review_10026::probe_an_image_along_a_seam`: boundary rows meeting at every `v` break and 1e-7 apart between them. Bound 2.3e-14 against a scan of 5.2e-8 for the wall's own value at that knot-domain end (which `Surface::eval` and `eval_in_cover` read). On `(0, 1)` and `(1000, 1000.7)` both sides are read and the bound is 6.3e-8.
    - The comment at `tensor.rs:914` names this case ("or lies on it") and the code does not handle it. Module doc line 138 ("charges the gap where the curve meets it") is false here.
    - At the certificate (`probe_a_span_along_the_seam_of_a_net_that_crosses_it`) the envelope came out at the gap's peak, 3.0e-10, on both domains: the 32-point grid puts span ends on the seam. So reaching it needs a gap that is zero at every grid point. Size is at most the band's zero.
    
    **MINOR 2 — parts of the change are pinned by no row. DEMONSTRATED (mutants built and run).**
    Survived every row in `m5_pr7b_tensor_compose` (including my fuzz):
    - shifted break taken as a point instead of an enclosure — the spec's "a crossing parameter that is not exact is covered on both sides";
    - the extra turn each side in `cover_cells`;
    - either direction of `across_seam` alone;
    - the end values' hull with the other side (`at[e]`);
    - the `COVER_TURNS` guard.
    
    Survived `closed_seam_rows` + `a_closed_operand…` in geom-brep:
    - `placed_on_net`'s astride branch, both the `turns.contains(&0)` skip and the `.find(inside)` choice (a midpoint exactly on a seam returns before it);
    - the description door's placement (`stated.rs:213`);
    - `eval_in_cover`'s both-sides hull at `Interval` (only my probe reds).
    
    By inspection: the pad `env + 2·past` in `topo/src/props/quad_lane.rs:2109-2110` has no row; the geom-brep row checks only the returned number. Topo rows not run.
    
    **MINOR 3 — most of the mutant table's rows are in the slow set. BY-INSPECTION.** `.config/nextest.toml` adds seven of this PR's rows to the default exclusion (dense scan, across-seam certify, lifted copy, fit off placement, all three topo rows). They run per PR only when the diff selects them, and nightly otherwise.
    
    **NOTE 1 — the volume lane now refuses a case main answered rightly. BY-INSPECTION (unsure).** A trimmed face across the seam of a net whose boundary cell's extension is the next cell (the square tube with its seam mid-side, the tracker item's own example) had a correct volume on main by coincidence and is now refused. Not run.
    
    **NOTE 2 — the wide-window `+∞` is a cost guard, not a soundness one.** With it removed the bound stays valid and my fuzz ran for minutes. The module doc's "bounded by +∞" reads as soundness.
    
    **NOTE 3 — closure does not compare weights** (`spline_net_closes`, already filed). The composite stays an enclosure there because both sides' cells are read; I did not run a weights-differ wall.
    
    **NOTE 4 — new loud refusals (from the second sweep, not run):** a `Fitted` row off its placed copy is refused, not moved (pinned, disclosed); `split_cache` re-decides end joints when a child moves, so a `PinMiss` there now refuses the split.
    
    ## Claims
    1. **Enclosure:** holds in 4,112 spans of a per-span fuzz (six domains including `1e6`, `1e-3`, `7e3`-long and `1/3`-long; closed in u, v, both; up to ±3 turns; snapped onto seams and breaks and 1e-13 beside them; uneven rational weights; 1, 3, 16 cuts). Least bound/scan ratio 1.0000000000000013. 688 spans unbounded. Exception: MINOR 1.
    2. **Gap charged:** false for a span lying on the seam (MINOR 1). The ends-only argument holds otherwise.
    3. **Closure asked consistently:** holds by reading. Two composite callers, both through `chart_escape`; all readers ask `spline_net_closes` with the caller's band.
    4. **Placed copy:** `placed_on_net` and `off_placement` share `midpoint_past`. Joints go through `ChartPeriods::of`, the same closure rule. No row-versus-description equality found. The strut-tip joint kept in `split_cache` (`site.rs:334`) is stale only if the two halves were different copies — likely unreachable.
    5. **Check 3 reads the same chart:** `probe_eval_in_cover…` agrees with the net a turn back at 16 `f64` coordinates (on the seam, 1e-15 to 1e6 past, both sides) and encloses it at six `Interval` boxes, astride included.
    6. **Volume lane:** one `TrimChord` construction in src (`quad_lane.rs:2098`), `trim_past_seam` on every chord, iso included; rings on spline faces refuse; the rectangle lane takes iso rows only. The guard survives the merge by reading. See NOTE 1.
    7. **Sweep:** incomplete (MAJOR 1). Mesher: `tessellate` takes `&AtRestBody`, built only by `validate`; unreachable for a row definitely past the seam. A row past by an in-band amount is padded and does reach it.
    8. **Mutants:** re-ran gap-dropped (reds `a_seams_gap…`), no V term, raw seed, fit on the extension, rounding dropped (each reds its row). Mine: MINOR 2.
    
    Cost on open charts: one `Vec<CoverCell>` per channel per span in place of an index range; the seam loop is skipped. Not measured.
    
    Filed work: the volume, mesher and limb-3 items are filed. MAJOR 1's readers and MINOR 1 are not.
    
    ## Style
    Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 partly (did not read `pcurve_cache.rs` or `quad_lane.rs` whole).
    
    Most important first:
    - **Q2, sure** — `tensor.rs:913-916`: the comment carries the soundness argument and its "or lies on it" clause is the case the code misses.
    - **Q4, sure** — `offset_meters.rs:1209`: "the image lies on the chart, so in its domain" is a premise this PR invalidates. Class: search for other "in its domain" premises.
    - **Q1, sure** — four spellings of "take a coordinate back into the domain": `Past::wrapped` (`chart_cover.rs:101`), `ChartEscape::seed` (`certify.rs:1458`, `rem_euclid`), `cover_cells`' floor (`tensor.rs:669`), and the tests' `back`. They differ exactly at the seam.
    - **Q1, likely** — `cells_touched` and `cover_cells` are parallel locators; the second restates the first's rule in prose and the open-then-closed fallback is what fails in MINOR 1.
    - **Q1, likely** — two metres of one escape: `escape_meter` (`certify.rs:1475`) and `Past::over` (`chart_cover.rs:62`); two domain readings: `rectangle()` (inner ends) and `past()` (`knots.domain()`).
    - **Q1, sure** — the closed ring net and its knot list are written three times (`closed_wall`, `tube`/`doughnut`, topo's `wall`).
    - **Q3, likely** — `the_bound_dominates_a_dense_scan_in_the_cover` uses a far chord, so residuals are wall-sized; a missing cell can pass by luck. It did not red under five of my mutants.
    - **Q3, sure** — `an_image_is_placed…`'s "tie on the seam" cases return at `inside` and never reach the astride branch they name.
    - **Q3, likely** — `a_split_across_the_seam…` ends on `all(VolumeUncomputable | JoinableVertexAtRest)`, which tolerates a finding the doc does not explain.
    - **Q7, likely** — `chart_cover.rs:84`: a sup arm passed as `InfSpeed::new(self.arm.get())`.
    - **Q7, unsure** — `trimmed.rs:769`: the escalation is labelled `PropsCheck::Inventory`.
    - **Q7, unsure** — `closed_in` is a builder flag the caller must compute; nothing ties it to `spline_net_closes`.
    - **Q5, likely** — `chart_cover.rs:99`: "a coordinate that is no number" also covers a turn count past `i32`.
    - **Q5, sure** — `lib.rs`: `pub(crate) mod chart_cover` with two `pub use` items; `off_placement` stays crate-private while `placed_on_net` is public.
    - **Q6, sure** — MAJOR 1's readers and NOTE 1 are neither disclosed nor scheduled.
    
    Ratings:
    - Idiom and structure: 3 — one home for closure and for the escape reading, but a second locator and four wrap spellings.
    - Test quality: 3 — the gap, both-sides and lifted-copy rows red under mutants; eight mutants survive.
    - Doc and comment honesty: 3 — the PR body is candid about what does not finish; the seam-end comment and the sweep claim overstate.
    
    ## Spec deviations
    - Reported: none in the rule; the volume refusal is an addition.
    - Silent: the gap is not charged along a seam (MINOR 1); the sweep did not fix or file three readers (MAJOR 1).
    
    ## Executed
    - geom-core `--test all`, filter `m5_pr7b_tensor_compose`: baseline plus ten mutants. The wide-window mutant was killed after several minutes.
    - geom-brep `--lib`, filters `closed_seam`, `a_closed_operand`, `analytic_image_rows`: baseline plus eight env-switched mutants in one build.
    - Two read-only sub-sweeps (missed readers; same-copy assumptions); I confirmed the three readers by reading.
    - Not run: topo, sweep, any hosted CI, `flagged_census`. The PR's verification is local only, and its suites predate the last merge with main.
