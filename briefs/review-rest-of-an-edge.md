**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/rest-of-an-edge-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9669, `embed/rest-of-an-edge`**, at the frozen head `b1804a8b4eb`:
```
git fetch origin embed/rest-of-an-edge && git checkout --detach b1804a8b4eb
```
- Its merge base with main is `c06d756d19a`. Read the unit's own diff as `git diff c06d756d19a...b1804a8b4eb`; the branch also carries merges of main.
- It touches `crates/topo/src/injective/near_run.rs`, `part_distance` (`split`, `within_band_from`, the stall stop in `distance_to_face`), the new rows (`rest_rows`, `near_run` rows), test-support doors (`RestsOf`, `rest_census`), and row files under `work/embed/`.
- It also carries the trial wiring of the rest ask (c4894d83d8) and its revert (b1804a8b4e). Review the net diff; read the wiring only to judge what the PR body says about it.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9669 --jq .body`; `gh pr` porcelain does not work here);
- the unit's item under `work/embed/` (the one the PR body names as staying open), and the new P1 trim row;
- `docs/DESIGN.md`'s `[topology.tiers]`, all of it: the two distances, and "the rest of an edge that meets what they share … followed … to where it first leaves the band";
- PR 9619's body and comments (`gh api repos/evgunter/cad/pulls/9619 --jq .body`, and `.../issues/9619/comments`): the two levels this reading uses were approved there.

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10).
- Two faces that share an edge or vertex are held apart by the parts that share nothing and by the rest of each edge that meets what they share.
- A *head* is the stretch of such an edge, from its end on what is shared, decided within `head_level` = K·ε + ε of the other face. The *rest* is the edge beyond the head.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **A head is decided within `head_level` of the other face, from above, at every point.**
   - The convex reading: distance to a convex set is convex along a straight piece, so its two ends bound it. Is every set it reads truly convex in 3D: a vertex, a straight boundary edge, a curved edge's foot, a station placed inside, a plane cell decided Inside? Is each set truly ON the other face, inside its trim?
   - The Lipschitz arm: the middle's distance plus the reach. Is the middle's distance an upper bound to a point of the trimmed face, not of its carrier? Is the reach at least the piece's half-length (distance is 1-Lipschitz) on a curved piece?
   - Rounding: are both readings enclosed at f64 and at Interval?
   - A head point farther than `head_level` from the face while the head claims it is a MAJOR. Demonstrate it with a value.
2. **`rests_beside` lists exactly the right edges and ends.** Every unshared edge with an end on what the two faces share, and only those: shared vertex only, shared edge's ends, an edge with both ends on what is shared, a closed edge, a seam. Build cases.
3. **`NoRest` means the heads hold the edge whole.** Can two heads that do not meet, or meet only by rounding, report NoRest?
4. **The reading matches DESIGN's distance.** "Followed … to where it first leaves the band": the head stops where it can no longer decide within `head_level`, which can be before the edge leaves the band (the PR's blocker 2). Is that conservative, refusing a valid edge, or can it concede a stretch that comes closer than the band? Say what wiring this reading would certify, and whether that is what `[topology.tiers]` grants.
5. **The stall stop changes what every part ask returns.** `distance_to_face` returns `Read::AtBand` after `STALL_CUTS` = 256 idle cuts with the low end inside the band, and the ask refuses it as BandGap. This IS wired, for every part ask.
   - Can an ask that main clears, after more idle cuts, now refuse?
   - Is "idle" defined so that slow, real progress is not cut off?
   - Run the part asks' rows and the near-run bodies at the head and at the base, and compare verdicts by name.
6. **Nothing wired moves elsewhere.** The test-support doors and `expect(dead_code)` keep the reading out of the gate. Check that no production path reads `split` or `rests_beside`, and that the expects are scoped as narrowly as the repo's style asks.
7. **The pins cannot pass empty.**
   - Re-run the author's three mutants.
   - Add your own:
     - the convex reading taken against the carrier, not the trimmed face;
     - the reach halved;
     - `head_level` at the band (dropping the +ε);
     - NoRest when the heads only touch;
     - the stall stop at 1 cut.
   - Report which rows go red, by name.
8. **The measurement.** Re-run the table's measurement row on at least the pyramid at s = 1e-6 and the neck at 0.5 band. Does it read what the body says?
9. **Cost and filings.**
   - Time the new rows alone in the gate profile. The bars are 0.25 s for an added row and 1 s for any row.
   - Do the row files and the unit item say what was measured and no more?

## Emphasis for the style lane

- **The argument at the site.** Do `within_band_from`'s and `split`'s docs prove that a head is within the band, in a form a reader can check against the code?
- **Unwired code.** Does the unwired reading read as finished code waiting for its caller, or as scaffolding? Are the `expect` reasons true?
- **The rows.** Read `rest_rows` in full. Say how much of `part_distance` and `near_run` you read.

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
- **Scratch:** keep private scratch in `~/.local/share/cad-work/rest-of-an-edge-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`.
- **Slow rows:** the tongue's far-corner rows take about 13 minutes each; do not run them unless a claim needs them.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/rest-of-an-edge`.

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
