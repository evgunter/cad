**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/docbox-pair-chart-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9639, `embed/docbox-pair-chart`**, at the frozen head `381e0ee0fb3e14d00e7c52583154e1c282ee74f0`:
```
git fetch origin embed/docbox-pair-chart && git checkout --detach 381e0ee0fb
```
- Its base is `origin/main` at `00bcad53af2bea158c8fff6612e6efbdfef19b91`.
- The diff is `git diff 00bcad53af...381e0ee0fb`. It touches:
  - `crates/geom-core/src/{real.rs,sym.rs,sym/read.rs}`;
  - `crates/topo/src/{clearance.rs,injective.rs,pair_chart_rows.rs,side_reader_tilted_cap_rows.rs}`;
  - `crates/sweep/tests/a_slab_over_a_box_is_embedded.rs`;
  - `.config/nextest.toml`;
  - four row files under `work/`.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9639 --jq .body`; `gh pr` porcelain does not work here);
- the rows the PR files or edits, all of them;
- `docs/DESIGN.md`'s `[topology.tiers]`;
- the ratified principle "the lanes run at the pair" (PR 8421: find it with `git log --all -S'at the pair' -- docs crates/*/README.md`);
- `crates/geom-core`'s README on the read door and `Sym`, where it describes them.

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10).
- *The embedding question* (`topo::clearance::embedded`) asks whether a finished body's surface meets itself. It walks pairs of cells (chart rectangles) of pairs of faces, and presents each face's boundary in its chart (`injective`'s `present_plane` and friends).
- **`Sym<T>`** is a value carried with the expression that made it. A placed body is read across a family of members (here, a body over a document box at ± 0.1). *The pair* is the reading of a quantity once, through its expression, rather than as independent lifts of its parts.

**The change.** Main computes a plane line edge's chart image from points lifted one at a time (`d = p - origin`). A moving end is then read twice, independently, so the image is wider than any member's edge, and the walk spends its pair budget. The PR:
- adds `CertifiedEnclosure::door_bracket()` (None by default; Sym's override reads the value met with its expression's first-order enclosure, only where the read door opens);
- computes each line edge's chart ends and each vertex's chart coordinates in T, reading through the door (`Rim::pair_chart`, `Boundary::pair_vertices`);
- makes `Rim::plane_chart` the one spelling of a plane line edge's chart image. It meets the lifted image with the pair reading, and falls back to the lifted one if the two miss;
- moves six readers onto it: `segment`, `straight`, `chart_line`, `strip_rect`, `wall_paths`'s plane arm, and the convex-face-held-whole arm.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **`door_bracket` is an enclosure of every member.** At Sym, is the returned interval a superset of the quantity's value for EVERY member of the family, not only for the members the rows sample? Read `sym::read::bracket` and the first-order enclosure it meets:
   - Is the first-order enclosure's remainder bounded, and is it rounded outward?
   - When does the door "open", and what does a closed door return?
   - Can a node that "moves over the leaf" have an expression whose first-order enclosure is narrower than its true range (curvature, a product of two moving factors, a division)?

   Build Sym values of your own (a product of two moving coordinates; a rotation of a moving point; a large family, ± 0.5) and check by dense sampling that every member lies in the bracket. Any member outside is a MAJOR.
2. **The meet is sound, and the fallback is the right response.** `plane_chart` meets two enclosures of one real, and falls back to the lifted one if they miss.
   - If both are true enclosures they cannot miss, so a miss means one of them is wrong. Is a silent fallback the right response, or should it fail loud (`memories/refusal-text-is-not-cause.md`, the kernel's fail-loud stance in `CLAUDE.md`)?
   - Can the meet be empty or inverted at f64 or Interval?
   - Is the meet ever taken between enclosures of DIFFERENT quantities (an edge's end against a vertex's coordinate, a reversed edge's start against its end)?
3. **The image holds every member's edge.**
   - For each moved site, does the chart image it now builds contain every member's edge image? Check reversed edges, an edge whose carrier origin is not its start, and a plane whose `u_ref` is not axis-aligned.
   - The convex-face-held-whole arm reads vertices through `pair_vertices`. Is each vertex's reading an enclosure of that vertex in every member? Are a vertex and its edge's end read consistently where the arm mixes them?
   - Is a site that still reads separately lifted points (`chord_on`'s `place`, `along`'s formula, the `Harmonic` map) ever met with a pair-read image, so that a narrowed image sits beside a wide one in a way that drops a point?
4. **A crossing is never Embedded.** Build bodies over a document box (or any Sym placement) whose plane faces truly cross or touch for SOME member but not for the nominal one:
   - a slab that touches the box at one extreme of the family;
   - a crossing within a few ε of a moving corner;
   - a crossing on a reversed edge.

   Run each at `Sym<Interval>`, and in two poses where you can. Any Embedded on a family with a crossing member is a MAJOR.
5. **f64 and Interval are unchanged by construction.** Is `door_bracket` None on every path at f64 and Interval, and does every moved site then compute exactly what main computed (same operations, same rounding)? Check by inspection and by running topo's and sweep's fast sets at head against base, comparing the failure lists.
6. **The pins cannot pass empty.** Re-run the author's mutants M0 (door off), M1 (origin dropped) and M2 (u and v swapped), and add your own:
   - the meet replaced by the pair reading alone;
   - the meet replaced by the lifted reading alone (this should be M0's red);
   - `pair_vertices` returning the edge's end rather than the vertex's own reading;
   - the fallback taken always.

   Report which rows go red, by name. The author says no row reaches `pair_vertices`: is that a test gap that matters?
7. **The architecture.** `door_bracket` is a new method on a trait every scalar implements, and PR 9104 adds `bracket_read` beside it.
   - Is `door_bracket` the right seam, or does it widen `CertifiedEnclosure` with a reading that belongs to `Sym` alone?
   - Is the default-None shape a silent path for a future scalar to skip?
   - Do the two reads answer one question (which should become one read), or two?
8. **Cost.** Time the new sweep row alone in the gate profile (the `test` job's env in `.github/workflows/ci.yml`); the PR says 0.97 s in the slow set. Is the pair reading's cost per edge bounded, and is any fast-set row slower at head than at base by more than noise?
9. **Filings.** For the two new rows (P1 round hole, P2 along span) and the edited document-box and BOXFINISH rows: does each say what was measured and no more? Is each band right by `work/README.md`'s definitions?

## Emphasis for the style lane

- **One spelling.** Is `plane_chart` really the one place a plane line edge's chart image is spelled, or do the moved sites still carry local variants?
- **The argument at the site.** Does each doc state why the meet is sound (two enclosures of one real), and what a miss means?
- **The 147 literals.** `pair_chart: Default::default()` across the injective test rows: is a default that means "no pair reading" honest, or does it hide a row that should carry one?
- **The test files.** Read `pair_chart_rows.rs` and the sweep row in full. Say what you did not read.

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
- **Scratch:** keep private scratch in `~/.local/share/cad-work/docbox-pair-chart-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/docbox-pair-chart`.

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
