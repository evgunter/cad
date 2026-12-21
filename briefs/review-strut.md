**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/strut-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9703, `embed/strut-departure`**, at the frozen head `e510a51dd3`:
```
git fetch origin embed/strut-departure && git checkout --detach e510a51dd3
```
- Its merge base with main is `7f1103df18`. Read the unit's own diff as `git diff 7f1103df18...e510a51dd3`; the branch also carries merges of main and of PR 9679, which is merged.
- It touches:
  - `crates/topo/src/injective.rs`: `on_vertex` and its callers `present_walls`, `leaving_edge`, `leaves_curve`, `curve_onward`, `leaves_line`, `lens_leaves` and `graph_read`; the doc of `SELF_INTERSECTION_CORNER_VERTEX`; the module doc's concessions paragraph; rows in `presentation_rows` and `focal_rows`;
  - `crates/sweep/tests/a_split_through_a_wrap_edges_vertex.rs` (the strut row) and `crates/sweep/tests/common/departure_floor.rs`;
  - one row in `crates/geom-brep/src/curve_pair/span_rows.rs`;
  - `.config/nextest.toml`;
  - two work items under `work/embed/`.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9703 --jq .body`; `gh pr` porcelain does not work here);
- both work items the diff edits: the strut's refusal at the shared section edge, and the item the diff adds;
- the module doc of `injective.rs` where it lists the presentation's ε concessions, and `rect_jet`.

**Terms.**
- ε is the tolerance (1e-9 m by default).
- A *corner* is where two edges of a face meet at a vertex. Each edge is read in the face's chart, in coordinates `[u, v]`.
- *The vertex concession*: the two edges' chart points at the vertex are taken as one point when the image distance between them is decided `Zero` at the site `SELF_INTERSECTION_CORNER_VERTEX`. That is an ε concession, not a reading. Taking two points as one when their images are farther apart than the site's threshold reads a corner that is not one. That can certify a separator that does not hold, which is a silent wrong `Embedded`.
- *The jet*: `rect_jet` encloses the chart's partials `(Φ_u, Φ_v, Φ_uv)` over a chart rectangle `R`.

**The change, in one line.** `on_vertex` measured the chart gap `d = a − b` as `|d_u|·S_u + |d_v|·S_v`, where `S` is each axis's speed bound over `R`. It now measures it as `‖Φ_u·d_u + Φ_v·d_v‖`, with the partials enclosed over `R`. That is never larger, and it is smaller wherever `d` lies along neither axis. So more corners are read as one point. The strut's unions are refused today and become `Embedded` in all 6 poses.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **The new measure bounds the image distance from above, on every chart.** For two chart points `a` and `b` whose segment lies in `R`, `‖Φ(a) − Φ(b)‖ ≤` the value `on_vertex` decides on. The argument: `Φ(a) − Φ(b)` is the integral of `J(γ(s))·d` along the segment, and the enclosure of `Φ_u·d_u + Φ_v·d_v` holds every point's value.
   - Check the argument as written in `on_vertex`'s doc. Does the integral lie in the box the interval vector encloses, so that the norm of the box bounds it? Does the code take the box's upper norm, or a middle value? Does `Margin::of(gap)` read the right end?
   - Check it at f64 and at Interval, on every chart kind the callers reach: plane, cylinder, cone (whose `u` speed varies with `v`; the doc says the cone's partials are enclosed at both slants), sphere, torus, a spline net with skewed axes, and an affine frame.
   - Does the segment from `b` to `a` always lie in the rectangle whose jet the caller hands? `present_walls` widens `cell` to the vertex; others pass `r` or `reach.jet()`. The doc concedes that the other edge's end may lie past `R`'s side by the gap itself. Is that concession stated and bounded, or does it hide an unbounded case? Is it new, or was it already there with the old measure?
   - A pair the code takes as one point whose true image distance is past the site's threshold is a MAJOR. Demonstrate it with a value.
2. **Nothing reads the old measure where the new one is meant.** Every former caller of `on_vertex` now passes a jet. `speeds(jet)` is still computed in `leaving_edge` and `leaves_curve` for other uses. Is each remaining use of the speeds one where a per-axis bound is the right thing? Is there a site that should have moved and did not, or one that moved and should not have?
3. **The strut is right.** Is `Embedded` the right answer for the strut's unions in all 6 poses? Check it by an independent reading, not by the certificate. For example, sample the section ellipse near the seam vertex against the wall and the brick top, and measure the true image gap at the vertex (the row says `0.78ε` to `0.96ε`). Run the strut row only if a claim needs it, and say if you do.
4. **The rows pin the measure.**
   - The skewed-net row: does it hold only where the cross term `2·Φ_u·Φ_v·d_u·d_v` is read? Would it go red under the root of the squares (cross term dropped)?
   - The cylinder row and the rounding row: what do they pin that the skewed one does not?
   - `departure_floor.rs` changed shape (`each_solid_refuses_departure` → `each_solid_is_embedded`). Does any row lose an assertion it had? Is a refusal row elsewhere now unpinned?
   - The `span_rows.rs` and `focal_rows` edits: are they forced by the change, and does each still assert what its name says?
5. **The pins cannot pass empty.** Re-run the author's mutants (the PR body defines each). Add your own:
   - the old measure (per-axis levered, summed);
   - the root of the levered squares (cross term dropped);
   - the norm read at the box's middle, not its upper end;
   - a caller handing the jet of `R` unwidened where it widens it now (or the reverse);
   - the cone's partials enclosed at one slant only.
   Report which rows go red, by name.
6. **Cost and filings.**
   - Time the new or edited topo rows alone in the gate profile. The bars are 0.25 s for an added or edited row (any row in a file the diff edits counts as edited) and 1 s for any row.
   - Is the strut row in the slow set with its time?
   - The diff files a case it does not reach (a curved review case, P2). Does the item say what was measured and no more? Is it a real gap, and is P2 right?

## Emphasis for the style lane

- **The argument at the site.** Does `on_vertex`'s doc prove the bound in a form a reader can check against the code? Is the concessions paragraph in the module doc still true of every concession the code makes?
- **One measure, one home.** Is the image-gap measure spelled once, or do callers rebuild it?
- **`injective.rs` is very large.** Say how much of it you read, and read the parts the diff touches in full.

## Runs

Reviewer runs are unique signal only:
- your own probes and mutants;
- the author's mutants, re-run on this head.

State each by its definition in your report, so anyone can re-run it. Your verdict rests on what you run yourself and on the author's listed runs, which you may spot-check. Hosted CI is read by the orchestrator.

How to run:
- **Builds:**
  - Use one `CARGO_TARGET_DIR` outside the checkout (`/home/user/review-target`). A cold build is 16 to 20 minutes, so build once.
  - Gate-profile builds of the sweep tests need `CARGO_BUILD_JOBS=3`, or the compiler is killed for memory.
  - One build at a time.
- **Long runs:** launch anything that outlives a 600 s foreground call `setsid`-detached, and poll it in the foreground. Never arm a waiter.
- **Scratch:** keep private scratch in `~/.local/share/cad-work/strut-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`. The topo rows: `cargo nextest run -p topo --lib injective::presentation_rows`.
- **rustdoc**, if you change or add docs on a probe: `RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" cargo doc --no-deps --document-private-items -p topo --all-features`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/strut-departure`.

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

Begin the report's first line with `STRUT REVIEW` and nothing else identifying.
