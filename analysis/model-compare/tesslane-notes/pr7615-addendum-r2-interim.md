PR 7615 addendum at 8851f0af83 (base 8c59af5f8e): INTERIM, 46 minutes in.

Verdict so far: APPROVE-WITH-FIXES. No MAJOR.

Rebuilt: the container persisted, so only the trees were rebuilt (head, and a base worktree). Same local instrumentation as before: a per-face log, a rounds log, and now a per-attempt trace and a join split-list log. Nothing committed.

Demonstrated so far:
- **`mesh` with its slow set (less `quadric_pair_sections`), ε 1e-9.**
  - Head 582/582; base 576/576; 0 census panics.
  - Per-face differential: no face lost.
  - Unchanged: walked, spline, and rectangle cone, torus and spindle faces.
  - No face moved without its boundary moving.
  - Chart lane, head/base triangles: cone 0.50, cylinder 0.75, sphere 0.51, torus 0.51.
- **F and G hold.** I re-ran my forced probe with the new seam (`first_guess_target`): 300 cells over 10 valid bodies (the seamed caps among them), ×1.5 to ×8 at 5 δ.
  - 283 mesh with `check_mesh` Ok; 17 refuse `CertificateExceeded`; 0 panics.
  - This head is clean on the cells that panicked under my earlier probe.
- **`BEYOND_THE_BOUNDARY` is right by my rounds log.** On the cut-wall row exactly four faces take one correction round: the bar 0.6 on two faces, and the two δ 1e-3 notch cells on one face each.
- **Mutants, whole `mesh`:**
  - correction off: 19 rows red;
  - firing on `Unresolved`: caught by `correction::tests::the_round_fires_on_exceeded_alone` (D holds, as a unit row);
  - `curved` skipping a point it cannot insert: only the strutted cap's row reds, as the PR says (R-C's premise holds).
  - **NEW MINOR: a correction round that also spends the fold count SURVIVES.** The mutant: `rounds.folds += 1` beside `rounds.corrections += 1` in `trimmed::TrimmedFace::attempt`. 0 rows red.
  - R-D's "the two budgets are two counts" is therefore held by no row. The own-budget assertion only shows that a correction does not need fold budget, not that it does not spend it.
  - The PR's "counted against the fold budget: 1 row" must be a different mutant, one that gates the correction on the fold count.
- **MINOR (PR body).** "Pins moved", the `rowless_cylinders` bullet, still describes the six-cell table: "six cells take the correction … two notches 2, comb 10, bars 10 and 8".
  - This contradicts the integration section's four cells and `BEYOND_THE_BOUNDARY`.
  - The forced-row bullet still says "the fold and shared-side budget".
- **NOTE (R-B).** `correction::point`'s doc still says "the side chosen is the one whose split lowers the reading". That is a stated effect the grid does not show.

Still running:
- the centroid mutant;
- `mesh` at ε 1e-12 and 1e-6;
- `sweep` (head build, then `snowman`, `spheres_crossing`, `tilted_sphere_pair`, `the_football_revolves` at 3 ε, and `bisector_nodes`, with attempt and split logs). These are for R-A (split list of the lat-68° cell) and R-D (face 6v1's trace);
- the join's chart-midpoint mutant on the three-face cells.

Full report in about 60 minutes.
