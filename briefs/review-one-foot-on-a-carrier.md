# Review brief: PR 9203, three feet on a carrier are one foot and one admission

- Unit row: `work/scalar/stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door.md`, the feet half ("What each check bounds and what its readers decide on", "Weighed (2026-12-13)").
- Implementer brief: `briefs/one-foot-on-a-carrier.md` on `scalar/briefs`.
- PR 9203, branch `scalar/one-foot-on-a-carrier`, FROZEN HEAD `d4ec31e2729f931bffb80d5f75e4f97eb7036601`. It is stacked on PR 9147 (`4c9c76dfdd`) and on PR 9200's door commit `331a833e0`. The unit's own diff is `git diff 331a833e0 d4ec31e27` (50 files). The PR body and the lane's report (PR comment 7680278327) are the implementer's claims.
- Tier: DUAL. Two reviewers read this same head concurrently, each in its own session, from this same brief. Neither sees the other's work: fetch no `scalar/review-one-foot-*` branch but your own, and read no `analysis/` branch except the one file named below.
- Ratified text: `crates/geom-core/README.md` DL5.2 as ruled on `[ev]` PRs 8145 and 9134 (a stored number is admitted by the residual of the equation it solves, inside the enclosure its search proved; a reader gets that enclosure's length as the reach; a further condition is a decision read at the admitted value, decided for every candidate), its "Float rounding" paragraph, DUAL-DESIGN DL1 (a dual's value channel is its base's), and DESIGN `[simple.conditioned]`. The designers' record the unit follows is `analysis/design-fork/stored-solved-values-whose-check-differs-in-kind.md` on branch `analysis/design-fork/stored-solved-values-whose-check-differs-in-kind`; read that one file and nothing else there.
- Rows go on your own branch `scalar/review-one-foot-<your label>`, pushed. Your commits carry no trailers, and your report names no model.

**What is moving under it, and is not yours to review.** PR 9147 (the ring composite's bracket) has a fix pass pushed and a build coming that changes how a searched root's `f64` bracket is read. In one of 9147's reviews, an exact-rational oracle put the model's root outside the composite's adjacent-float bracket on shallow crossings (5 to 56 bands, at large levers and sines of 1e-3 to 1e-5). The ruling being built: each crossing is first posed on its lever over a lower bound on its sine, against the rounding reach (the session box stands in for it today). A steep crossing keeps the adjacent-float bracket. A shallow one is held in a bracket whose ends are the residual's signs decided past the band, about `2Kε/s` long, with the slope decided of one sign across it. PR 9200 (the door) is in review too. Do not review either. Do say where this PR's search, enclosure or rows repeat 9147's shallow-root defect, or depend on today's door in a way that breaks when it changes.

## Claims to falsify

1. **The foot's bracket is proved, at every scalar the search runs.** `one_foot::search` reads `prove("curve_foot_bracket", sign_of(g(a)·g(b)))` negative, with `g(t) = C′(t)·(q − C(t))`, from a bracket that starts one ulp of `1 + |t|` wide and doubles until the proof holds.
   - At `f64`, is that sign read as real numbers, and posed first (the residual's lever against the rounding reach) as "Float rounding" requires? Or is it the f64 sign of a rounded product, which a shallow foot (`g′ = C″·(q − C) − |C′|²` near zero: a point near the centre of curvature, a carrier far from the origin) can get wrong?
   - Build the shallow cases against an exact or high-precision oracle: a point near a circle's centre, a large circle or cubic far from the origin, and a near-double foot. If the exact foot lies outside the stored bracket, that is a MAJOR. Say how far outside, in bands.
   - At `Interval`, is each end's sign an enclosure proof?
2. **`Enclosed::length` bounds the carrier's length over the bracket.** It is the bracket's width times `Curve3::speed_hi_between_at`, rounded up. Is `speed_hi_between_at` a bound over the whole bracket for every carrier kind (line, conic, NURBS, rational NURBS), or a sample or an endpoint maximum? An under-estimate is a MAJOR, because readers would decide for fewer candidates than the door admits. Measure it against an exact or `Interval` arc length.
3. **A sign change, not monotonicity** (deviation 1). The enclosure holds a root of `g`, but not provably the only one, and `g = 0` at the far point as well as the near one. Does the doubling ever swallow a second stationary point, so that bisection admits a different foot (a farthest point, or the other branch of a hairpin) from the one the seed and the old code chose? `the_seed_decides_which_stationary_point_is_the_foot` was rewritten "with the same two answers": check that it still pins the choice. Does the doubling terminate, and what bounds it?
4. **The held end.** Where `curve_foot_held_end` proves that the residual does not point into the interval, the answer is the interval's own end, held at `T`, with nothing to admit. Is that proof sound at `f64`, `Interval` and a dual? Is "nothing to admit" right under DL5.2: the end is a model value, not a searched one?
5. **At a dual, the foot is its base's** (DL1). Check:
   - the value channel bit for bit;
   - the tangent `−g_p/g′`, against a finite-difference or exact oracle on a curved carrier, not only the cubic row;
   - that `FlatSlope` is refused where `g′` straddles zero;
   - that no tangent is set to zero on any path, including the held end and the closed forms.
   - At `Dual<Interval>`, the tangent "encloses each member's `−g_p/g′` at the one number": is that the derivative DL1 asks for, or a different quantity? Say which.
6. **The readers that take the reach decide for every candidate.** `Foot::on_carrier` (`gap + reach` in the zero), the unadmitted seed refused as `curve_carrier_unadmitted`, `pair_section`'s window, `foot_along`, `within_span`, and `replace_face`'s `gap_within_eps_along` (within, past, straddle) and `read_ends`. For each, is the inequality the right way round, at the right scalar, with the reach in the right units (metres along against a gap in metres)?
7. **The readers that keep their present behaviour** (the PR body's table: `past_its_end`, `curve_pair::Span::read` and `place`, `re_ask_on_pair`, `must_carry_over_edge`, `set_edge_curve`, `split.rs` `tangent_piece`, `boolean/join.rs`'s readers). Each is justified as "the reach is ulps along". The arc-held rows show that the reach passes the zero at semi-axes of 1e6 to 1e9 m. Is there a carrier inside the session box where one of these readers decides differently for two candidates the door admits? If so, give the fixture and say whether it is a MAJOR now or a row owed. Is any reader missing from the table?
8. **What moved is what the body says, and no everyday body moved.**
   - Re-measure the 25 arc-held poses now refused, the hairpin row at `Interval`, `assert_straddle`'s upper reading, the `replace_face` revalue pin counts, and the rewritten `certify.rs` row.
   - Look where the lane did not: the python suite (`pncad-py`, build it at head and at base), editor-core's fillet and offset rows, step-import, the tour demo, and the 1e-6 and 1e-12 runs of the suites the feet reach (`geom`, `geom-brep`, `topo`, `sweep`).
   - Are the 25 refused poses outside the session box, or can a user reach one?
9. **The rows can go red.** Run the PR's mutant, then add your own:
   - halve `Enclosed::length`;
   - drop the reach from `Foot::on_carrier`'s gap, from the window, and from `gap_within_eps_along`;
   - set the dual tangent to zero;
   - let `curve_foot_held_end` answer the end without its proof;
   - admit an unbisected seed.
   A guarantee whose mutant stays green is unpinned.
10. **The bounds ripple** (deviation 3). There are about 80 signature-only `T: Decide → T: geom::StoresFoot` edits across topo and one in sweep, written before the ruling that `StoresFoot` is a supertrait of `ScalarLanes`. Should they be `ScalarLanes`, fewer, or as they are? Check whether any edited function's callers all hold `ScalarLanes`. Check whether the `Region`/`Paths`/`Legs` impl headers now exclude a scalar they used to admit.
11. **`StoresFoot` and `StoresCrossing` are "one rule in two crates".** Is that so, or do they differ in a way that matters (sealing, the dual's slope refusal, which scalars implement them)? Is `geom-brep`'s `probe` feature enabling `geom/probe` the right way to give `Probe` the impl?
12. **The sweep's blind spot.** The lane names a foot solved through a differently named jet. Look for one: a Newton or Gauss–Newton on a curve's distance or tangent residual whose result reaches `T` without the door, under any name.

Point the style lane at:
- `Foot`'s variants (model, admission with reach, unadmitted seed) beside `SplineFootAt` and `OnCarrier::On { reach }`: three shapes of "a foot and what holds it";
- `gap_within_eps_along` beside `gap_within_eps`: one decision in two spellings;
- the new place-taking evaluators (`ders1_at`, `speed_hi_between_at`) beside the curve's existing evaluators.
