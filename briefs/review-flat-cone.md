**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/flat-cone-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9652, `embed/flat-cone-routed`**, at the frozen head `d74ad080b3d6723531f8317747d0fdf09377926a`:
```
git fetch origin embed/flat-cone-routed && git checkout --detach d74ad080b3
```
- Its merge base with main is `b33772d2e6535eff3f36ebe825580401a69e5e05`.
- The diff is `git diff b33772d2e6...d74ad080b3`. It touches:
  - `crates/geom/src/surfaces/along.rs` (new) and `surfaces.rs`;
  - `crates/topo/src/injective.rs` and `clearance.rs`;
  - `crates/sweep/tests/self_intersection_proves_injectivity.rs` and `.config/nextest.toml`;
  - row files under `work/embed/`.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9652 --jq .body`; `gh pr` porcelain does not work here);
- the row files the PR closes, edits or files;
- `docs/DESIGN.md`'s `[topology.tiers]`, the parts on a side, the order it is read at, and the departure.

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10).
- *The embedding question* (`topo::clearance::embedded`) presents each face's piece in a cell through a frame (`Presented`, an Affine map of the chart) and reads a separator's sign, rates and departure on it (`sign_on`, `rates_on`, `rate_on`, `centred`, `tied_read`, `plane_side`, `monotone`, `curving`, `cornered`, `Zero::Corner`).
- *A rate* here is a surface derivative along a chart direction dotted with a separator's normal n.

**The change.**
- **Before:** the readers took a world-frame box jet of the surface over a cell (S_u, S_v, the second derivatives as boxes in world xyz), then dotted it with n. A turned carrier widens each world box, so the dot is wide even where the true rate is known to 1e-15.
- **The head:** `Surface::<Interval>::jet_along(n, u, v)` dots each frame leg with n first and encloses each harmonic (`ArcWindow::extent`), for plane, cylinder, cone, sphere, torus and spindle. A spline or approximate surface returns `None`, and its readers keep the world path.
- `Presented::jet_along` routes it through the Affine map to every reader listed in the body.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **`jet_along` encloses the true rate, for every kind, over every cell.** This is the soundness claim; a miss is a silent wrong sign. Check each kind's closed form line by line against the surface's parametrisation:
   - the leg directions and signs;
   - which of cos and sin multiplies which leg;
   - the second derivatives (S_uu, S_uv, S_vv);
   - the cone's apex term and the torus's minor/major terms;
   - the spindle's singular behaviour;
   - a cell spanning more than a turn, or crossing u = 0/2π, or straddling a pole or apex;
   - whether `ArcWindow::extent` encloses cos/sin over the whole cell at Interval, outward-rounded.

   Then fuzz it yourself, independently of the author's fuzz row: random frames (including reflected frames, det = −1, if any are reachable), random n, random cells. Compare against a fine sample of the true dot at f64 with a margin, and against `Surface::jet`·n. A single sample outside the enclosure is a MAJOR.
2. **Every reader moved, and the framed reading is meant with the world one where both exist.**
   - For each reader the body lists, is the framed reading met (intersected) with the world reading, or does it replace it?
   - Is a meet of the two sound (both are enclosures of the same real number), and is the result's decoration kept?
   - Find every rate read in the certificate the sweep may have missed: grep for `jet(`, `rect_jet`, `jet_on`, `deriv_u`, `deriv_v`, `.normal(`, `Psi::rate`, `second`, and any rate read off a world box. Name each by file:line, with what it is.
3. **The spline fallback is exact.** Where `jet_along` returns `None`, does every reader take exactly the old world path? Is there a reader that treats `None` as zero, as empty, or as certified?
4. **The pins cannot pass empty.**
   - The author reports that the leg-sign mutant survives both body rows. Build a body row that kills it: a turned carrier where n is not parallel to the axis and the leg's sign decides a departure.
   - Re-run the author's mutants (leg sign, cos/sin swap, spline answered with zeros) and add your own:
     - the harmonic enclosure narrowed to its endpoints' values;
     - the second derivative's cross term dropped;
     - the meet replaced by the framed reading alone;
     - the Affine map's linear part transposed.
   - Report which rows go red, by name.
4b. **The two moved rows.** For `a_plane_side_undecided_over_a_wide_cell_splits_the_lens` and `a_side_on_a_meridian_reads_a_plane_through_it_off_its_closed_form`: is the new answer right, independently of the head's code (compute the true side yourself)? Is dropping the "centred does not read the side zero" assertion right, or did it pin something still needed?
5. **A crossing is never Embedded.** Build crossing bodies on turned analytic carriers (a cone, a torus, a sphere), at both scalars and in two poses, where the crossing is decided by a rate (a tangential touch growing to a crossing, a departure beside a shared edge). Re-run `a_base_tipped_through_a_cut_cones_wall_never_reads_embedded`. Any Embedded on a true crossing is a MAJOR.
6. **No body main certifies refuses, and nothing is silently slower.**
   - Run topo's, sweep's and geom's fast sets (`cargo nextest run --profile ci`) at the head against the base, and compare the failure lists by name.
   - Time the slower tour bodies the body names (lily_sepal, twisted_loft, twisted_duct_shadow_y) at base and head.
   - Time the new fast-set rows alone in the gate profile. The bars are 0.25 s for an added row and 1 s for any row.
7. **Filings.** For the closed row, the two retitled rows and the filed on_side row: does each say what was measured and no more? Is each band right by `work/README.md`'s definitions?

## Emphasis for the style lane

- **The argument at the site.** Does `jet_along`'s doc prove, per kind, that it encloses the framed rate? Could a reader check it against the code?
- **One spelling.** After the change, how many ways does `injective` read a surface rate? Is the world path now a fallback with one name, or scattered?
- **The test files.** Read `along.rs`'s tests and the sweep rows in full. Say what you did not read (injective.rs is very large; say how much of it you read).

## Runs

Reviewer runs are unique signal only:
- your own probes and mutants;
- the author's mutant, re-run on this head.

State each by its definition in your report, so anyone can re-run it. Your verdict rests on what you run yourself and on the author's listed runs, which you may spot-check. Hosted CI is read by the orchestrator.

How to run:
- **Builds:**
  - Use one `CARGO_TARGET_DIR` outside the checkout (`/home/user/review-target`). A cold build is 16 to 20 minutes, so build once.
  - Gate-profile builds of the sweep tests need `CARGO_BUILD_JOBS=3`, or the compiler is killed for memory.
  - One build at a time.
- **Long runs:** launch anything that outlives a 600 s foreground call `setsid`-detached, and poll it in the foreground. Never arm a waiter.
- **Scratch:** keep private scratch in `~/.local/share/cad-work/flat-cone-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/flat-cone-routed`.

## The report

Send it to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), in at most 200 lines, then end your turn.

**Never name your model**, in the report or in a commit, and put no `Co-Authored-By` trailer on a commit.

The report carries:
- a **verdict** on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings:
  - each claim above answered: held, falsified, or could not tell;
  - each MAJOR marked DEMONSTRATED (a red probe, a mutant gone red or surviving, a measured wrong value) or BY-INSPECTION;
  - for each finding, its defect class: code, test gap, contract or API, or doc or claim only;
- a **`## Style`** section in the form the style-lane document sets:
  - for each item: file and line, two to five sentences, and `sure` / `likely` / `unsure`; no proposed fixes; the long tail included;
  - say which of its questions you actually exercised;
- **spec deviations**: the ones the author reported, and any it did not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each scored 1 to 5 with one line of evidence;
- **what you executed** as against what you only read, and the wall-clock time the review took.
