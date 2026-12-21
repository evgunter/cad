**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/moving-corner-2-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9706, `embed/moving-corner-anchored`**, at the frozen head `29f5b00cba`:
```
git fetch origin embed/moving-corner-anchored && git checkout --detach 29f5b00cba
```
- Its merge base with main is `770cfd773d`. Read the unit's own diff as `git diff 770cfd773d...29f5b00cba`; the branch also carries merges of main.
- It touches:
  - `crates/geom-brep/src/recorded.rs` (new: `Recorded<T>`, `DecidedBy`), `certify.rs`, `pcurve_cache.rs`, `lib.rs`;
  - `crates/topo/src/injective.rs` (`corner_on_its_anchor`, the composed read, how a corner is spelled, `two_edges`, the module doc's ε concessions), `rest_facts.rs`, `validate.rs` (check 5, check 3 and the end pins, with their records);
  - the rows `injective::presentation_rows::corner_on_its_edge_rows`;
  - `docs/DESIGN.md` (`[topology.tiers]`, the order-zero means sentence);
  - work items under `work/embed/`.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9706 --jq .body`; `gh pr` porcelain does not work here);
- PR 9666's body: part 1 of this design, merged, which this unit builds on;
- `docs/DESIGN.md`'s `[topology.tiers]`, all of it, and especially order zero: its principle, how a shared edge's error is held, and the means sentence this diff rewrites;
- `crates/geom-core/README.md` DL5.3, which keeps a dual number's derivative out of every certificate;
- the design round's converged proposal, `briefs/design-moving-corner-round6.md` on the branch `embed/w3-briefs`;
- the work row this unit closes or edits (the one on a body over a document box spending the pair budget at its plane corners), and the open row on the sliver near the vertex.

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10); `band.zero` is the band's zero threshold.
- A *corner* is where two edges `e1` and `e2` of a plane face meet at a vertex `v`. It is *spelled* from one point: `e1`'s end, `e2`'s end, or the stored vertex.
- *Order zero*: a corner is on its separator by what already decided each part of its offset (the plane's construction, tier 3's checks, the frame's type), not by a value read again.
- *A recorded residual* (`Recorded<T>`) is a tier-3 decision kept with how it was decided (`DecidedBy`):
  - `Identity` where the margin proved the residual exactly zero, counted 0;
  - `Value` at an exact witness scalar, counted |value|;
  - `Band` at an inexact one, counted `band.zero`.
- *The composed read*: where the separator is the plane At(v) and the corner is spelled from an edge's end, the edge's end pin and its offset off the face are two residuals at one point. Their counts are summed and the sum is decided zero at the band. It is used only where the value read fails.
- *Sym* is the symbolic-family scalar: a body over a range of a parameter, read as enclosures over the range.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **Each kind counts its residual from above.**
   - `Identity` only where the residual is exactly zero. Does `margin.proven()` mean that, at every scalar?
   - `Value`'s |value| bounds the residual. Is it the enclosure's largest magnitude, not a middle?
   - `Band` bounds a residual that passed the band. Is `band.zero` the level it passed at, or could it have passed at `band.escalate` or another level?
   - A count below its residual lets a corner off the separator be signed. That is a MAJOR; demonstrate it with a value.
2. **The composed read is sound.**
   - The two residuals at one point: show from the geometry that the corner's offset from the separator is at most the end pin's residual plus the off-face offset. Is anything else part of it (the plane's own rounding, the frame, the vertex's stored position)?
   - The sum: is it rounded outward? Can a sum that holds two `Band` passes decide, and should it be able to?
   - It runs only where the value read fails. Check the order, and that its failure cannot hide a value read that said "not zero".
3. **The frame's part is zero per member.** `corner_on_its_anchor` reads the frame per member, and refuses with `AnchorRefused::FrameNotARotation` where `Frame::rounding()` is not exactly zero.
   - Over a Sym family, is the frame rigid at each member by its type, so a per-member read is sound where the family's enclosure is not?
   - Does a refusal ever fall through to a value or a sign?
4. **The corner is spelled only where that is sound.** It is spelled from `e2`'s end or the stored vertex only where tier 3 holds both edges' end pins at the vertex, each within ε by check 2; elsewhere from `e1`'s end, as on main.
   - Build a corner whose pins are not held (the 1 mm short rim, a thin-face cap). Is it spelled from `e1`?
   - Can a stale or foreign end pin open the shared spelling?
5. **DL5.3.** No dual number's derivative enters a certificate. A record exists only at `T: Certifies`, by type, and through `T::Carries`. Is there any path by which a dual reaches a `Recorded`, a `HeldResidual` or `Certificate.ends`? Read the `CertifyHalf` bridge and the two public `read_*_incidence_held` functions.
6. **The sliver near the vertex is stated, and bounded.** Within s = (|ψ(c)| + r)/sin α of the vertex, a wedge point may lie past the separator by |ψ(c)| + r. The module doc should list this beside the corner-vertex concession, as a concession of up to two residuals, each decided at the band.
   - Is the bound derived correctly?
   - Is there any point past the separator by more than that bound?
   - Is it stated everywhere a reader would need it?
   - The orchestrator ruled that it is listed rather than closed. Judge whether the statement is true and complete, not whether it is wanted.
7. **No false sign.** Build must-refuse cases:
   - a Sym family whose edge leaves the face's plane past the band at some members;
   - a corner whose end pin is held only at the band and whose off-face offset is near the band;
   - a frame that is not a rotation.
   Run each through `sign_on`, and through `embedded` on a body where you can build one. Any signed corner off the separator is a MAJOR.
8. **f64 cannot move.** The composed read runs only after the value read fails, and the PR claims no f64 verdict moves (the round-hole asks' f64 lanes are unchanged). Check by reading, and by one f64 body run with the read on and off.
9. **The pins cannot pass empty.**
   - Re-run the author's mutants (the PR body defines each).
   - Add your own:
     - `Value` counted at the enclosure's middle;
     - `Band` counted at `band.escalate`, or `Identity` taken where the margin only passed;
     - the shared spelling opened without the end pins;
     - the composed sum not rounded outward;
     - a dual's derive read allowed to hold a record.
   - Report which rows go red, by name.
10. **The DESIGN sentence** (`git diff 770cfd773d...29f5b00cba -- docs/DESIGN.md`).
    - Does it state what the code does (the shared spelling, its fallback to `e1`, the composed sum) and only that?
    - Is it a means under the unchanged principle, or does it change what the principle decides? A change to what the principle decides is a finding: it waits for the project owner.
11. **Cost and filings.**
    - Time the new rows alone in the gate profile. The bars are 0.25 s for an added or edited row (any row in a file the diff edits counts as edited) and 1 s for any row.
    - Do the `work/` edits say what was measured and no more?

## Emphasis for the style lane

- **The argument at the site.** Do `corner_on_its_anchor`'s and `Recorded`'s docs prove what they claim, in a form a reader can check against the code?
- **A record and its decision, one home.** Is how a kind is counted spelled once?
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
- **Scratch:** keep private scratch in `~/.local/share/cad-work/moving-corner-2-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`. The unit's rows: `cargo nextest run -p topo --lib corner_on_its_edge_rows`.
- **rustdoc**, if you change or add docs on a probe: `RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" cargo doc --no-deps --document-private-items -p topo --all-features`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/moving-corner-anchored`.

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

Begin the report's first line with `MOVING-CORNER-2 REVIEW` and nothing else identifying.
