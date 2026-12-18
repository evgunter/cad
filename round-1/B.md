# loop-stops fork — designer B

## Recommendation (likely)

Both findings come from one defect: the projector's **settle test** is mis-posed. D1 and D2 are two symptoms of it, so neither a consumer rule nor a new kind of return is the fix. The answer belongs in the projector, and it has three parts.

1. **Settle on what the arithmetic can show, decided at `Interval`.** An iterate settles where the cosine test holds (the Book's ε₂, kept), **or** where, over the iterate's *one-float cell* (the parameter box from the float below the iterate to the float above it, clipped to the domain), the enclosure of the orthogonality residual f = S_u·(S − p) (and f_v on a surface) is finite and contains zero. At a domain end, that component must instead certainly point out of the domain (the one-sided first-order condition). This replaces both of head's other exits, the zero step and the cycle. Call it the **cell test**.
2. **A repeat is a stop, never a settle.** `ProjectionStop::Cycle` sits beside `Degenerate` and `Budget` and is read by (iv) through `read_stopped` like the other two. A repeat says progress has ended. It says nothing about where it ended.
3. **Fix two defects in the projector's step that the cell test exposes:**
   - *Surface:* at an active domain edge, take the constrained step (the free coordinate's 1-D Newton step) rather than clamping the coupled 2×2 step.
   - *Best iterate:* hand back the held iterate with the **least distance** rather than the shortest step.

Why: [simple.conditioned] says "a quantity that can vanish is a pose decided before anything divides by it". The cosine f/(|S_u|·|r|) divides by the distance |r|, which vanishes as the point comes onto the surface. At 300 m with a 1e-6 offset, a 1e-12 cosine asks for the tangential residual to 1e-18 m, against a coordinate spacing of about 6e-14 m: that is undecidable at f64. Base patched this with absolute 1e-13 exits, and head swapped them for the repeat. The cell test is the re-posing. It asks the question the iteration bullet allows: whether the spacing of floats ends progress, held exactly (one spacing of the parameter) and bounded by the `Interval` enclosure ("what must account for rounding is evaluated at `Interval`, whose enclosure is the bound"). It holds no count of spacings and no estimate.

## Premise check (§1)

- **D2 is not a consumer question** (sure). The run *can* settle at that pose. Only the test it is asked to meet is ill-posed there, so a consumer-side rule ("read the stopped foot at some band") would compensate for the projector's wrong question at 20 sites. That is a symptom treated downstream.
- **D1 is broader than cycles** (sure, measured on base). Head's "cycle of one" (a zero step after a clamp) settles at ends that are not minima, and so does base's `|step| ≤ 1e-13` after the clamp. In my re-run of the on-curve battery (4 curves × 3,999 points × seeds lo, hi, 0, 1), **base** returns `Ok` at a domain end more than 1e-6 m off its own point in **9,178 of 63,984** runs. The review's "Base: 0" does not reproduce under my count; perhaps a different filter. So the review's D3 worry about `spline_end_param` predates the PR.
- **The surface clamp is a step defect, on base and head** (sure, executed). On `store_rows`' saddle with the point (1.2, 0.5, 0.5), head settles at u = 1, v = 0.1516 by the zero step, where f_v ∈ [−0.05379, −0.05379]: not stationary along the edge. With the point (1.2, 0.5, −0.7) it returns the corner (1, 0) with f_v ≈ −0.08, where the distance falls into the domain. Main's code is the same shape (clamp, then `moved ≤ PROJECT_EPS_POINT`). The module doc's "the clamp pins the parameters" hides it.

## Evidence (executed, on `oneround/loop-stops-wip` `cee4d7e019` with the cell test behind an env flag; probe and patch in `~/.local/share/cad-work/loop-stops-fork-B/` on my box)

- **Curve battery** (the lane's 4 curves, off-curve 61² × 5 seeds, on-curve 3,999 × 4): the cell test passes on an iterate that is a local minimum of the distance (t ± 1e-6) in **every** interior or clamp case it accepts, every one of the 878 cycles at ≤16 floats among them. It **never** passes on any run whose exit is not a local minimum: 4,636 + 8,998 clamp-closed macro cycles, 18 + 25 interior macro cycles, 6,797 + 9,178 zero-step settles at non-minimal ends, 694 + 72 budget runs. It also rescues as local minima 1,547 clamp-closed cycles and 231 budget runs that pass through a true end foot. The cosine's own 1,977 off-curve non-minimum settles (stationary points that are maxima) are unchanged: base's behaviour, covered by the honesty doc.
- **Finding 2's runs** (the bump, 361 points, offsets 1e-12 … 1e-3 m and 1 m, shifts 0/100/300/400/1000 m): **every** run settles under the cell test, by iterate 3 at the latest. The settled (u, v) lies within 7e-13 of the planted foot at 1,000 m (2e-13 at 100 m). On head, 328–352 of 361 reach Budget at every far offset.
- **Suites with the cell test on** (repeats stop short; zero-step settles dropped):
  - `geom`: 774 of 778 pass. Red: the two overflow rows, which my probe let pass on an infinite enclosure (the finite-enclosure condition, added and re-run, fixes it); the far-surface row, which asserts that some run stops short (now none does: the point); and the jet-count row, whose count changes.
  - `geom-brep` targeted 75 rows, including the 7 that go red when repeats stop short, `rest_rows`, `implicit_chart_section` and `plane_nurbs_readings`: 74 pass. **6 of the 7** pass. The red one is `store_rows::a_candidate_off_the_chart_refuses_unmoved` (`NoFoot` where `Off` is expected), which is the edge-clamp defect above: the row's foot was never a foot. The active-set step is what it needs. That fix is not built or measured.
  - `step-import` 519: identical to head (the same 2 environment reds either way).
  - `topo`: not run to completion. The base run passed 20 minutes and I stopped it, so topo is unmeasured.

## The answers as final states

**R. Cell test + Cycle as a stop + active-set step + least-distance best iterate (recommended).**
- What it makes true: `Ok` means first-order stationary as far as the arithmetic can show (cosine or cell). A boundary `Ok` means a one-sided stationary point. A stop is a refusal read by (iv).
- Consumers: no consumer rule changes. `read_stopped` keeps its job for genuine stops: a point within the band of any surface point is on it. A best iterate read only at the band's Zero is best chosen by the quantity the band reads: hence least distance. Head's shortest step is a first-order claim valid only near a foot (review, style).
- What it leaves possible: `Ok` at a maximum or a saddle, as base and the cosine already allow, with the distance as the residual every consumer bands.
- Cost noted, not weighed: an `Interval` jet per iterate that fails the cosine. The projector gains one bracket read for selection, which the bounds gate and `from_bounds`' laundering note must admit. Reversible: the cell test is one predicate.

**C. Cycle settles only where its width is ≤ k floats** (the review's first option). It holds a count of spacings standing for the evaluation's error, which the iteration bullet forbids; with k = 1 it settles 155 of the 878 good cycles. It leaves finding 2 unfixed (no repeat ever comes), and it keeps the edge defect. Rejected (sure).

**S. Every repeat stops short; the consumers read the stop at the band** (the review's second option). Finding 2 stands: an off-surface point at 100–400 m cannot settle, and every off-surface consumer (the stand-off reading, seeds a micron off) refuses natural geometry. That is a new class under the PR 8299 condition. The 7 rows go red. Rejected (sure).

**P. The projection returns a graded result** (settled / stalled-at-best / stopped), and each consumer chooses. This represents "how settled" twice: in the type, and in a distance every consumer bands anyway. It pushes one projector question out to 20 sites, and it makes "stalled" a state no consumer can act on better than R's settle. Rejected (likely).

**B (head as is).** It returns non-stationary `Ok`s (MAJOR 1) and refuses finding 2's class (MAJOR 2). Rejected (sure).

## Ratified text (§2)

- No ratified sentence blocks R (likely). The iteration bullet ("stops on its own progress, read off its iterates… the spacing… a site may hold and compare exactly") and (iv) both read as R needs. A repeat is "progress ended": a stop named by its refusal, read by (iv).
- I'd propose one **clarifying addition** to "Float rounding", "Where an iteration stops", as a principle with its current means: *an iteration settles only where its target condition holds, or where the arithmetic cannot exclude it (today: the condition's `Interval` enclosure over the iterate's one-float cell); an end of progress (a repeat, the budget) is a stop.* Without it, "stops on its own progress" reads as licensing a repeat as a settle, which is how head read it. This is Ev's call. It would bind the other loops the sweep named (`settle_by`, `one_foot`) the same way.
- `PROJECT_EPS_COSINE`: keep it (unsure). R works with or without it; [simple.uniform] argues for the cell test alone. I did not measure the cell test alone; near-focal points, where Newton converges only linearly, may run to budget without the cosine.

## For the orchestrator

- **Claims I could not check:** the active-set step's effect on the store row and the suite (not built); the four-ε counts; the slow set beyond the rows named; topo; the CONESLOPE and ONECOPY projector rows (not read).
- The lane's `implicit_chart_section` probe at shift 300 settles by the cosine on the wip branch with or without the cell test. I did not reproduce the review's `branch_at` refusal there, so finding 2's body-level row is the review's figure and I have not checked it.
- **Off-question defect (sure; file under the PR's program):** both projectors' domain-end handling settles at points that are not one-sided minima (curve: a Newton step that points outward when c″·d + |c′|² < 0; surface: a coupled step clamped at an edge). It is present on main. R's part 3 fixes it; otherwise it needs its own issue.
- **MINOR 6's mutants:** under R the pinned facts change. Pin the cell test, the Cycle stop and least distance, each with a row: the parabola 2-cycle refuses; the 300 m micron-off point settles; the edge foot is stationary along the edge.
