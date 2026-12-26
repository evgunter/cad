# Review: `embedcorner/two-arc-horn`, PR 11444 (EMBEDCORNER, 2026-12-26)

**Frozen head reviewed: `af018d4374f5e17426d8c6edce2ced9f270ff961`.** It is a FULL review, against
`briefs/review-two-arc-horn.md` and `briefs/review-duet-common-1226.md`.

**Verdict: APPROVE-WITH-FIXES.** I found no MAJOR: the reading certifies nothing it should not.
I found **4 MINOR** and **7 NOTE**, plus 11 style findings. MINOR 1 and MINOR 2 are the ones that matter.

## Evidence base

- **Hosted probe at the frozen head**: probe.yml run 51950113611 on `embedcorner/review-two-arc-horn-probe-head`
  (the head itself), `-p topo`, default ε, `ci` profile.
  - Result: **6982 run, 6982 passed**, 1087 skipped (the slow set).
- **Local build**: one debug build of `topo`'s lib tests with env-switched mutants, on
  `embedcorner/review-two-arc-horn-probe-mutants` @ `18c964fddcf` (MEASUREMENT ONLY, not for merge). Each switch is
  inert unless its variable is set. The switches:
  - `TAH_OFF`: no tied horn, which is main's behaviour.
  - `TAH_MA`: `horn_tied` drops `past`.
  - `TAH_MB`: the tied first-order arm drops its `straight_angle` over the stretch.
  - `TAH_MC`: both tied arms ask no depth within ε.
  - `TAH_MD`: the PR's M3.
  - Fixture variants: `TAH_SWAP` (the tie stored `O` first, parting negated), `TAH_ALONGRAY` (the tie's parting
    along the ray) and `TAH_ALONE` (the vertex shared alone).
  - A printing test, `review_probe_verdicts`, records every case's verdict over three cell sizes.
- **The PR's own measurement**: the log of run 51917841158 (job 160517818856), downloaded and counted.

## Claims

| # | claim | finding | evidence | confidence |
|---|---|---|---|---|
| 1 | horn read as `E` alone in 8 poses, ratios 2 and 1.001, cells 6e-3 and 6e-6, either arc shared, tie true | **HOLDS** | DEMONSTRATED: the row passes, and the verdict table gives `alone=true` in all 32 horn cases | sure |
| 2 | reflex twin (tie true), tie away, no tie: not read | **HOLDS** | DEMONSTRATED: not read in all 96 cases. Each verdict is identical to the `TAH_OFF` verdict (`Structural` in 6 of 8 poses, `Local` in 2) | sure |
| 3 | osculating, recrossing, lean 1e-3, lean 1e-9 under a face-side tie: not read | **HOLDS** as worded | DEMONSTRATED. But the verdict moved from `Structural` to `Local` (MINOR 1). The recrossing ellipse **is** read in `NEAR_V` (2 of 8 poses) and `AT_TIP` (all 8). That is correct, because it recrosses at s≈0.033, outside both cells | sure |
| 4 | later pieces read from `V` over the stretch; sound by Taylor | **HOLDS** | BY-INSPECTION, see claim 11. The PR's reason for not reading at first order is overstated (NOTE 3) | likely |
| 5 | a tied horn not read is `Local`; untied and reflex twin go to `curve_onward` as before | **HOLDS** as worded, but incomplete | DEMONSTRATED. Untied and reflex-twin verdicts are unchanged. Undisclosed: tied-but-reflex and tied-osculating corners now move `Structural`→`Local` (MINOR 1) | sure |
| 6 | off a plane nothing changes; the existing rows pass | **HOLDS** | DEMONSTRATED: hosted topo 6982/6982, and locally 173 passed, 3 ignored in the PR's filter. BY-INSPECTION: `Leaves::Undecided` comes out of `leaves_curve` only `if tied`, and `tied` is false off a plane. The `bend_over` refactor of the order-two arm is the same expression | sure |
| 7 | gate+probe: all four witnesses fail, 384 unread corners, none on a plane, none at a refusing vertex, every kept horn `Cusp` | **HOLDS** | DEMONSTRATED from the run 51917841158 log: 4 FAIL, 384 `TAH unread` lines (all `notplane`), neither 10v1 nor 17v1 among them, 212 `tie3` lines (all `Cusp`). The measurement was taken on the gate alone, not on main merged with the gate as the brief asked. The PR discloses this | sure |
| 8 | main has no `present_quadrant` or `HornRay` | **FALSIFIED in part** | `fn present_quadrant` is on main (`origin/main` `injective.rs:20561`, since 475945fe3a4, 2026-12-03) and at the PR's merge base. `HornRay` is absent. See MINOR 4 | sure |
| 9 | no Co-Authored-By trailer | **HOLDS** | `git log origin/main..af018d4374f`: neither commit has one | sure |
| 10 | the tie's side is read by sign alone, and an undecided sign reads no horn | **HOLDS** | DEMONSTRATED. `TAH_ALONGRAY` (parting along the ray, so the rise holds zero) leaves the horn unread: the read row goes red, and the nearly-equal row turns `Structural`. `TAH_SWAP` (tie stored `O` first) still reads correctly | sure |
| 11 | `bends_onto_face`'s depth `η′²/(2·min η″)`, `η″` with `g″`, is a sound bound for any `R` | **HOLDS** | BY-INSPECTION: `η(t)=h_b(t)−g(h_a(t))` in `O`'s parameter. `rate` is η′ at `t_v` (`slope_at_end`), and `bend_over` encloses `h_b″−g′h_a″−g″h_a′²`, with `h` over the stretch and `g′`, `g″` over every column. The stretch's advance is one sign (`straight_angle`). So `O` runs monotonically from `V`'s column, and every point up to one in `R` has its column in `R`'s columns, where those enclosures hold. With η(0) within the conceded gap, η ≥ −depth on the stretch | likely |
| 12 | M3's survival is an equivalence | **HOLDS** | DEMONSTRATED that `TAH_MD` survives all 173. BY-INSPECTION that it is equivalent: the walk accepts only an initial run of pieces from `V`, all at one `rate`. So the stretch's least η″ is the least of the pieces', and its depth is the greatest of the pieces' depths, each already decided within ε | sure |

## Findings

### MAJOR

None.

### MINOR

**MINOR 1: a tie now overrides a decided first-order reflex, and an equal-curvature horn no longer refuses as it does
today (`Structural`→`Local`, undisclosed). DEMONSTRATED.**
- `injective.rs:18052` replaces the first-order reading of every piece wherever `tied`, so `leaves_curve` can never
  return `Reflex` there. `:18099` then turns the unread walk into `Undecided`, and `:22482` turns that into `Local`.
- The verdict table, with `TAH_OFF` against the head, in the 6 of 8 poses where main types `Structural`:
  - **lean 1e-3, lean 1e-9 and osculating**: `Structural` on main; `Local` at the head in `AT_V`, `NEAR_V` and `AT_TIP` alike.
  - **recrossing**: `Local` in `AT_V`.
- The two leans are decided reflex at first order (`η′(V)` decided onto `E`'s far side), and each leaning arc crosses
  `E` at about `s = 2·lean/κ_rel` ≈ `lean`, inside the cell (all but 1e-3 in `AT_TIP`). On main the reflex sign stands. Here it is deferred to
  every smaller cell, so a body splits round `V` to the floor before it refuses.
- This contradicts the principle `graph_read`'s line horn states at `:22390–22396` ("the decided sign stands against
  the concession").
- It also contradicts the implementer brief's letter: "a horn whose arcs part only past second order (equal
  curvature) refuses as it does today".
- Nothing is certified that should not be, so this is not a MAJOR. But the refusal's kind and its cost moved, and
  neither the claims nor the rows say so.
- The rows could not see it: see MINOR 3.

**MINOR 2: no row stores the tie `O` first, so `horn_tied`'s `past` is unexercised. DEMONSTRATED.**
- Every fixture tie is `edges: [2, 1]` (`two_arc_horn_rows.rs:214`), so `past = +1` always.
- `TAH_MA` (the side read with `past` dropped) **survives all 173**.
- With the tie stored `O` first and its parting negated (`TAH_SWAP`), the head reads correctly, and `TAH_SWAP` +
  `TAH_MA` reds three rows. So the code is right, but nothing holds it.
- Tier 3 stores "a horn's leaving side first", so both orders occur on bodies.
- The class: the same `parting_dir * past` read appears at `:10933`, `:19492` and `:21332`. Their rows' tie orders
  are worth the same check.

**MINOR 3: the negative rows assert only "not `E` alone", and two guards of the new arm red no row. DEMONSTRATED.**
- `two_arc_horn_rows.rs:364` and `:398` pass for any other outcome: a run, another zero, `Local` or `Structural`.
  That is how MINOR 1's verdict move went unseen. Claim 5's "refused as before" is pinned by no row.
- Two mutants survive all 173:
  - `TAH_MB`: the tied arm's `straight_angle(h.rate(a, stretch) …, onward.flip())` at `:18055` dropped. The per-piece
    `on` and `advance` probably cover it, which makes it a defence. The code does not say so.
  - `TAH_MC`: the depth within ε asked by neither tied arm. With exactly tangent circles the rate's enclosure is
    ~1e-16, so the depth can never matter in these rows.

**MINOR 4: the design question rests on a false premise (claim 8).**
- `present_quadrant` is on main (`origin/main` `injective.rs:20561`, since 2026-12-03). Only `HornRay`, the gate's
  horn arm in `present_quadrant` and its corner, is missing.
- So the "port that machinery to main" option is smaller than the PR presents it. The orchestrator should weigh the
  option on that basis.

### NOTE

1. **`graph_read`'s doc is stale (Q4, text stale, code right).** `:21992–22016` still says that a curved other edge
   is read as one run, `Structural` where its piece at the vertex runs back. It names only the line horn as read
   alone. The tied plane horn's new exits, `Face` alone and `Local` at `:22482`, are not in it. BY-INSPECTION, sure.
2. **`Leaves::Undecided` gained a second meaning (Q5).** The enum doc at `:17634` says "Neither is decided: the two
   edges may meet at first order". From `leaves_curve` it now means "a tied horn left to a smaller cell". The variant
   is shared with `leaving`'s straight edges, where `graph_read`'s line arm reads it in the old sense. BY-INSPECTION,
   likely.
3. **The reason for dropping the first order is overstated.** `:18050` and `:18124` say "its tangent lies inside
   the range `E`'s own takes over `R`, so the first order cannot sign it, at any depth". That is true where `O` is
   the flatter arc. Where `O` is the more curved one (`E` outer), a piece at `s` signs once `κ_O·s > κ_E·w`, `w` the
   columns' extent on the arcs' side. In `AT_V` with ratio 2, that is the far half of the cell. The from-`V`
   reading is sound either way. The claim is only used to justify *replacing* the first order rather than adding to
   it (Style S6). BY-INSPECTION (arithmetic), likely.
4. **The fixture doc is wrong.** `two_arc_horn_rows.rs:45` says `Leaning` "crosses `E` only past the cell". The
   leaning inner circle dips onto `E`'s far side and comes back across `E` at `s ≈ 2·lean/(1/r_O−1/r_E)` = `lean`.
   That is 1e-3 and 1e-9, inside every cell it is asked in except 1e-3 at `AT_TIP`. Both are true crossings, which
   is why refusing them is right. BY-INSPECTION, sure.
5. **The pose list differs from the PR body.** The body says "turned 0.8, 2.6 and 4.1; at 4.1 also a hundred units
   out". `poses()` has 4.1 only a hundred units out, not at the origin as well. That is still eight poses with the
   mirrors. Sure.
6. **One scalar only.** The brief asked for unit rows at both scalars. The rows are at `Interval`, and the PR calls
   that the presentation lane's scalar. I did not check whether `present_plane` has an `f64` path. Unsure.
7. **Local slow-set reds unrelated to the PR.** A local run including the slow set (stopped once the hosted probe
   answered) reds four tests outside the diff:
   - `boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn` and
     `splitting::lens_rest_rows::every_rest_of_a_sliver_beside_an_ellipse_or_a_spline_holds_against_the_closed_form`:
     red with `TAH_OFF` too.
   - Two `live::tests` source scans, which name files the PR does not touch.
   - `boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`: red under load,
     green alone at head behaviour.

   None of these is attributable to the PR.

## On the gate's `horn_beside` (asked; the orchestrator decides)

**Is the gate's first-order reading of later pieces sound? Yes.** In `embedgate/gate` `964c5cc`, `leaves_curve`
reads the piece at `V` at order two, under `straight_angle(…, onward.flip()) && horn_beside`. That piece stands on
the face side but for the depth. Every later piece must have `η′` decided positive with `g′` enclosed over every
column, so η only grows past the first piece. BY-INSPECTION, likely.

**It is weak.** Where `O` is the flatter arc (`E` the inner circle), `E`'s slopes over the columns always include
`O`'s own. So no later piece ever signs, and the gate reads such a horn only where `O`∩`R` fits in the one unhalved
piece at `V`. Where `O` is the more curved, only pieces past `κ_E/κ_O` of the columns sign. The PR's from-`V` stretch
reads strictly more.

**Where they conflict when the gate merges main:**
- **Textually**: both rewrite the `(AtOrder::Two, Some(g))` guard and `leaves_curve`'s doc.
- **The side test**: the gate's is `parts_toward(tied.parting(), across)` against the chart axis across the column.
  The PR's is `horn_tied`'s rise against `g′` at `O`'s end. They agree in sign wherever the parting is square to the
  ray, and the PR's is the more robust of the two.
- **The unread exit**: the gate's is `None`, then `curve_onward`, then `Structural`. The PR's is `Undecided`, then
  `Local`.
- **The first order for later pieces**: the gate keeps it, and the PR replaces it.

Only the exit matters: whichever is kept decides MINOR 1's refusal kind, and gate rows pinning a kind may flip. The
gate row with a tie that lies (`O` bending past `E`) is refused by the PR's bend test too, by inspection. I found no
soundness conflict.

A merger could keep:
- the gate's `parts_toward`, which is already a home for the side test;
- the PR's stretch reading;
- the first order as an alternative for later pieces rather than dropping it.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. **Marked ★: the ones that matter most.**

- **S1 ★ (Q1)**: `horn_tied` (`:18138–18165`) is at least the fourth spelling of one test: `LensVertex::tied`, then
  `parting_dir · past` against an across direction, decided `Positive` at `DepartureSide`. The others are `:10933`,
  `:19492` and the `past` that `lens_leaves` builds at `:21332`. The gate already has a home for it, `parts_toward`.
  Sweep those sites rather than adding a fifth. **sure**
- **S2 ★ (Q1)**: `horn_tied` and the gate's `horn_beside` do the same job with different side tests and different
  Unread exits. The PR discloses this, but the merge will need one of them to replace the other (above). **sure**
- **S3 (Q3)**: see MINOR 2 and MINOR 3. Do the same tie-order check on the rows of the other three `past` readers.
  **sure**
- **S4 (Q2)**: `horn_tied`'s doc runs about 40 lines over a body of about 25. Much of it argues `leaves_curve`'s
  reading rather than `horn_tied`'s, the overstated first-order sentence included (NOTE 3). Both were written in the
  same commit as the code. **likely**
- **S5 (Q4/Q5)**: NOTE 1 and NOTE 2: `graph_read`'s exit list and `Leaves::Undecided`'s doc no longer describe the
  code. **sure**
- **S6 (Q7)**: I would not have *replaced* the first order with the from-`V` reading. I would have accepted a later
  piece that either one signs. The replacement loses the `Reflex` verdict (MINOR 1) and loses pieces whose η″ turns
  while η′ stays positive. Both are sound either way. **likely**
- **S7 (Q7)**: `tied` is computed eagerly for every curved corner, through `LensVertex::tied`'s scan of the vertex's
  ties. The gate puts it behind a `LazyCell`. It is cheap, but the gate's version is the better one. **unsure**
- **S8 (Q7)**: the tied arm is spelled twice:
  - the `First` arm with `stretch = hull(t_v, t)`;
  - the `Two` arm's `|| (tied && straight_angle(…flip()))` over `t`.

  On the piece at `V` they compute the same thing, so the `Two` arm only ever re-reads what the `First` arm already
  refused. **likely**
- **S9 (Q6)**: there are three deferrals:
  - "The pose sensitivity of the straight-angle order-two read is inherited", with no row filed;
  - the vertex-alone half, left to the orchestrator's design question;
  - the main-merged-with-gate measurement, which was not taken.

  The row stays open for the second, which is a schedule. The first has none. **likely**
- **S10 (Q8)**: with this PR, a plane's horn read from a tie has three homes on main: `horn_graph` and
  `present_plane_corner` (line horns), and `horn_tied` (two arcs). Two more are on the gate (`horn_beside`,
  `HornRay`). Each argues the same Taylor bound in its own prose. The class is worth one look across all five. **likely**
- **S11 (Q3)**: `a_horn_of_nearly_equal_arcs_is_left_to_a_smaller_cell` asserts `Local` over `AT_V`. It does not
  assert that the same arcs are read in `AT_TIP` within that row. The read row covers that separately, so the
  "left to a smaller cell, *where it is read*" story has no single row. **unsure**

## Corrections to the dispatch

- **Claim 8 / the design question**: main has `present_quadrant` (MINOR 4).
- **Claim 3**: "not read" holds, but the brief's "refuses as it does today" does not. It is `Local` now (MINOR 1).
- **The row's census and this PR's probe disagree**:
  - The row's census, logged on the gate with main and PR 9827 merged, found the unread corners on plane faces.
  - The PR's probe, on the gate alone at `964c5cc`, finds all 384 on non-plane faces.
  - Both are probably right for their trees, since the gate carries `HornRay`. Even so, the PR's statement that "no
    witness moves by this row" holds only for the gate alone.

## Time

| what | wall-clock |
|---|---|
| waiting on the build slot | about 0 min for the build, up to about 10 min for the local full run |
| building | 6 min 41 s, one debug build of `topo`'s lib tests, seeded target |
| local test execution | about 3 min of rows and mutants, plus about 40 min of a slow-inclusive full run, stopped |
| waiting on CI | 30.5 min queued, then 8 min 45 s running, for probe run 51950113611 |
