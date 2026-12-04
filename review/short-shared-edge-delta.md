# Review B, delta: PR 8126 fix pass (frozen head `acaf013eaf`)

**Verdict: APPROVE.** MAJOR-1 is closed. My loop probes, and new ones built to get round the fix, all refuse in a cell across the line and read in a cell that stops at it. Every one of them reads again when the edges are walked over `R` alone (ML). Nothing else is falsified. No MAJOR, no MINOR.

Probes are `presentation_rows::probe_b_*`, plus the new `probe_d_loops`, on `embedcorner/review-short-shared-edge-b`. Mutants are `REVIEW_M=ML|MR|M6|M7`. That branch is never merged.

What I ran (dev):
- topo `injective::`: 371/371 with the probes;
- the four mutants;
- the probes, unmutated and under ML;
- CI run 47225112108 and its kernel log;
- the measure branch's `fix/` and `frozen/` records.

## Claims

**1. MAJOR-1 closed: HOLDS.** At the head, the line corner walks `O` (`:8569`) and `O′` (`:8581`) over `walked = hull_of(R, cell)`, and reads its walls through `wall_past` over the same `(wx, wy)`.

| probe | cell across | cell at the line |
|---|---|---|
| my two loops, now the PR's rows | `Local` | `Of` |
| far `O′` looping in from below the cell | `Local` | `Of` |
| one-ended `O` looping in from above | `Local` | `Of` |
| periodic: the row's `O′` stored a turn back; `O′` from below a turn on; `O` from below stored a turn back | `Local` | `Of` |
| periodic: the whole far row, and the one-ended loop, with the cell a turn on (`u + 2π`) | `Local` | `Of` (at `7.23…`), where run |

- Under ML every "across" case above reads `Of`, so the hull walk is what refuses them.
- My earlier controls and claim probes (C0 to C4, the plane loop, two edges at `Q`) give the same answers as on `a76bfb7b57`.

**2. Class sweep: HOLDS.** Each site checked at its line:
- `present_plane_corner`: `y` holds the cell, and `x` folds the cell's range.
- `graph_read` / `leaves_curve`: `rb = (b0.min(g.lo), b1.max(g.hi))` (`:9989`) holds the cell's range, the column is the cell's (widened to the vertex), and `leaves_curve` walks over that `(x, y)` (`:10125`).
- `present_quadrant`: `x` and `y` are the hulls of the cell and `0` (`:9234–9235`).

None walks its edges over a smaller domain than its walls.

**3. The refactor changes no reading: HOLDS.**
- ML reds the two loop rows. MR reds `a_rulings_corner_refuses_a_wall_in_the_cells_part_across_the_line`. M6 and M7 red nothing. That is the PR's table.
- `corner_reach` keeps the near-end-first order. `FarCorner::leaves` takes the caller's path and passes `copies_read = false`, as both callers did.
- Census, from the measure files, not re-run:
  - `fix/` reads winding 14E 3R → 17E 0R and window 69 → 64 refused, as the first run and `frozen/` do.
  - `frozen/after-window` and `fix/after-window` are identical.
  - Of the first run's asks, one changes kind (`Budget` 2v1×7v3 → `Uncertified` 3v1×7v3). It changes in `before` too, so main moved it.
- Tour `fix/`: 82 of 85 `Embedded` on both sides, with identical verdicts.

**4. MINORs and style items done: HOLDS.**
- The unit row is `closed` (with `closed:` and `pr: 8126`), and its Resolution names `wall_past`.
- The P3 `present-walls-refuses-the-read-wall-images-far-end-in-reach` row exists.
- The P0 row says 16 asks, 15 of them moved.
- The oblique cut reads `cornered >= 10` (sweep test `:5093`).
- `far_corner`'s doc gives the three defences (closed `E`, a second edge at `V′`, `V′`'s refusal).
- The other items are in as listed: one `corner_reach`, the `lift` comment, `End::of` with its comment, the lens sentence, and the ruling row's fixture note.
- `work.py lint` is clean.

**5. CI on `acaf013eaf`: HOLDS.** Run 47225112108: kernel is red only on the cone-legs row (three eps rows) and on `a_cone_cut_out_through_its_base_…` and `a_nodes_corners_hold_and_its_lens_refuses` (slow set). The new rows, the band row (78 s) and the oblique cut pass. App, lint, corrupt input and the meter are green.

## Findings

None at MAJOR or MINOR.
- **NOTE-1 (unsure).** `rect`'s defences (`wraps`, `chart_regular(surface, y)`, `:8532`) are asked of `R`, not of the walk domain `hull_of(R, cell)`. With a parallel (`held = V`), the hull's `y` runs past the line into the cell, so `chart_regular` is never asked there. I found no chart where that part is irregular while `R` is regular, and a chart singularity would most likely fail the walk as `Local`.

## Style

Questions exercised: Q1, Q3, Q6 and Q7 over the fix diff; Q8 not repeated.
- **S1 (Q7, likely).** `corner_reach` returns a four-tuple with a generic `T` that the plane fills with `()` (`:8685`). The generic exists only to carry the line corner's `along`, and it is `#[allow(clippy::type_complexity)]`.
- **S2 (Q3, sure).** The loop rows assert `Local` in the cell across and `Of` at the line. Both can go red, and ML shows they do.
- **S3 (Q2, likely).** The comment "Only presentation rows reach this with a wall beside; no body row … does" (`:8584`) now sits over a test that runs on a wider domain, and nothing guards that measurement. This predates the PR.
