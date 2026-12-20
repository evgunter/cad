**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/placement-mend-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9642, `embed/placement-at-certified-error`**, at the frozen head `5631090e1724a7d556e0c877915a09d51866ee9a`:
```
git fetch origin embed/placement-at-certified-error && git checkout --detach 5631090e17
```
- Its base is `origin/main` at `3cee88e99a87aa162ca4dcf45b6034e3cd6655e0`.
- The diff is `git diff 3cee88e99a...5631090e17`. It touches:
  - `crates/geom-brep/src/locus_certificate.rs`;
  - `crates/topo/src/{cell_region.rs,slot_rows.rs,lib.rs}`;
  - `crates/topo/tests/recourse_roster.rs`;
  - `crates/topo/README.md`'s module-map row.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9642 --jq .body`; `gh pr` porcelain does not work here);
- the unit's row, `work/embed/placement-decides-at-the-trims-certified-error-in-both-steps.md`;
- the rest-of-an-edge row it serves (`git grep -l 'rest of an edge' work/embed`);
- `docs/DESIGN.md`'s `[topology.tiers]` (the two-level reading, ruled in PR 9619);
- the certificate's limb 2, wherever geom-brep spells it (`git grep -n 'limb 2' crates/geom-brep`).

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10).
- *The embedding question* (`topo::clearance::embedded`) walks pairs of cells of pairs of faces.
- `cell_region` decides a chart cell of a face `Inside`, `Outside` or `Undecided` against the face's region in two steps:
  1. clear the cell's ball of each boundary stop (an edge on its carrier, or a vertex);
  2. place its centre by the point door.
- A wrong `Inside` or `Outside` leaves a cell read against the wrong region, so a crossing there can be missed: a silent wrong Embedded.

**The change.** Both steps ran at the verdict's band. Now a stop carries `Trim::{Band, Certified(m)}`:
- `Certified(m)` comes from an edge whose certificate holds a locus part (an `Intersection` between analytic surfaces whose locus pair holds the face's carrier). m is the band at which limb 2 decided the carrier's sup-distance zero (today ε).
- **Step 1:** a stop clears when the certified low end of (distance − reach) exceeds m. A vertex stop uses m plus the edge's `max_residual`.
- **Step 2:** `place` runs at `Band(m/2, m)`, with m the face's greatest error, only where every stop carries one.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **m bounds what the PR uses it to bound.** Limb 2 decides how far the stored edge curve lies from each carrier. The placement needs something else: how far the face's true boundary, as the face's region is read, can lie from the stored edge, measured where the cell's ball is.
   - Write the argument down from the code, step by step: what limb 2 bounds (sup over the whole interval? at samples? which way is it rounded?), and why that bounds what step 1 subtracts.
   - Does the band stored on the certificate equal the band limb 2 actually decided at, at both scalars? Or can it be re-read at a different ε (a body certified at one tolerance, read at another)?
   - Is a certificate ever stale: an edge moved, re-parameterised, trimmed or split after certification, but keeping its certificate?
2. **The vertex term is a bound.** A vertex stop uses m plus the edge's `max_residual`. The author says `max_residual` holds sampled values (plus a plane×NURBS sup).
   - Is a sampled residual a bound at a vertex, i.e. at the pinned ends exactly?
   - What if the vertex is shared by edges with different errors, or by an edge carrying none?
   - Build a vertex whose true miss exceeds m + max_residual, and see whether a cell is placed wrong.
3. **Step 2 is sound at Band(m/2, m).** The point door places the centre at a band whose top is the face's greatest error.
   - Why is the bottom m/2?
   - Is "every stop carries one" checked over the stops that actually bound the cell, or over the face?
   - Does a face with a ring, a seam, or a singular point (a cone apex, sphere poles, which the singular set deliberately does not read) keep the band?
4. **Who gets `Certified`.** `shares_content_by` gates on the face's carrier being in the locus pair. Probe:
   - a face whose carrier equals one operand's carrier but with a different parameterisation or sense;
   - an edge shared by two faces where only one is in the pair;
   - an edge from a boolean in the sweep crate;
   - a TangentIntersection that is mislabeled as an Intersection.

   Any `Certified` on an edge whose stored curve is not within m of the face's carrier is a MAJOR.
5. **A crossing is never Embedded.** Build crossing bodies whose crossing lies within a few ε to a band of a certified trim: the cube's top edge, the pyramid's slanted edges, and a crossing straddling a vertex. Run each at both scalars and in two poses. Any Embedded on a true crossing is a MAJOR. The author wrote no dedicated row for "a crossing within a band of a trim still refuses": is that a test gap that matters?
6. **The pins cannot pass empty.** Re-run the author's two mutants, and add your own:
   - m doubled, and m halved (halved should be unsound; does any row go red?);
   - the vertex term without `max_residual`;
   - step 2 at `Band(0, m)`;
   - `Certified` for every edge kind (scaffold included);
   - `shares_content_by` always true.

   Report which rows go red, by name.
7. **The table's claims.** Re-run the rest-of-an-edge table on at least the cube and the s=1e-3 pyramid, with the rest-of-an-edge branch merged in a scratch worktree, as the author did. The slot row reads Embedded on main too: is it a pin of anything this PR changes?
8. **No body main certifies refuses on the head, and nothing is silently slower.**
   - Run topo's and sweep's fast sets at head against base, and compare the failure lists by name. The author did not run sweep.
   - Time the new rows alone in the gate profile (the `test` job's env in `.github/workflows/ci.yml`). The bars are 0.25 s for an added fast-set row and 1 s for any fast-set row.
9. **geom-brep's new accessors.** Do `LocusCertificate::band()` and `pair()` expose only what is decided? Does a caller outside topo gain a way to read a band as a bound it is not?

## Emphasis for the style lane

- **The argument at the site.** Is the proof that m bounds the trim's error written where `Trim::Certified` is made, in terms a reader can check against limb 2?
- **One rule.** Does `Trim` read as the contract of a stop, or as a special case beside the band?
- **The README row.** Is it accurate, and does it describe without deciding?
- **The test files.** Read `margin_rows` and `slot_rows` in full. Say what you did not read.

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
- **Scratch:** keep private scratch in `~/.local/share/cad-work/placement-mend-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/placement-at-certified-error`.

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
