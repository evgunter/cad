**Fix pass: corner-order-up (PR 9110), off the adjudicated union of both reviews.** The frozen head is `79b73784fd`. Both reviews are APPROVE-WITH-FIXES, with no MAJOR.

Below is what is TAKEN, then what is NOT taken and why. Each item names the review finding it comes from, as (R1 n) or (R2 n). You are not given the reports; this brief is the whole of what you owe.

- **Standing discipline:** `docs/prompts/implementer-discipline.md`.
- **Gates:**
  - `scripts/gates/` whole, as `ci.yml`'s lint job runs it (`GATE_BASE` = main's sha);
  - rustfmt;
  - `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`;
  - the doc gate;
  - `work.py lint`;
  - geom-core's `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`, run with `--run-ignored all --ignore-default-filter`.

  A red is fixed at its cause, never by raising a pin or a list entry the change does not owe. Name each probe's command and where its output lives, so a reader can re-run it.

Both reviewers left probe rows you may take as a starting point. They are on branches with no PR, and you take the rows only, renamed to this file's naming. Their mutant switches sit in production code, so none of those is taken:
- `embed/corner-order-up-review-ef51be` @ `8ef1aca0f6`: rows `rv_*` in `injective.rs` `presentation_rows`;
- `embed/corner-order-up-review-b6b71a` @ `3fade838d4`: `review_probe_*` rows, and the mutant script `review/corner-order-up/mutate.py`.

## TAKEN

### 1. Three parts of the reading that no row pins (R1 MINOR 1–3, R2 M1–M3; both demonstrated by mutant)

Each of the following mutants survives every committed row on the head. Add a row that turns each one red, build the mutant, name the row, and diff the tree clean.
- **`no_speed`:** `metres_per_unit := 1.0`. Pin it at each of the three readers separately:
  - `leaves_line`, at its held axis's speed;
  - `leaving` and `leaves_curve`, at `speed[0].max(speed[1])`.

  The reviewers' fixtures were a radius-10 cylinder and a radius-1000 cylinder with U held. A row through a chart slower than 1 m/unit and one faster both belong.
- **`far_not_negated`:** `present_line_corner` passes `line_away` un-negated to `FarCorner::leaves`, and `present_plane_corner` passes `1 − 2vx`. R1's fixture kills it: a line `(0.98,0)–(1,0)` between two tangent arcs bending onto its face side reads `Of` on the head and `Local` under the mutant. A single tangent end does not kill it: the cell is then read with that end as the corner. No row on the head reads order two at a far corner at all.
- **`no_onward_leaving`:** the `column_advance(da) == Some(toward(..))` conjunct is dropped in `leaving`. R1's fixture: line `x = 1` from `(1,1)` down to `(1,0)`, the arc's own ray, sense flipped, arc shared. On the head all four cases read `Local(None)`, and under the mutant one reads `alone`. Under it, R2 found that a straight edge running back over the curve's own columns is read `Leaves::Face` and reaches `graph_read`'s fold-back arm. Say in the row's doc what that arm would then present.

Add all three to the PR body's mutant list.

### 2. A must-refuse body on the live path (R1 MINOR 4; R2 claim 4)

The program rule: a newly certifying arm lands with a must-refuse body on its live path, and a mutant of the new arm turns that row red. Neither reviewer could build one:
- profile validation refuses a self-crossing loop;
- a second solid's intrusion is cleared or refused by distance without asking a corner reader.

So `flip_side` and `no_depth` move no sweep body.

Try once, within bounded effort, to build a body whose straight-angle corner crosses beside the vertex by more than ε while sharing the edge. A hand-built B-rep is allowed, through whatever builder topo's existing must-refuse bodies use. If one builds, pin it refused and show it red (turned `Embedded`) under `flip_side` and `no_depth`.

If none builds, follow the precedent the torus carrier set on 13 Dec (`work/embed/log.md`, 04:01Z):
- the rule is met at production fixture level by the presentation rows red under `flip_side`. Name them in the body.
- File the body gap at P3 under `work/embed/`, with what you tried and why each attempt did not reach the reader.

### 3. Docs that the diff made untrue (R1 MINOR 5, 6; R2 M4–M6)

- **The three readers:** `leaving` (about `injective.rs:11748–11768`), `leaves_curve` (about 11890–11920), `leaves_line` (about 13854–13870) and `Leaves::Face` (about 11699) still say the side is read strictly at first order. They also say that no length or speed multiplies the reading.
  - Each doc now says both orders: where the rate is one strict sign, and where it holds zero at a straight angle, the order-two depth, levered by the chart's speed and decided within ε.
  - Document `leaves_line`'s new `line_away` parameter.
  - Correct `present_corner`'s step 1 ("strictly") and any other doc that cites the strictness.
- **The unit row's "Built and measured" section** (`work/embed/a-straight-angle-corner-…md`): bring it to the head. Then:
  - a general image and a projected net both read a box at a point;
  - the witness takes 50 splits;
  - restate the reach (18 on 13 / 19,400 on 14 / no verdict moving on main);
  - take `IsoArc` out of the kinds with a second-derivative form.

  Re-measure anything you restate.
- **`rate_rows.rs:977`:** "the harmonic, rim and iso line" becomes harmonic and iso line.
- **`side_at_order_two`'s doc** (R1 style, R2 S8) carries the argument at the site:
  - the Taylor bound η ≥ η(0) + r·s + b·s²/2, with minimum −r²/(2b);
  - `r` is a point read at the vertex's own parameter, and `b` is least over the piece;
  - the depth's units;
  - `metres_per_unit` must be an upper bound on the speed over the reach.
- **`order_two.rs`** (R2 S7): state what the caller supplies. That is `first` taken at the shared point, already checked to hold zero, and `metres_per_unit` an upper bound. `metres_per_unit == 0` today concedes any depth: refuse a non-positive or non-finite speed, at `depth_within` or at its callers, and add a row.
- **Unwrapped doc lines** at about 10413 and 14252 (R2 S9).

### 4. The reading's own signs at no named site (R1 style `sure`; R2 S3 `likely`)

The bend's sign, `τ_a`'s sign, `line_away` and the horn's `along` are read by raw `lo() > 0.0` / `hi() < 0.0` ladders, at about 10431–10437, 10459–10467, 12302–12312 and 13913. Every first-order sign in the same readers goes through `enclosure_sign_as(x, SITE)`.

This is the shape widths-as-signs is removing elsewhere, and this unit's own class sweep keys on those sites, so it cannot see these reads. Route each through `enclosure_sign_as` at a named site constant whose doc says what sign is read. The behaviour is unchanged: show it with the row set and the census at the same counts, or say what moved and why.

### 5. One guard, one bend, one fold (R1 style; R2 S1, S2, S4, S6)

- **The straight-angle onward/horn guard** is spelled three ways:
  - `leaving`: `column_advance(da) == Some(toward(..))`;
  - `leaves_curve`: `column_advance(ha·away) == Some(onward)` over the piece;
  - `leaves_line`: a raw `along.hi() < 0.0` at the point `t_v`.

  `onward` is also re-derived in `leaving` and `leaves_curve`, though `graph_read` already holds it. Make it one test where the readings allow it, or say at each site why that site differs.
- **η′/η″ over the graph** is written twice: `bends_off_graph` for a straight edge, and `leaves_curve`'s closure for a curve. The straight case is the curve case with h″ = 0 and h′ = d. Make it one function.
- **`ChartCurve::second_rate`** (about 9560) repeats `rate_from`'s lap-and-hull fold with the row call swapped, and `raw` (about 9449) is a third copy. Fold them into one function that takes the per-row box call.
- **`present_wall`'s `Jet`** (about 9975): its other edge is a parallel (d_v ≡ 0), so `leaving`'s onward guard never passes there. Remove the plumbing, or show a case where it is read.
- **The metres-per-unit lever** is the held axis's speed in `leaves_line` and the larger of the two speeds in the curve readers. Say why at each site.

### 6. `side_at_order_two` returns more than its callers use (R1 style)

It returns `Option<Sign>`, and all three callers ask only `== Some(Sign::Positive)`. A bend away still runs the depth's `decide`: 119,772 `Negative` against 8,406 `Positive` in the barrel row.
- Return early on a bend that is not decided onto the face, before the depth is decided.
- Change the return type if nothing else needs the sign.

Report the barrel row's let-through count and time before and after.

### 7. The vertex rate in the curve readers is not a true enclosure (R2 N1)

In `leaving` and `leaves_curve`, the rate at the vertex is `h_b′ − slope_v·h_a′`. There, `slope_v` is g′ at the read curve's own vertex parameter (`jet.at_vertex`, `th.t`), not at the other edge's end column. The two points differ by the `on_vertex` gap, so the "rate" encloses η′(0) only up to |g″|·gap·|h_a′|.
- The effect is second order in the gap, but the kernel's enclosures are true enclosures. Read `slope_v` over a set that holds both parameters (the reviewer suggests `slope` over `ts`), or bound the gap's term and add it.
- Show that every order-two row reads as before, and give the let-through counts on the sweep rows you re-run.

### 8. Rows that do not pin what they say

- **`a_depth_past_the_band_is_not_conceded`** pins 1.15 zeros. The measured threshold lies between 0.99 (read) and 1.01 (refused), from either end. Pin both sides of it, at 0.99 and 1.01, from both ends (R1 NOTE e).
- **"Not summed with `on_vertex`"** is pinned by nothing: every order-two fixture has a zero vertex gap (R1 NOTE d, built and surviving; R2 N3).
  - If a fixture with a non-zero vertex gap builds, add a row where the gap and the depth are each within ε but their sum is not, read as conceded. Show the `sum_gap` mutant red on it.
  - If none builds, say so in the body.
- **The tight row** in `rate_rows.rs` (R1 style `unsure`, R2 S10 `likely`):
  - compare each piece's box width against that piece's own steepest f‴, not the span-global one;
  - for the iso line, whose second rate is exactly zero, assert the box is exactly `[0, 0]` rather than any width ≤ 1.5.

### 9. Filings (R1 NOTE g, R2 N5)

`an-arc-rims-second-derivative-has-no-reader` says no reader's verdict depends on it. By `work/README.md`'s bands that is P4, so re-band it. Leave `a-periodic-charts-g1-corner…` at its band, with one sentence on why it is P3.

### 10. Small things (R1 NOTE c, R2 S11; R1 style)

- **`rv_circles`:** the unit circle inside a radius-2 circle, sense flipped, arc shared. The trace shows `leaves_curve` let through at order two, yet the cell is presented as a run. Say in the body why, in one or two sentences, from a trace.
- **`leaves_curve`'s order-two arm** calls `advances`, which has a side effect, after `side_at_order_two` inside a `&&` chain (about 11975–12006). Make the evaluation order explicit. Remove the `Cell` that two closures use to share `advance`, if item 5 has not already removed it.
- Put `struct Jet`, its `impl` and its users in one place.

### 11. The PR body

Add these:
- **Reach:** the reading is asked only where the rate's enclosure at the vertex's stored parameter holds zero, which is bit-exact tangency. An arc whose vertex sits at π or −π/2 has a rate of about ±6e−17 there, which excludes zero, so that arc is not read at order two. This is not unsound (R1 NOTE a).
- **Halving:** the curve readers' bend is enclosed over the cell's whole columns, so halving does not tighten it. This is a completeness point (R1 NOTE b).
- **Two defensive guards no row pins:** `rate_not_zero_check` and `s == s_v`. Each is the contract's scope, and Taylor bounds the depth anyway (R2 N2).
- **Spec deviations:** carry R2's list, including the three unpinned parts and "not summed".

### 12. Merge, then freeze

When widths-as-signs' fix pass freezes, I'll send you its head. Merge it then, reconcile, and re-run all of the following against it:
- topo and geom-brep whole;
- sweep's embedding modules (slow set, both scalars, default ε);
- the witness;
- the tour (at 1e-12, with the reading traced, as R1 ran it);
- the order-two mutant table (yours plus items 1 and 8);
- all gates, including the census.

Until then, work items 1–11 on the current head. Push, and report with send_message: the changed sections of the PR body (the whole body if more than three changed) and the mutant table. That head is the frozen head for the delta review.

## NOT TAKEN

- **Trimming the arc-rim filing's 60 lines of closed form** (R2 S12, `unsure`). Whoever picks it up needs the form; a filing may carry it.
- **`graph_jet`'s `(slope, second, sign)` tuple called twice and zipped** (R2 S5, `unsure`). Take it only if item 5 reshapes it anyway.
- **The tour on the base commit's binary** (R1). R1's traced tour at 1e-12 shows that no order-two reading is reached, so a run with the reading off cannot differ.

Report to the orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`) with `send_message`. Put no trailer on commits. Do not touch `embed/widths-as-signs`. EMBEDCORNER's PRs 9069 and 9076 stay stacked on this branch: do not merge them.
