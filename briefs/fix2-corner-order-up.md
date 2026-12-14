**Second fix pass: corner-order-up (PR 9110), off the adjudicated union of both delta reviews.** The frozen head was `1e4d94b636`. R1 gave APPROVE-WITH-FIXES and R2 gave APPROVE; neither found a MAJOR. Below is what is TAKEN, then what is not and why. Each item names its source as (R1 …) or (R2 …). You are not given the reports; this brief is the whole of what you owe.

- **Standing discipline:** `docs/prompts/implementer-discipline.md`.
- **Gates:**
  - `scripts/gates/` whole, as `ci.yml`'s lint job runs it (`GATE_BASE` = main's sha);
  - rustfmt;
  - `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`;
  - the doc gate;
  - `work.py lint`;
  - geom-core's `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`, run with `--run-ignored all --ignore-default-filter`.

  A red is fixed at its cause, never by raising a pin or a list entry the change does not owe.

## TAKEN

### 1. The gap term's sign and size (R1 MINOR, demonstrated)

The mutant `gap_sign` (`at = slope_v − g″·gap`) is green on every committed row. In `the_rate_at_the_vertex_is_read_at_the_other_edges_end` the slope at the vertex is exactly zero, so a non-zero multiple of `g″·gap` of either sign passes. The row pins that a term is there, not that it is the right one.

R1's killing row is on `embed/corner-order-up-review-ef51be-delta` @ `c3d8124807`: `rv_the_gap_term_carries_the_slope_to_the_rims_end_with_its_sign`. In it, the curve's slope at its own vertex parameter is `−A·tan(gap)`, which excludes zero, and it is zero at the rim's end, half a zero along `u`. The head reads `alone`; `gap_sign` and `no_gap_term` read a run.
- Take the row only, renamed to this file's naming.
- Build `gap_sign`, show it red by name, and diff the tree clean.
- Add it to the body's mutant list.
- R1 also notes that `rim_off_the_curve` is an 80-line fixture whose only varied input is whether a gap exists. Where the two rows can share a smaller builder, do that.

### 2. The mean value premise behind the gap term (R1 NOTE, R2 NOTE, by inspection)

`OverGraph`'s doc (about `injective.rs:10575`) says the mean value theorem holds with "both points in the columns". Nothing checks that the other edge's end column lies in the cell's columns, over which `g″` is enclosed. `on_vertex` only holds that end within the band of the vertex, and a cell can hold the vertex at its column edge. `graph_read`'s fold-back arm checks exactly this hull (`within(vc, (a0, a1))`); the order-two arm does not. The miss is third order, but the kernel's enclosures are true enclosures.
- Either enclose `g″` over the hull of the cell's columns and the end column, or check the premise and give the order-two reading no answer where it fails.
- Say which you chose, and show that every order-two row reads as before.
- If a fixture can put the end column outside the cell's columns, pin it. If none builds, say so in the body.

### 3. Docs and the body

- **The unit row's "Built and measured"** (R1 MINOR, R2 NOTE) still says "topo: 18 walks on 13 rows" and "19,400 walks on 14 rows", and opens "Stacked on `embed/widths-as-signs`". Bring it to the body's figures, measured on `db7efda815`: 48 on 23, and 19,409 on 14. Re-measure anything you restate. The PR is on main.
- **The body's Reach** (R1, R2) says the curve readers' order two is asked "on a plane or a cylinder". The mutant list says only a plane reaches `leaves_curve`. Say which reader reaches which:
  - `leaving` reaches a cylinder (the radius-10 row);
  - `leaves_curve` reaches only a plane.

  For `leaves_curve`, give the reason both reviewers traced: on a periodic chart `reading_in`'s lean guard gives a straight angle no Curve reading. On a cylinder's `OnShared::Alone` path, `graph_read` takes `runs_on` → `curve_onward`. Both measured every `leaves_curve` let-through on the barrel and the support face at metres-per-unit in [1, 1 + 3e−15].
- **That reach is a production fact stated only in a test doc** (R1 style, `likely`): `the_depth_off_a_curve_is_carried_into_metres_by_the_charts_speed`. Put it at `leaves_curve`'s lever, as the reason `no_speed` is equivalent there. Nothing about soundness rests on it, since the lever is an upper bound either way.
- **The merge notes heading** names `8d5e9679d4` (R1). Name the merges this head carries.
- **Cost** (R1, R2). The body says "about 8% slower; the cause is not isolated". R2 measured the barrel at opt 0, on against off on the head: 477 s against 475 s. Measure on against off on the head, back to back on one box, and state the reading's own cost. If the 8% against `79b73784fd` is not the reading, say so and say what it is, if you can.
- **The must-refuse filing** (R1, `likely`). Add the reviewers' account:
  - the partner across the read edge must have a reflex corner at the vertex on its own surface;
  - with three faces at the vertex, its third edge then leaves along the read edge's own ray, or the two side faces are tangent there;
  - so a valid body of that shape refuses whole on tier 3 grounds, and only a pair asked alone can pin the arm.

  State it as argued for three faces and not proved for four or more.

### 4. Style (both, unless marked)

- **`line_away` as `Option<Sign>` end to end** (R1 `sure`, R2 `likely`). It is now minted from a `Sign` as ±1.0, carried as `Option<f64>`, negated as an f64 at the far corner, and turned back into a `Sign` by `if w > 0.0`. Carry one encoding of the direction. The far-corner mutant rows must stay red.
- **`OverGraph.at`** shares its name with the free function `at(..)` in the same expressions (`self.at * ha` beside `at(side * sign)`). Rename the field to say what it holds.
- **`ChartCurve::laps(t, shifted: bool, read)`**: a bare flag chooses what the fold computes. Two callers, `raw` and `derivative`, already exist. Carry the distinction in a type, or as two functions over one fold.
- **`leaves_curve`'s two onward tests** (R1 `likely`, R2 `unsure`): `straight_angle` at `t_v` (`…_CORNER_STRAIGHT`) and `on == Some(onward)` per piece (`…_COLUMN`). Each alone survives its mutant, and only both dropped are red. Either make it one test, or say at the site what each excludes that the other does not, and why both stay.
- **`shifted(start, k)`** is called twice in one expression in `leaves_curve`'s gap (R2 `sure`).
- **`leaving`'s order-two arm** is a match guard two nested `is_some_and` closures deep (R1 `unsure`). Unfold it if items 2 or 4 touch it anyway.

## NOT TAKEN

- **`leaving(.., order_two: Option<(Jet, Sign)>)` with one caller always passing `None`** (R2 `unsure`). An `Option` of a jet is the plain shape for "read at order two where a jet is given". Nothing is gained by splitting the function.
- **A killing row for `no_speed` at `leaves_curve` or for `guard_s_v`.** Both reviewers traced each as equivalent and could build none. Item 3 puts the reason at the site.

## Merge, then freeze

Main has moved past `5de68847c5` without touching `injective.rs` or the census. Merge main at the end, then re-run:
- topo and geom-brep whole, at ε 1e-9, 1e-6 and 1e-12;
- the order-two mutant table, with `gap_sign` added;
- the witness row and the barrel;
- every gate, the census included.

Push, and report with `send_message` to the orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`): the changed sections of the PR body, and the commits by sha. That head is frozen for merge; the orchestrator reads the delta itself. Put no trailer on commits. EMBEDCORNER's PRs 9069 and 9076 stay stacked on this branch: do not merge them.
