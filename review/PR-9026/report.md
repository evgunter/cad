# Review of PR 9026 (`mesh-cert`): full review, single tier

- **PR**: 9026, base `main`, FROZEN head `6ee6ff9a97441732752f297f7c2bcdc0f201f837`.
  The checkout was at that sha (`git rev-parse HEAD`). The merge base is `f4e31c25f8`.
- **Row**: `work/oneround/the-mesh-certificate-reads-about-the-triangles-corner-and-charges-nothing.md`;
  filed alongside it: `work/oneround/the-winding-read-charges-its-normal-at-the-corners-distance-from-the-origin.md`.
- **Read first**: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`, `crates/geom-core/README.md`
  "Float rounding" (frozen head; the section is not touched by the diff, so it reads the same on main),
  DESIGN `[tolerance.recourse]`, the row, and the PR body.

## VERDICT: NOT-MERGEABLE-AS-IS

The soundness story holds. I found no certified triangle past δ + ε across 6 156 rows of my own,
base against head at ε 1e-9 and 1e-12. Nothing newly refuses: every row base refused at 1e-12
(84 of mine) meshes on head. The three retirements are complete. The one MAJOR is a cost:
the re-read restarts the **whole body once per tied face**, so a body with k equal features at an
n-gon δ takes k + 1 full passes. That is demonstrated at 12.5× on a 16-band shaft, and the gap grows
linearly in k. The fix is small: every face's lane has already run when the fold picks its first
refusal. The MINORs are a stale sentence in a ratified design page, two pins that do not exist
(the multi-face re-read, and the sphere's re-posing), and dead `pub` production code the re-posing
left behind.

## Findings

### MAJOR 1: the re-read costs one full pass of the body per tied face (quadratic in tied features). DEMONSTRATED. sure

`crates/mesh/src/tessellate.rs`, `tessellate_impl` (lines 437-452), and `read_once`'s fold
("The first refusal in arena order", around line 792).

The loop raises only the face that the fold reports first, `CertificateExceeded { face, .. }`,
and then re-runs `read_once` over the whole body. But every face's lane has already run in that
pass: the parallel map meshes all faces, and the fold only picks the first refusal. So a body with
k faces tied at δ takes k + 1 complete passes, where one extra pass would do. "Equal features at an
n-gon δ" is natural geometry: a bolt-hole pattern, or a grooved shaft. The PR body's "A refusing face
costs one more pass of the body" and "the passes are at most one more than the faces" are true, but
they hide that the bound is attained and that each pass is the whole body.

Probe: the grooved shaft below has k bands of radius 1 (plus k − 1 of radius 1.5) at
δ = 1 − cos(π/n). Run with `cargo test -p mesh --test all -- review9026_grooved --nocapture --test-threads 1`
on both trees, mesh at opt-level 2, the same box, run serially:

| k | n | base ms | head ms | head tris − base tris |
|---|---|---|---|---|
| 8 | 29 | 6.1 | 42.4 | +32 |
| 8 | 41 | 9.1 | 71.3 | +32 |
| 16 | 11 | 4.2 | 61.3 | +64 |
| 16 | 29 | 10.5 | 161.4 | +64 |
| 16 | 41 | 20.8 | 260.2 | +64 |
| 16 | 31 (no tie) | 13.8 | 11.6 | 0 |

That is +4 triangles per band, one more chord on each of its two rims, so every band was raised in
a pass of its own. Time goes from 15 to 42 to 156 ms as k goes 4 to 8 to 16 at n = 29: quadratic.
No answer is wrong, and nothing refuses.

### MINOR 2: `[mesh.winding]` still cites the retired certificate rule. sure

`crates/mesh/README.md`, `[mesh.winding]`, the bullet "Read where faces join the mesh":
"This is the same rule as the certificate's: what f64 cannot stand behind is refused, not
returned." The certificate no longer has that rule, because `Verdict::Unresolved` and
`RoundingUnresolved` are retired. The PR edited the line above it (the rename to
`validate::rounding_allowance`) and left this one. It is the doc that rotted, not the code, and a
re-wording caused by an approved code change lands with that change (CLAUDE.md). The filed row
quotes `[mesh.winding]`'s other sentences but not this one.

### MINOR 3: no row exercises a body with more than one tied face (the re-read's loop is pinned only at one face). DEMONSTRATED (mutant survives). sure

`crates/mesh/tests/sizing_theorem_rows.rs`, `a_face_read_past_delta_in_the_last_bit_takes_one_chord_more`
and `the_n_gon_far_from_the_origin_meshes_at_n_or_one_more_chords`.

Mutant M2 lets the re-read raise only one face per body
(`if !bound.is_nan() && raised.is_empty() && raised.insert(face)`). It **survives** all 33 rows of
`sizing_theorem_rows` and `split_rulings`. My grooved shaft (k ≥ 4, n ∈ {11, 13, 29, 41}) goes red
on it with `CertificateExceeded { face: FaceKey(7v1), bound: 0.040507026385502715, requested: 0.04050702638550263 }`.
"Each re-read raises a face not raised before … the passes are at most one more than the faces" is
the claim, and no row reaches its second iteration. A row the fix pass can lift:

```rust
/// **Every tied face is raised, not only the first**: a shaft of four
/// unit-radius bands at δ = 1 − cos(π/11) meshes with twelve chords on
/// each band's rims. Breaks if the re-read raises one face per body.
#[test]
fn a_body_with_several_tied_faces_raises_each() {
    let d = 1.0 - (PI / 11.0).cos();
    let mut pts = vec![Point2::new(0.0, 0.0)];
    let mut y = 0.0;
    for i in 0..4 {
        pts.push(Point2::new(1.0, y));
        pts.push(Point2::new(1.0, y + 1.0));
        y += 1.0;
        if i < 3 {
            pts.push(Point2::new(1.5, y));
            pts.push(Point2::new(1.5, y + 1.0));
            y += 1.0;
        }
    }
    pts.push(Point2::new(0.0, y));
    let body = revolve(ProfileLoop::polygon(pts), Revolution::Full).unwrap();
    let mesh = mesh::tessellate(&body, d, Tol::witness()).expect("four tied bands mesh");
    for patch in &mesh.patches {
        let surface = body.face_surface(patch.face).unwrap();
        for t in &patch.triangles {
            let tri = t.map(|i| mesh.positions[i as usize]);
            assert!(sampled_deviation(surface, tri, 6) <= d + Tol::witness().eps());
        }
    }
}
```

(With MAJOR 1 fixed, the same row can also count passes, if the fix exposes a counter.)

### MINOR 4: the sphere's re-posing has no row that goes red when it is reverted. DEMONSTRATED (mutant survives). likely

`crates/mesh/src/cert.rs`, `cert_sphere`'s last line.

Mutant M1b replaces `sagitta(r, circumradius, plane)` with the cancelling `r − plane`. It
**survives** every `cert::` and `sizing::` unit row (86 pass), `sizing_theorem_rows`,
`split_rulings` and `a_certified_mesh_is_within_delta_far_from_the_origin`. The new fuzz row
`a_certified_triangle_is_within_delta_anywhere_in_the_box` cannot see it: its oracle is
`8u · 2 · max(|w|, |p|)` (about 3e-12 at 900 m), far above the cancelling form's `u·r`.
The cylinder's twin mutant (M1, both forms reverted) **is** killed by the degenerate-triangle fuzz,
but for a different reason: a rounding-length side's apothem is garbage, and only the distance form
drops it. So what pins the sphere's conditioning claim is the PR body's prose alone.

A pin needs corners exactly on the sphere, or an extended-precision oracle. With corners stored at
their own rounding (`u·|p|` off the surface), the two forms agree to that same rounding. That is
also why the re-posing changes no answer outside the promise's "+ rounding".

### MINOR 5: `dist_point_triangle` and `dist_line_triangle` are dead production code, kept alive by `pub`. sure

`crates/mesh/src/cert.rs`, `dist_point_triangle` (line 89) and `dist_line_triangle` (line 197).

After the re-posing, no production code calls either one. `cert_cylinder` and `cert_sphere` were
their callers. They survive because a `pub` item in the `pub mod cert` is exempt from `dead_code`,
the exact hazard `lib.rs`'s own comment around line 306 names. Their docs still frame them as
the certificates' core ("Corners on a sphere about `p`, and the shadow of corners on a cylinder
about its axis ([`dist_line_triangle`]), are always this case…"). About 130 lines of careful
numerics, with fuzz rows of their own, now hold nothing up except the test oracle in
`tests/m7_nurbs_trimmed.rs`. This is Q1's "a second version that never fully replaced the first".

### MINOR 6: the PR body's "What moved" omits the sphere lattice. DEMONSTRATED. sure

The body lists the counts that move: 190 cylinder rows +1 chord, 1 cone row −1, and the
`split_rulings` ball. My sphere-tie battery puts δ on the sphere grid's own step,
`δ = 4r·sin²(π/4m)`, for r ∈ {1, 0.3, 2.5}, m = 3..48, at 0, 100 and 900 m. On it, **528 of 1 380
ball, hemisphere and band rows change triangle count at ε 1e-9**:

- balls: 144 rows, all down, −24 192 triangles, e.g. m = 10: 420 → 360;
- bands at ±45°: 144 down and 15 up;
- hemispheres: 63 down and 89 up.

All of them stay within δ (head's worst sampled ratio is 1.000000 to six digits, and nothing is past
δ + ε). They follow from the half-angle `sagitta_step`, which reads π/m at or above the step where
`acos` read it one ulp under. That is the same mechanism the body states for `split_rulings`, and
`[mesh.sizing]` allows it ("counted by its last bit"). It is not a defect, but the count claim is
incomplete for the class the battery did not hold.

### NOTE 7: `[mesh.sizing]` and the re-read

What the README states today: "**A count is the ceiling of a window over a step, with nothing
added.** No slack is added for rounding, and no ε is read." And "The step is a first guess, and
the certificate decides … where one reads over δ the lane adds a point there and triangulates the
face again." The re-read **contradicts the first bullet's letter** for a raised face: its curved
edges take ⌈window/step⌉ + 1. It **extends the second**: it is the same "certificate decides" cure,
run at edge level for the walk, which lays no point. A present-tense sentence is owed, either under
the count bullet ("a face whose certificate reads over δ is read once more with one chord more on
each curved edge") or as a third arm of "the step is a first guess".

That bullet is ratified design text, so whether the change is a re-wording that lands with the
code or a design change for Ev is a judgement call. I lean towards re-wording, since nothing the
clause decides (no slack, no ε) changes. I could not find the commit that wrote "with nothing added"
in this shallow checkout (`git log --all -S'over a step, with nothing'` returns only a STATUS
render).

### NOTE 8: corners off the surface (C1)

Both certificates now read the deviation under an on-surface model. For a corner η inside the
surface, `half²/(r + apothem)` reads about η less than the old `r − dist`. For a corner η outside,
it reads about η more. The old form read the stored triangle exactly. Every caller hands corners on
the surface or on a certified carrier: lattice nodes, chord points, correction points and the join's
split points are all `surface.eval` or `carrier.eval`. So η ≤ ε plus `u·|p|`, which is the crate's
stated slack and the promise's "δ + ε (+ rounding)". I found no caller with η past that. The
functions are `pub` with "assumes the corners are on the cylinder" in their docs, so an outside
caller can be handed a wrong-way answer silently.

Also, `axis_beside`'s doc ("The foot rounds once, at the corner's distance from `origin`") and
`cert_cylinder`'s ("nothing rounds at the corners' distance from the origin") overclaim. The foot
is a world point, so it rounds at its distance from the **world** origin, `u·|foot|`, which shifts
the whole shadow against the axis by that much. That is the same order as the corners' own storage
rounding, so it moves nothing outside the promise, but the sentence is not true as written. Confidence: likely.

### NOTE 9: the `sphere_face_widest_cos` cancellation (S4 second sweep)

`crates/mesh/src/sizing.rs:610`, `sphere_face_widest_cos`: `(1.0 − s.powi(2)).sqrt()` cancels as
s → 1 (a cap near the pole). It is a sizing first guess, and the correction decides, so it is not a
certificate and not this unit's. But it is a `1 −` cancellation that the PR's token sweep could not
match, and its second pass "did not read" it. Worth a row in the census. Confidence: likely.

## Per claim

- **C1** (cylinder and sphere never certify past δ; off-surface corners): **stands (executed)**.
  On my 6 156 battery rows and the grooved probes, no head mesh has a sample past δ + ε. The
  off-surface analysis is in NOTE 8: callers stay within the stated slack, and the certificate errs
  by η either way.
- **C2** (half-angle `sagitta_step` is the exact inverse and no worse conditioned): **stands (executed)**.
  It is exact in reals (`2ρ·sin²(φ/4)`). Against a 60-digit `decimal` reference over 4 000 draws,
  ρ/δ ∈ [1, 1e12]: the half-angle form's worst relative error is 1.05 u, and the old `acos` form's
  is 1.2e11 u. The f64 round trip `sagitta(step)` against δ is within 3.8 u.
- **C3** (the re-read terminates, takes at most one chord, never certifies past δ; cost): soundness
  and termination **stand (executed)**: `raised` grows strictly, and every emitted triangle is read
  by the verdict in its own pass, so no extra chord lands where the certificate does not read. The
  cost part is **falsified in substance** (MAJOR 1): the bound of faces + 1 passes is attained by
  natural bodies, and each pass is the whole body.
- **C4** (cone, torus, spindle and NURBS need no re-posing): **stands (read only)**. Their inputs
  are correctly rounded UV differences (Sterbenz, or ≤ u of the difference). `cert_cone`'s axis term
  sums `Sᵢ` of one sign, taken through `sin_between`. The torus's `|R ± r·cos φ|` and `|R − r|` can
  cancel near a horn or spindle lobe, but only inside a sup whose absolute error is `u·R·Δu²/8`,
  far under ε. I found no cancellation that the deleted `uv_scale` or `cone_scale` covered: those
  charged `2|x|/Δ`, which over-states a correctly rounded difference.
- **C5** (retirements complete, nothing newly refuses): **stands (executed)**. A grep over Rust,
  Python, stubs, guide and docs finds no reader of `RoundingUnresolved`, `rounding_unresolved`,
  `Verdict::Unresolved`, `ALLOWANCE_SHARE`, `position_scale`/`uv_scale`/`cone_scale` or
  `Eps::dominates` outside test oracles and historical `review/`/`probes/` files. Base refused
  84 of my rows at ε 1e-12 (`RoundingUnresolved`, grooved shafts 900 m out); head meshes all 84,
  and none goes past δ + ε. Nothing base meshes refuses on head.
- **C6** (leaving `mesh::validate`'s normal charges, and moving the constants): **stands (read only)**.
  `ROUNDING_ULPS` = 8.0, `rounding_allowance` and `coordinate_scale` are the same bodies, and all
  three readers (`normal_rounding`, `join::landing`, `UnresolvedWinding`'s message) keep their
  values. The filed row's quotes of `[mesh.winding]` are verbatim, though it does not quote the
  stale sentence (MINOR 2). Its battery figures are the implementer's, unchecked.

## Standing claims

- **S1**: stands. The diff deletes the certificate's charge. What it keeps is
  `validate::{ROUNDING_ULPS, rounding_allowance, …}` and `join::landing`'s stray test, both stated
  and filed (gate row moved `cert.rs` → `validate.rs`, `prod 1 re-pose`). New `f64::EPSILON` uses
  are test oracles with gate rows. Nothing touches `geom_core::running`.
- **S2**: stands. No class newly refuses on any of my rows (grooved 32 + battery 1 008×2 +
  sphere ties 2 070×2, at two ε). Head newly meshes 84 base refusals. Count movements: MINOR 6.
- **S3**: mutants M1 (both distance forms → cancelling) KILLED by the degenerate fuzz; M1b (sphere
  only) SURVIVES (MINOR 4); M2 (one raised face per body) SURVIVES (MINOR 3); M3 (raise line
  edges too) KILLED by both new `sizing_theorem_rows` rows.
- **S4**: the PR's token sweep cannot match a bare `1 −` cancellation or a hand constant. My
  second sweep looked for `acos`, `1.0 −`, `− cos`, `(1.0 + k·EPSILON)`, `MIN_POSITIVE` and
  `next_up/down` over every production half of `crates/mesh/src`. New finds: `sizing.rs:610`
  (NOTE 9). Re-found: `chart_table.rs:145` (U11's, disclosed).
- **S5**: CI run 48916800375 on the frozen head. `test (app)` is red on exactly one row,
  `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop`: main's clevis audit red, fixed on
  main by 42fc0310e3f, not this PR's. Lint, slow set ("the tests this diff adds or edits"), mesh
  budget meter, Python suite and viewer are green. Demos, tools and interval were **skipped by the
  change filter**, so the body's "demos clippy clean" is the implementer's local claim and the
  hosted run does not check it. A grep of `demos/`, `tools/` and `benches/` finds no use of the
  retired names. Locally, the full `cargo nextest run -p mesh` on head: 614 run, 613 passed, 1 failed, 4 skipped. The one red is `every_suite_file_is_aggregated`, caused by my own uncommitted probe module (`review9026.rs` declared without `#[path]`), not by the PR.

## Spec deviations

- The row says "and validate's normals read about the triangle's own corner and charge no rounding".
  The normals keep their charge. This is **reported** in the PR body and filed as a design row.
- The walk's correction, the re-read, is new behaviour the row did not name ("may read `Exceeded` and
  be refined where it refused"). It is **reported**. Its README sentence is not written (NOTE 7).
- The sphere lattice count movement is **SILENT** (MINOR 6).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8 (all). For Q8 I read `cert.rs`'s production
half end to end (lines 1-695).

1. **Q1. One sort, two copies** (`cert.rs:90-95` inside `dist_point_triangle`, and `in_one_order`
   at about line 300): the same `total_cmp` x-then-y-then-z comparator, written twice in one file,
   with the new helper not used by the old site. sure.
2. **Q1. The deleted charge re-appears as an oracle.** `cert.rs` tests' `oracle_rounding(scale)`
   is `8.0 * f64::EPSILON * scale`, the value of `validate::rounding_allowance`, and
   `position_scale` moved from production into tests verbatim. Two spellings of one number, now in
   different files with different names. likely.
3. **Q1/Q8. A second version never fully replaced** (MINOR 5): `dist_point_triangle`/`dist_line_triangle`
   beside the new sagitta forms. sure.
4. **Q2. The re-read's justification is longer than the code** (`tessellate.rs:425-436` and
   `types.rs:212-229`): two paragraphs argue termination and the one-chord bound for an
   eight-line loop. The argument is sound, but neither paragraph says that each pass is the whole
   body. likely.
5. **Q2. `axis_beside` and `cert_cylinder` docs overclaim** where the foot rounds (NOTE 8). likely.
6. **Q3. A weakened assertion**: `the_n_gon_far_from_the_origin_…` changed
   `matches!(.., OutsideSessionBox)` to `is_err()` for the 1e6 m body. Any error now passes,
   including a kernel defect at revolve. The comment cites a work row for why the error changed at
   ε 1e-12, but an `OutsideSessionBox | <the residual variant>` match would keep the row able to go
   red. sure.
7. **Q3. The new fuzz row's δ draw is monotone-weak**:
   `a_certified_triangle_is_within_delta_anywhere_in_the_box` draws δ ∈ [0.5, 1.5]·bound and tests
   only the certified ones. A certificate reading `f` short is caught only when δ falls in
   [bound, bound/f), so a 10 % short read is caught in about a tenth of draws. Its oracle is above
   every conditioning defect (MINOR 4). likely.
8. **Q3.** `a_certified_mesh_is_within_delta_far_from_the_origin` admits it cannot see a halved
   verdict. Then it pins sizing, not the certificate, and its name and the PR body's "Soundness"
   heading over-sell it. likely.
9. **Q4. Stale premise in a design page**: `[mesh.winding]`'s "same rule as the certificate's"
   (MINOR 2). sure.
10. **Q4.** `types.rs` `CertificateExceeded`'s doc says "this is a face still over δ on that second
    reading". A face's first reading can be the refusal reported when the second reading of a
    *different* face refuses on another variant first. Correct for the variant, but "second reading"
    is per face, not per pass. unsure.
11. **Q5.** `sizing.rs` `Eps`'s doc header "Why it lives in `sizing`, where nothing reads it" now
    says its consumer is the deviation probe alone, behind the `budget` feature. In a default build
    `Eps` is a type with one operation and no reader. The doc does not say that the default build's
    ε inventory is now carriers only. unsure.
12. **Q6.** NOTE 7: a re-read that changes what the `[mesh.sizing]` count bullet says is disclosed
    in the body but not scheduled (no README edit, no row). likely.
13. **Q7. Not how I would have done it**: the walk's cure lives two modules away from the walk.
    `trimmed::walk_face` refuses, `tessellate_impl` catches and restarts the body, and
    `compute_chords` grows an eighth parameter (`#[allow(clippy::too_many_arguments)]`) for a set
    that only the restart loop fills. A per-face retry inside the walk (re-chord that face's rims)
    would not re-mesh the rest of the body, but it would break the "chords computed once per edge"
    invariant, which is presumably why it went this way. That trade-off is not written down. likely.
14. **Q7.** `raised` is a `std::collections::HashSet<FaceKey>` named by full path at four sites
    (`tessellate.rs`, `chords.rs`, and test call sites ×7 with `&std::collections::HashSet::new()`).
    A type alias, or a `&[FaceKey]` (faces are few), would read better. The set is only
    `contains`-queried, so D9 is safe. likely.
15. **Q8.** The `cert.rs` module doc and `lib.rs`'s "two documented additive slacks" now carry the
    promise's "+ rounding" with no site that charges it. That is coherent with the charter, but
    `ROUNDING_ULPS`' old doc, which explained what "+ rounding" meant ("the worst overshoot measured
    … is half an ulp"), went with the constant's move, and nothing now says how large "+ rounding"
    is for a certificate. unsure.

## Rubric

- **Idiom and structure: 3.** The certificate re-posing is clean, well factored (`sagitta` beside
  its inverse, `axis_beside`, `widest_chord`) and well argued. The re-read is a whole-body restart
  bolted on through an extra parameter (MAJOR 1, Style 13), and the old distance helpers were left
  dead (MINOR 5).
- **Test quality: 3.** The two new tie rows are sharp: they go red without the re-read and on M3,
  and the degenerate fuzz kills M1. But the multi-face loop (M2) and the sphere's conditioning (M1b)
  are unpinned, one assertion was weakened (Style 6), and the new fuzz's oracle cannot see what the
  re-posing fixes.
- **Doc and comment honesty: 3.** The PR body is unusually thorough and its census corrections are
  right. But a stale ratified sentence was left (MINOR 2), the count movement is incomplete
  (MINOR 6), and the cost is understated (MAJOR 1).

## What I executed, and what I only read

Executed (own `CARGO_TARGET_DIR`s `/tmp/rv9026/{th,tb}`, a merge-base worktree; a `Compiling mesh`
line was confirmed before every run):

- Probes (`review9026.rs`, not committed), base against head:
  - grooved shaft, k ∈ {1, 4, 8, 16} × 8 values of n: 32 rows each, timed;
  - battery: capsule, ball, cone, apex cone and two tori at 0/100/900 m, n = 9..64: 1 008 rows ×
    2 ε × 2 trees, no change and no refusal anywhere (no ties were hit: it confirms the non-tie region);
  - sphere ties: ball, hemisphere, band, capsule and grooved shaft, r ∈ {1, .3, 2.5}, m = 3..48,
    at 0/100/900 m: 2 070 rows × 2 ε × 2 trees.
- C2: a 4 000-draw 60-digit `decimal` comparison of the two `sagitta_step` forms, plus the round trip.
- Mutants: 4 (M1 killed, M1b survived, M2 survived, M3 killed), each run on the PR's
  `cert::`/`sizing::` unit rows plus `sizing_theorem_rows`/`split_rulings` (and the far-origin row
  for M1b).
- The hosted run 48916800375, read job by job (the `test (app)` log in full for its red).
- `cargo nextest run -p mesh` on head (default profile): 614 run, 613 passed, 1 failed, 4 skipped. The one red is `every_suite_file_is_aggregated`, caused by my own uncommitted probe module (`review9026.rs` declared without `#[path]`), not by the PR.

Read only: C4's certificates (`cert_cone`, `cone_chord_sag`, `sin_between`, `cert_torus`,
`abs_radial_max`, `cert_spindle`), the NURBS lane's `grid.cert` call site, `join::split`/`held`/`landing`,
`chords::tighten`/`Schedule::of`, the memo path through `read_once`, the Python binding, stub and
guide diffs, and the filed design row.
