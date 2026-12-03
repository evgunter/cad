# EMBEDCHART — review: chart-image

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8050, branch `embedchart/chart-image`.
- **Frozen head**: `6186177aa7bf5a084f20482ae1bad1b3b9e36e19`.
- **Implementer brief**: `briefs/chart-image.md` and
  `briefs/trace-then-fix-common.md`.
- **Rows**:
  - `work/embedchart/curved-presentation-reads-plane-and-cylinder-images-only.md`
    (carrier; its "Decided" section is the design being built);
  - `work/embedchart/a-chart-images-rate-and-enclosure-are-each-spelled-twice-in-geom-brep-and-in-the-injectivity-certificate.md`.
- **Probe branch**: `embedchart/chart-image-review-<your letter>`.

This is the largest unit on the track. It moves every curved
presentation and every extent onto `geom_brep`'s reading of the stored
row. **No witness moved**, so the census cannot show an over-certifying
change by itself. Lean on fixtures, mutants and differential checks:
the old reading against the new, at cells where both read.

## Claims to falsify

1. **`Pcurve::rate_box` encloses `(u′, v′)` soundly over any
   `[t₀, t₁]`, at any scalar, for every image kind.** The kinds are:
   - harmonic, iso and arc rim;
   - spiric cap and wall;
   - focal (Kepler);
   - projected (per piece, chart channel gradients times the carrier's
     rate);
   - general (the quotient rule on rational Bézier stretches).

   For each, sample densely and check the enclosure. Push the hard
   cases: near a spiric's regime edge, a projected row near the cone
   apex or the sphere pole, a rational net with a weight near zero,
   and a focal image near `e → 1`. Check that every typed refusal
   (`OffRegime`, `ThroughSingularSet`, ...) fires where the formula
   would blow up, and not later.
2. **`ChartCurve` as the lifted row reads what the old per-kind code
   read, or a superset where it is sound.**
   - Run a differential at cells where both the old (`origin/main`)
     and the new reading present a harmonic or wall curve.
   - Any cell the new reading presents that the old refused must be
     sound. In particular, check `Form::Row` (no `psi`; signed only by
     a plane or the graph, by membership).
3. **The join (`ChartCurve::wind`) is sound.** It reads a closed
   edge's lap across the lift's joint as the same row moved by the
   deck element, with the turn count read within `JOIN_GAP = 1e-9`.
   - Build an open edge whose ends happen to be within 1e-9 of a whole
     turn apart.
   - Check the deck element's direction (`v_sign`) on a mirrored
     chart.
4. **The extent through `row_of` → lifted `chart_box` encloses the
   face.** A projected, spiric-cap, fitted or general bounded face now
   has an extent where it had `None`. Check it is outward, including
   at `Interval`, and that `Fitted` (no speed bound) is still refused
   or soundly enclosed.
5. **The refusal of a run past an undefined end holds.** A run past
   the end of a projected or NURBS row (`extends_past_span` false) is
   refused `Structural`. Check every path that runs a curve past a
   vertex: `through_of` and any other.
6. **`Frame2` maps a non-harmonic row into an affine frame soundly.**
   It is an interval combination of the two axes' boxes. Check the
   frame's origin and orientation.
7. **The `band` threading changed no decision silently.** Check each
   site that now takes `band`.
8. **The re-pin of
   `a_torus_folded_back_across_its_caps_plane_is_not_certified` is
   honest.** It now accepts `Split | Cusp`. Neither verdict
   certifies; confirm that, and confirm the filed false-wedge row
   describes the cause.
9. **The mutants go red.** There are 15. Write two or three it did not
   run, in `rate.rs`'s projected and general arms especially.
10. **The cost is acceptable and is not hiding a hang.** The fat bar
    went from 16 s to 152 s, and the spline row from 29 s to 332 s.
    Say whether any CI row now risks its time bar.

## Out of scope

- **The design question in the PR body** (may a corner read a row
  past its end?). It is with designers; this PR's answer, refusing,
  is the conservative one.
- `speed.rs` beside `rate.rs`, the PCERT residue: the orchestrator's
  call.
- GREEN's main reds.

Do review the drive-by doc-link fix in `geom-brep` briefly.
