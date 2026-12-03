# Review B — PR 8097 `embedcorner/tied-vertex`, frozen head `4b7bf86dd5`

**Verdict: APPROVE-WITH-FIXES.** The tie reading is sound in its main lines (detection
fail-closed at the band, second order at the shorter arm, horn sign about the outward
normal, the corner-arm shortcut), but one claim in the record is false (claim 8: the
roster row *is* red for `tied_vertex_*`, masked by main's earlier panic), and three
fail-open paths are left in the `Alike` / two-faces branch.

**Executed** (probe branch `embedcorner/review-tied-vertex-b`, dev profile, f64 and Interval):
unit probes `tied_vertex::review_b_probes::{p1_p2,p3,p4}`; mutants switched at runtime
(`RB_MUT`: `detect_ulp`, `order2_ulp`, `M2`, `M7`) over the 37 tie rows
(`tied_vertex::rows`, and `/tied|horn|kiss|cusp_corner/` in topo lib); the topo `all`
roster row, instrumented to list every violation, not just the first; CI logs of run
47091645583 (kernel job) and main's nightly 47043173611 at `4587b50c94` (an ancestor of
the merge base). **Not executed**: sweep `all` or `TIED_TRACE` (see claim 6), the tour,
whole-suite mutant runs, or any body-level construction for claims 3 and 5.

## Claims

1. **Detection fail-closed: HOLDS at the band, FALSIFIED below it (MINOR).** p1/p2, at both
   scalars: a sine 2·escalate is apart on a 1 m arm and tied on a 1 mm shorter arm (so the
   arm is the shorter one). A sine at escalate·(1+1e-6) is apart and at escalate·(1−1e-6)
   is tied. Opposite rays are not tied. But the **sense** is a decided-Positive test levered
   at the same arm. On a shorter arm below `band.zero()`, two sides along the **same**
   ray read `tied = false`, i.e. passed as apart (probe output "same ray on a sub-zero arm
   tied = false", f64 and Interval). In `ray_pair` that pair is then `TwoRays`, which feeds
   the corner shortcut. A body probably cannot reach this (an edge shorter than the band
   should be refused elsewhere as joinable or coincident vertices), but I did not find the
   check that refuses it: *unsure*. Three or more half-edges at a vertex: every pair
   `i<j` is read (`tied_vertex.rs` double loop), by inspection. Tangent from a rounded
   parameter: error ~1e-16 rad, far inside the band; not probed.
2. **Second order: HOLDS** by the unit rows and inspection. The arm is
   `x.extent.min(y.extent)`. The horn is read about `corner_normal` with the leaving side
   first, and Negative means `Slit`. Two faces' sides are read about `x × ŝ`, so the
   magnitude is positive by construction. Not probed: a horn on a curved face, NURBS
   sides, or a pole. By inspection, at a pole or any face where `corner_normal` is `None`,
   **or where it escalates** (`.ok().flatten()`, `tied_vertex.rs` `normal` closure), the
   horn is silently read as two faces' sides and the fact carries `horn: None`. That is
   disclosed for "no normal" but not for an escalated normal: *likely* a silent downgrade.
3. **`Alike` left to the census: FALSIFIED as stated; the residue is disclosed but
   under-scheduled.** Three ways a tie that is not a coincidence reads `Alike` and passes
   tier 3 with no fact and no refusal:
   - (a) **Third order** (κ_rel = 0, e.g. an ellipse and its osculating circle at a vertex
     of the ellipse). The PR files this as P3, and its own row says "the census reads no
     contact between two edges that share their vertex". So nothing at tier 3′ confirms
     *any* `Alike`. That contradicts the module doc and PR body ("the census's overlap,
     confirmed against records at tier 3′"). DESIGN `[topology.tiers]` makes a tie legal
     *only where jet-determinate*, so this is a known fail-open in the gate, and P3 looks
     low for that.
   - (b) **`Alike` acts on its Zero but is levered at the extent from below.**
     `extent.rs:580ff` says a reading that acts on its Zero levers at `edge_extent_sup`
     (or reads both bounds). Probe p4: for a circle arc of span 1.5π, `inf` = 1.707 while
     the reach from the vertex and `sup` are both 2.0, so the sagitta ratio is 1.37. A tie
     at that `inf` reads `Err(Alike)`, and at 2.0 it reads `Err(InBand(1.24e-9))`
     (DEMONSTRATED at the reading level). The window is narrow (within a factor of about
     1.4 of `zero`), so this is MINOR.
   - (c) See MINOR-2.
4. **The fact carries what the arm needs: HOLDS.** It carries `sides`, `ray`, `across`,
   `kappa_rel` (computed from the edges' curvature vectors at the vertex, not from a cell,
   which is spike item 4's need), `arm`, and `horn` (face and end), read through
   `Geometric::facts().ties(v)`. Two caveats. `kappa_rel` at f64 is a point value, not an
   enclosure, so the "enclosure" holds at the Interval scalar only. And
   `Tier3Facts::default()` is public, which is harmless.
5. **Corner arm: HOLDS by inspection; M7 reproduces.** `(Ordered(+),TwoRays,TwoRays) →
   false` and `(Ordered(−),…) → true` are right at first order. I did not build a body-level
   pinch the old reading got wrong. The PR's own argument says only invalid bodies reach
   it, so the change rests on unit rows only. The mixed cases (`Ordered` turn with one
   `Unread` side) fall through to first order on that side: *unsure* whether consistent.
6. **Nothing valid refused: UNSURE, not reproduced.** The trace branch
   `embedcorner/tied-vertex-measure`, which the PR body and the brief both cite, **does not
   exist on origin** (`git ls-remote` lists none), so the sweep tally (1002 / 48 / 0) and the
   topo trace are not reproducible from the record. CI's topo run is 4530 of 4531 at every
   eps (only the cone-legs row fails), which is consistent with the claim.
7. **Mutants: M2 and M7 reproduce** (M2 reds `opposite_rays_are_no_tie` and
   `a_small_decided_angle…`; M7 reds `a_tied_corner_holds…`). **One-ulp mutants at both
   strict decisions survive** all 37 tie rows: `detect_ulp` (the sine margin ×(1+ε)) and
   `order2_ulp` (the arm ×(1+ε)). No row sits at the band's edge. The rows test at
   2·escalate and the band's midpoint, which is a premise excluding the failing mode. I
   did not run the whole suite with the mutants (*likely* also green).
8. **Couplings: partly FALSIFIED (MINOR-1).** The RESTFRONT row is edited and its bullet
   struck, which is right. The `censusread`/`splitdoor` rows carry real residue, both
   callers of `wedge_holds_named` (confirmed by grep). The display count 14 → 15 matches
   the new at-rest `tie_ending`. The roster claim is false (MINOR-1).
9. **CI: HOLDS for the four kernel reds.** Cone-legs: `work/green/`. `offer_rows` (same false
   offer `neighbours_lifted_in_band … 5.5e-9`, verbatim) and `square_search`
   (`section_torus_square_wall_fold_half`, a fuzz seed) are both red on main's nightly
   at `4587b50c94` (eps 1e-6 job; the default-eps job was cut off by its budget before
   reaching them). Roster: main's red, but see MINOR-1.

## Findings

- **MINOR-1 (DEMONSTRATED): the roster row is red for this PR's own names, masked by main's
  first panic.** I instrumented `recourse_roster.rs` to collect every violation instead of
  stopping at the first. The census reads **no** `tied_vertex_*` name, so it reports
  `no name is decided under 'tied_vertex_' — a stale prefix`, plus
  `a site names the const 'TIED_RAY'` and `'TIED_SENSE', not declared a carrier:
  tied_vertex.rs`. The PR body's "red for the same names and not for `tied_vertex_*`" is
  false. Main's own list is also not what the body says. It has 4 homeless names
  (`edge_join_far_a_turn_on`, `edge_join_far_short_of_a_turn`, `ellipse_frame`,
  `spiric_frame`), 2 stale exceptions, and 7 other undeclared const sites. Whoever clears
  main's red then inherits this PR's. Fix: spell the names literally at the `decide`
  sites, or declare the consts as carriers.
- **MINOR-2 (DEMONSTRATED, unit): in the two-faces path an unbounded curvature reads
  `Alike` and passes silently, where a horn refuses.** `decide_tie` maps
  `(Unbounded, None) → Alike` so that an exact-zero parting (whose direction is NaN) can
  pass. That also launders a curvature vector that is `inf` or `NaN`. Probe p3 gives
  "two faces Err(Alike), horn Err(Unbounded)" for both. A zero parting should be decided as
  zero, not inferred from `Singular` (M9 shows the conflation is load-bearing).
- **MINOR-3 (DEMONSTRATED, reading): `Alike` levered at `edge_extent_inf`** (claim 3b).
- **MINOR-4 (BY-INSPECTION): the third-order hole is only P3** (claim 3a), a gate fail-open.
- **MINOR-5 (DEMONSTRATED, unit): an undecided sense on a sub-band arm reads apart** (claim 1).
- **NOTE-1:** the PR body's CI section lists interval, step export and viewer as green and
  tools as red. On run 47091645583 for the frozen head, all four are **skipped**.
- **NOTE-2:** the trace branch named in the record is absent (claim 6). **NOTE-3:** no row
  sits at the band's edge for either strict decision (claim 7).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q8 only for `tied_vertex.rs` (read whole) and
`validate.rs`'s new region; I did not read the whole of `validate.rs`.

- `validate.rs:~15677` — **the new rows were inserted between `wedge_holds_escalates_in_band_only`'s
  doc comment and its `fn`.** That row's doc ("Escalation fires in band and not otherwise…")
  now heads `a_tied_corner_holds_a_side_apart…`'s doc, and `wedge_holds_escalates_in_band_only`
  has none. *sure.*
- Q1: there are three policies over one `tied_germ_turn` Zero/Singular. `splitting/insert.rs:183`
  refuses both (`Coincident`/`Singular`), `boolean/vtxfac.rs:1894` reads Zero as `None` and
  refuses Singular, and `tied_vertex.rs` passes Zero (`Alike`) and passes Singular on the
  two-faces path. `ray_pair` adds a fourth: `Alike|Unbounded → Unread`. The
  `a-germs-second-order-sign-is-spelled-twice` row is about the sign, not this. Where else
  to look: `census/self_touch_curved.rs:326`, which reads a cusp corner one order down
  too. *likely.*
- Q1: two arms for "how far a side reaches from this vertex". The tie uses
  `edge_extent_inf` (the edge's diameter from below), while the corner arm's `side()` uses
  `cover::edge_reach_bounds` from the vertex (both bounds). The tie fact's `arm` and the
  wedge it feeds are levered differently. *likely.*
- Q3: the one-ulp survivors (claim 7) and the sub-band sense (MINOR-5): neither has a row
  that could go red. *sure.*
- Q4: the module doc's "two coincident edges are the census's overlap (tier 3′)" is
  contradicted by the PR's own filed row ("the census reads no contact between two edges
  that share their vertex"). One of the two is wrong. *sure.*
- Q4: `ray_pair`'s doc and `pinch_corner_errors`' doc say an `Alike` pair "at one vertex
  [is] the tied vertex's refusal". But `Alike` is precisely *not* refused
  (`tied_vertex_errors`). *likely* stale prose from the first pass, before `Alike` was
  left to the census.
- Q7: `wedge_holds_tied`'s `[RayPair; 3]` is positional (`(a,b),(a,d),(d,b)`), and the
  caller builds it as `[out_he,in_he,he]` with the order re-spelled in prose at both ends.
  A struct with named fields would hold it. *likely.*
- Q7: `Tier3Facts<T>`'s bound moved from `T: Copy` to `T: Real` (and `kept_via`'s) to carry
  one `Vec3<T>` field: a wide bound change for a storage struct. *unsure.*
