# Review B (delta): PR 8097 fix pass, `4b7bf86dd5` → frozen head `8b3d551c95`

**Verdict: APPROVE.** Every undecided tie I could construct now refuses, typed. The corner arm reads the kept
tie. The roster is clean for this PR's names. The sweep tally reproduces exactly. One MINOR: the both-bounds
guard has no row with `inf < sup`. A lower-bound-only mutant survives the PR's rows, and my row reds it.

**Executed** on `embedcorner/review-tied-vertex-b` (tree = head plus probes, the trace and the roster
instrumentation; dev profile): unit probes `tied_vertex::review_b_delta::{d1..d4}`; runtime mutants over the 44
tie rows (`RB_MUT`); the census row; the roster row, instrumented to list every violation; the whole sweep `all`
with the trace patch from `tied-vertex-measure`; CI job 144410986593.

## Claims

1. **No undecided tie passes: HOLDS.** Every old probe now refuses: p3 (inf/NaN bend) `Unread` on both paths,
   horn or not; p4 (Zero at the extent from below, 1.707; in band at the reach, 2.0) `InBand` on
   `tied_vertex_parting`; an ellipse against its osculating circle `HigherOrder`, horn and two-faces; an
   Interval bend straddling zero `InBand`, an exact Interval zero `HigherOrder`.
   Other silent paths, by inspection: an uncertified carrier is skipped (check 2's); a corner with no normal is
   read as two faces' sides and still decided or refused. I found no silent path beyond `settle`. One NOTE: two
   **opposed** lines on a sub-band arm now tie (fail-closed), read `HigherOrder`, and `settle` passes them as
   `Coincident`, though they do not overlap. That is harmless, since a straight continuation is legal, but the
   exception's name is wrong there.
2. **The coincident-line exception: HOLDS.** It requires `x.straight && y.straight`, and an arc and a line alike
   still refuse (d2). Two lines along one ray from a shared vertex always overlap over the shorter one, whatever
   their lengths (d2: 1/1, 1/3, 1e-3/10, all `Coincident`). So the "do not overlap" case does not exist for
   same-sense rays, and the census owes a record.
   `census::records_by_carrier::an_overlap_with_one_shared_bound_is_owed_its_edge_edge_record` passes. Arc/arc
   alike refuses `HigherOrder` (row and d1).
3. **Detection fail-closed: HOLDS.** d3, f64 and Interval: same ray on an arm of 0.5·zero, and on an in-band
   arm, is tied. `old_sense` reds `an_undecided_sense_on_a_short_arm_is_a_tie` and d3.
4. **An escalated corner normal refuses: HOLDS.** The `normal_esc` mutant (Err → the two-faces reading) reds
   `an_escalated_corner_normal_refuses_the_tie`.
5. **Two faces' corners as one pair: HOLDS by inspection.** `tied_vertex_errors` reads every corner, refuses on
   any `Err`, and otherwise keeps the `Cusp` horn, else the first. I built no case.
6. **The corner arm reads the kept tie: HOLDS, with a caveat (UNSURE).**
   - `TieReads::ray_pair` uses the same `tied` call. Where pairs at one vertex match, it orders by `turn_of` on
     the fact. A refused pair → `Refused` → `continue`. Coincident lines and pairs at two vertex keys are read
     at first order, as the doc says.
   - Caveat: a horn's `kappa_rel` keeps only the in-plane component (`across = ±left`). So where the pair is
     also a second face's corner, `turn_of` about that face's normal reads only the first face's in-plane
     parting. Back to back (n' = −n) the sign is right. At another angle, the out-of-plane part of the parting
     is dropped. No body reaches it (claim 5).
7. **One-ulp mutants: HOLDS for both, FALSIFIED for "lower-only reds nothing by design".**
   - `detect_ulp` reds `the_detections_sine_at_the_bands_edge`, and `order2_ulp` reds
     `the_partings_sagitta_at_the_bands_edge`.
   - `order2_lower` (the lower-bound sagitta ×(1+ε)) survives all 44 rows. It survives only because every
     band-edge row sets inf == sup. There, a lower-only nudge turns a Positive/Positive agreement into a
     straddle, which is `InBand` either way.
   - With inf 1.0 and sup 2.0, and κ one ulp under the edge at inf (lower in band, upper Positive), the head
     refuses `InBand`. The mutant **passes the tie** (my row `d4_lower_bound_at_the_edge_with_a_wider_upper`
     goes red: `Ok(())`). The both-bounds guard is real, but nothing pins it (MINOR-1).
8. **The roster: HOLDS, and the escape is honest.** The violation list now holds main's entries only:
   4 homeless names, 2 stale exceptions, 8 undeclared consts, unlisted indirect sites, none in
   `tied_vertex.rs`; no stale `tied_vertex_` prefix; the census reads `tied_vertex_{ray,sense,parting,parting_straddle}`.
   The fix spells the names literally at the `decide` / `decide_agreed` sites, which is the honest fix.
   `decide_tie` → `read_tie` removes a `decide*` call whose first argument is not a name. Its names sit inside
   it at literal sites, so this is a rename, not a dodge. The `INDIRECT` rows moved from `wedge_holds_named` to
   `wedge_holds_tied`, where the closures now live.
9. **Re-measure: HOLDS.**
   - My sweep run: 2947 of 2947 passed. The trace has exactly 1002 lines: 890 `DECIDED`, 106 `COINCIDENT`, 6
     `REFUSED HigherOrder`. 4 of the refusals are `bool5r1_probes::probe_the_dimple_lune…` and 2 are
     `bool5r2…a_hairline_revolve…`, both moved rows.
   - The trace branch sits on `45fdcd69a`, not on the frozen head. The later code change (`7793458ea`,
     `direction_and_length`) is equivalent, and `03e1a92e8` touches a row only, so the tally stands (NOTE). Tour not re-run.
10. **The record: HOLDS, with nits.**
    - CI job 144410986593, head_sha `8b3d551c95df…`: kernel red only on cone-legs (3 eps), `offer_rows`,
      `square_search`, and the roster stopping first on main's `containment_test_gap`.
    - The new and re-shaped rows say true things, with two exceptions (Style): `a-face-tangent…`'s "parts at
      third order" and RESTFRONT's title.

## Findings

- **MINOR-1 (DEMONSTRATED): no row pins the both-bounds agreement in the second order.** An `order2_lower`
  mutant passes an undecided tie, and the PR's 44 tie rows stay green (claim 7). My `d4` is such a row.
- **NOTE-1:** opposed lines on a sub-band arm settle as `Coincident` (claim 1). That is harmless, but the
  exception's name and doc don't cover it.
- **NOTE-2:** the trace was taken on `45fdcd69a`. The head's later code delta is equivalent.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q8. For Q8 I read the whole of `tied_vertex.rs`.

- `tied_vertex.rs` (`settle` doc) cites
  `census::tests::an_overlap_with_one_shared_bound_is_owed_its_edge_edge_record`. The row lives at
  `census::records_by_carrier::…`. *sure.*
- `tied_vertex.rs` row `an_escalated_corner_normal_refuses_the_tie` ends with `let _ = Sign::Zero;`, a dead line
  that keeps an import alive. *sure.*
- Q1: `turn_of` re-spells `read_tie`'s horn call to `tied_germ_turn`, with bends rebuilt as `[0, across·left·κ]`
  from the fact. That is two call sites for one turn, one from jets and one from the fact, and they agree only
  while the fact keeps the full in-plane parting (claim 6). *likely.*
- Q6: `read_tie` maps `Ok(Sign::Negative) → Unread` on a margin built from a non-negative length. A codomain
  arm: *unsure* whether it can fire at Interval.
- Q4: `a-face-tangent-to-anothers-edge…` says an ellipse at the end of its major axis parts from its osculating
  circle "at third order". At an ellipse's vertex dκ/ds = 0, so the contact is four-point and the parting is
  fourth order. The row's "the third jets, at the arm cubed" shape would then read Zero there too. *likely.*
- Q4: RESTFRONT's row title still lists "two sides leaving along one tangent" as silent. Its body now says only
  the two-vertex-key case is. *likely.*
- Q3: every band-edge row puts inf == sup (MINOR-1). That premise excludes the straddle. *sure.*
