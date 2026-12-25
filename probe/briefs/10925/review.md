You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10925, at the FROZEN HEAD `c3fe4302dcac218879045c93c4751e45329e278f`, against its merge base with main, `30637c0126c7e59618e89b9332d98893178bad8e`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel asks of every edge how its two faces meet there: they cross, they touch, or one in one place and the other in another ("mixed"). That is the edge's class (`crates/geom-brep/src/contact.rs`). Between spline walls it is proved from polynomials: the sine of the angle between the walls along the edge, in Bernstein form on each stretch, over the norms. For a line or a spline edge each wall is measured against the edge. An ARC rim was read off the row of control points that both walls hold, so it had a class only where the two rows were the same numbers. This PR reads it about the arc itself, by the reader that serves the others, and deletes the second reader. The new piece is `Bend`: a wall's row runs along the circle by a map that is, on each sub-arc, a quotient of two linear functions of the half angle's tangent.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/README.md`, clause C7; `crates/geom-brep/src/contact.rs`: the module docs, `EdgeCurve`, `Run`, `Bend`, `Place`, `EdgeSpans`, `stretches`, `net_pieces`, `on_plane`, `Regular`, `net_cover`, `plane_cover`, `contact_over`, and the identity and halving that PR 10606 added (`form_identity`, `Vanishing`, `Piece::point`).
- `crates/topo/src/edge_wedge.rs` (`walk_of`), `crates/geom-brep/src/edge_wedge.rs`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10925 --jq .body`, `gh api repos/evgunter/cad/issues/10925/comments`), and the rows under `work/` that it changes. The body's "Checks" are of an earlier head; hosted runs at this head: 51708593514 (geom-brep, topo, sweep at 1e-9), 51708609681 (geom-brep, 1e-6), 51708624884 (geom-brep, 1.37e-12), all green.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The algebra of `Bend`.** A wall's polynomials along its row, taken along the edge's stretch, are the wall's own up to a positive factor, coefficient `k` times `r^k`. Check it against an evaluation that does not use the code's forms: sub-arcs in end weights of their own, a row that runs the other way, stretches that cut a sub-arc anywhere, arcs from a hair to nearly a half turn a sub-arc, and a row in more sub-arcs than the edge or fewer.
2. **The factor is positive wherever a form is used**, decided at both ends, over a box for every member. Is there a reading that uses a form before that is decided, or one that compares two forms with different factors, or one that takes a factored form for metres? The author names each reader; find one that is missing.
3. **A class is what the walls do about the EDGE.** Two copies of the arc differ within the band. Where a wall's copy leans off the edge by up to the band, is the class still the class of the faces there, or could a touch that is in band be called a crossing, or the reverse? Compare with the angle sampled from the faces' own normals, on drawn pairs of walls: crossing, touching, mixed, and near each border.
4. **Over a box, a class that is given is every member's**: draw boxes of 1e-9 to 1e-1 and members in them, both walls moved together and apart. A box that says `Touching` over a member that crosses is the worst find.
5. **No class is lost or replaced against the merge base** except the lens blade's two rims that gain one. The author compared through the suites at 1e-9; draw pairs of your own on both heads, plane partners included.
6. **An arc rim whose body stores no image** is read by a derived one, certified once, kept for each caller of `walk_of`. Is what is kept the certificate of the image that is read, for that face and that edge? An arc image stated by the edge's description is certified on the spot: at every caller?
7. **The rows can go red** for what their docs say (`arc_rim_rows.rs`, `degree1_loft_slabs.rs`). Try mutants: `r` inverted, `r^k` off by one, the reversed row not reversed, the ends' decision skipped, the copies compared again.

**Weigh in the style lane:** Q1 (what of the deleted reader still lives beside its successor: `Posed`, `RowRun`, `RowSpans`, `span_row`; `EdgeCurve::Arc` beside the other kinds), Q2 (the proof at `Bend`: is it short enough to check, and does anything hold it but prose), Q4 (who still cites `rim_cover`, `rim_pieces`, "the row that both walls hold", or C7's old *Not yet*), Q5.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, the draws of claims 1, 3, 4 and 5 in `geom-brep`, and the mutants. Don't run whole suites. Certifying a wall's row over a box can take gigabytes where the row has a joint inside it (a known row): state such images, as the author's tests do.
- Reds that main has too: say so by name, and go on. `a_fillets_touch_on_a_cone_is_proved_over_a_box_of_any_width` and `a_touch_that_is_no_identity_is_left_undecided_over_a_wide_box` are red on main at 1e-6 and 1.37e-12.
- Main's `.config/nextest.toml` at this head does not parse for `scripts/slow_set.py`; that is cured on main since.
- Push rows and probes worth keeping to `review/arc-rim` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
