# Delta review: PR 8062 fix pass (`b667d58cbb` → `a4e399dbdb`)

**Verdict: NOT-MERGEABLE-AS-IS.** There is one MAJOR, and the fix pass made it. Merging `above` into `walls_within` made the plane corner's wall check non-strict at the line whenever the cell's affine hull lies at `y ≥ 0`.
- A wall that crosses the line's continuation inside `R` is refused at `b667` and read at the head.
- The fix is local, and the tour does not notice it (walk V2 below).

Everything else the fix pass claims holds. The re-read widened row reads no wall at all (MINOR-1).

Line numbers are at `a4e399dbdb`. This branch inserts probe rows before `:20846`.

**What I ran** (debug unless marked; probes committed here as `presentation_rows::probe_*`):
- `cargo test -p topo --lib injective::` at the head: 314 green, plus the 3 probes.
- A **trace differential** of the fixture fix. Every `read()` result, every vertex refusal in `walls_beside` and every `walls_within` verdict, logged per test over all of `injective::`. Run at the head, and at the head with the old `quarter`/`ruling_corner` placement (`origin + dir`, lines only).
- Mutants M10a, M10b, U1 and U2, each over `injective::`.
- The probes at `b667d58cbb`, with `above` instrumented.
- `demos/tour` `embed_walk` in release:
  - at the head;
  - at V1: the plane corner on the ball's `Local` alone;
  - at V2: the head with the plane wall check strict at `y = 0`;
  - at main `75d106a07`.
- CI run 47050427226: its jobs and kernel log, through `gh api`.

## Claims

**1. The adjudicated items: HOLDS. "Nothing weakened": FALSIFIED, through claim 3.**
- M6/M7/M9 are kept under `the-far-end-filters-…-pinned-by-no-row` (P3), in the shape of the copies-scan row.
  - The account is B's parity reading.
  - A's seam probe has 1 use from `O` plus 2 from the seam, so 3 at `F`: odd, as stated.
  - Both `passes` comments now say that each guard stands for the other.
- M10's row reds on each line corner:
  - M10a (the ruling corner admits `far_end(e, v)`) reds "the ruling, its far end in reach", which reads `Of`.
  - M10b (the plane corner) reds "the plane's line, its far end in reach".
- Row (d) carries B's widened case. The shadowed `far` is now `admit`. A grep for `admits only|only the vertex|the one vertex` in the corner readings is clean.
- But the plane corner's strictness, which both dual reviews verified, is gone wherever the cell starts at the line. Their U1 mutants crossed the line.

**2. The fixture fix: HOLDS. The re-read row does not read its wall (MINOR-1).**
- The trace differential moves only the two rows the PR names:
  - The plane row's "`W`'s own far end in the cell": `Of` under the old placement, as A found. At the head it is refused on vertex `4v1`.
  - The widened row's `crowded`: refused on `6v1` under the old placement, a misplaced end of the wall, which was the accident. At the head it is `Of`.
- The widened row's `ringed` refuses on its own `7v1`. `corners_of_two_conics_…_at_random` differs only by its varying seed.
- `quarter` now places the ends of every curve, not only of lines. No other row moved.
- The re-read row's wall has `uses: Vec::new()`. `wall_paths` of a rim with no uses is `Some(vec![])`, so `walls_within` holds vacuously.
  - With no use, the same wall at `u = 0.95` or `0.93`, through the cell, also reads `Of`.
  - `probe_a_wall_with_no_use_is_read_wherever_it_lies`: the ruling row's `across`, which crosses the continuation, reads `Of` once its use is dropped.
  - So the row pins reach only, not "outside `R` and the cell".
- A production `Rim` has at least one use (`Rim::uses`, "the face's half-edges on it"), so this is not a soundness hole.

**3. One spelling: FALSIFIED for the plane corner (MAJOR-1). HOLDS otherwise.**
- The line corner's `walls_within(…, ChartCurve::clone, whole, r)` is the old inline `off` exactly.
- `alone` is `beside_of(.., None, ..)` and empty. That is identical to the old code, including a missing edge (`false`).
- The plane corner now reads `piece.local` through `corner_beside`. That can only add refusals, and the V1 walk is byte-identical to the head's.
- But the plane corner's `walls_within(…, (x, y), (x, (0, y.1)))` is not `wall_told(…, v.0 > 0)`:
  - `inside` is strict only where `r0 > c0`.
  - `y.0 = min(cell.lo, 0)`, which is `0` whenever the cell's hull is at `y ≥ 0`. Then `y > 0` is never checked.
- Not argued either: `above` refused a non-harmonic path (`_ => false`), and the new check reads it through `ChartCurve::in_frame`'s `Frame2` (NOTE-1).
- One-ulp mutants:
  - U1 widens `r` by one ulp on every side in `walls_within`. Red on the plane row and on `a_rulings_corner_with_a_third_wall_is_read_only_where_…`.
  - U2 sets the plane's `face` to `(x, (−5e-324, y.1))`. Red on the plane row.
  - Both are red only because those rows' cells cross the line.

**4. The merge of main: HOLDS.** The branch's diff against main touches no `End` site. Both `leaves_line` calls keep main's `End::of(o, c.vertex).ok_or(Local)`. `in_frame` is main's `ChartCurve::in_frame`. `far_end` re-spells `End::of` (Style).

**5. What moved: HOLDS.**
- The head walk is byte-identical to the measure branch's `walk-fix.txt` and `walk-ball.txt`: 82 of 85 hold, and `bench`, `bench60` and `bench90` read `Crosses (1v1, 8v1)`.
- Against `walk-after.txt` (`b667`), only `cutaway_above` (1079 → 1099) and `cutaway_below` (2173 → 2196) differ.
- V1 and V2 are each byte-identical to the head. So restoring strictness costs the tour nothing.
- Main `75d106a07` alone rose 1144 → 1169 and 2272 → 2295, measured against `walk-before.txt` (`3a83`). So the rise is main's.
- The drops from `F` stand: −70 and −99. No verdict moved.

**6. CI: HOLDS.**
- Run 47050427226 is on `head_sha a4e399dbdb…`.
- `test (kernel)` has one failing test, `ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation` (`left: 30, right: 29`), at default, 1e-6 and 1e-12. It is tracked in `work/green/` (`main-red-a-cones-circle-legs-…`).
- Lint, app, corrupt input and the meter are green.
- The slow `off_axis_sphere_bodies_…` is logged red on main at `work/embedchart/log.md:271`. I did not run it.

## Findings

- **MAJOR-1 (DEMONSTRATED at the presentation; BY-INSPECTION for a body). The plane corner reads a wall across its line's continuation where the cell starts at the line.**
  - `probe_plane_corner_reads_a_wall_across_the_continuation_from_a_cell_at_the_line` uses the plane row's `W` from `F` to `(1.05, −0.5)`, which crosses `y = 0` at `x ≈ 1.003`, inside `R`.
  - With the cell `v = (−0.02, 0.06)` it reads `Local`. With `v = (0, 0.06)` it reads `Of((0.98, 1.02), (0, 0.06))`.
  - At `b667` both read `Local` (`above = [false]`).
  - This breaks the reading's own premise, "decided at `y > 0` wherever it is in `R`" (`:7846`, `:7916`). The face lies east of `W` on both sides of `y = 0`, so it comes round the crossing. That is the shape the PR's M10 row calls unsound at a vertex; here it happens where no vertex list looks.
  - The coordinate-line corner has had the same relaxation, where the cell stops at the line, since `wall_within`'s `r0 <= c0` (`2375974a0`). `probe_ruling_corner_reads_…` reads `Of` in the cell `(0.95, 1.0)` and `Local` in the row's `(0.95, 1.03)`, at `b667` and at the head.
  - This is a class: every `wall_within` caller whose `r` side can equal its `cell` side, `beside_line` included. No row has a cell at the line, so the plane row's strictness assertion, U1 and U2 all miss it.
- **MINOR-1 (DEMONSTRATED).** `a_widened_line_corner_reads_a_wall_clear_of_it_and_refuses_a_lone_vertex` asserts a wall read through `walls_within`, but its wall has no use, so the check is vacuous and the row passes wherever the wall lies. The probe is in claim 2.
- **NOTE-1.** The plane corner now reads non-harmonic walls through `in_frame`'s frame, where `above` refused them. This is plausibly sound, but it is an unnamed behaviour change.

## Style

Exercised Q1, Q2, Q3 (mutants and the trace differential), Q4, Q5 (touched docs), Q6 and Q7. **Not Q8**: I read about 900 lines around the delta.

- `injective.rs:8226-8228`: `far_end` re-spells "which end of `o` is `v`", which `End::of` (`:413`, PR 8056) made one home for. It is also not fail-loud: with `v` on neither end it returns `ends[0]`, where `End::of` gives `None`. This is a fresh instance of a closed duplication. **likely**
- `:4346-4349` with `:8290`: whether "on the face side" is strict is decided by `inside`'s `r0 <= c0`, so it depends on where the cell happens to stop. Merging two spellings made the weaker one the rule, and nothing at the call site says strictness can be lost (MAJOR-1). **sure**
- `:7718`: `present_line_corner`'s doc cites [`wall_within`]; the code calls `walls_within`. **sure**
- `:8275-8290`: `frame: impl Fn(&ChartCurve) -> ChartCurve` is the identity (`ChartCurve::clone`, a clone per path) at one caller and a map at the other. That is a two-spellings seam carried as a closure. **unsure**
- `:22446-22452` (widened row doc): "an edge with no use on this chart, so its reach alone is read" and "read … ([`walls_within`])" share one paragraph, and the first concedes what the second claims. **likely**
- `wall_paths` (`:6359`): an empty `uses` gives `Some(vec![])`, so every `all` over it (`walls_within`, `graph_beside`) is vacuous. This is a class. **likely**
- PR body, "reads one exactly as the chart corner does": this reconciling prose for the merged rule states no strictness equivalence, and the equivalence fails (Q1). **likely**
- The tour walk cannot see MAJOR-1 (V2 is identical). Only a row whose cell's hull sits at the line can. **sure**
