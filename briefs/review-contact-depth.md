**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/refusal-text-is-not-cause.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify and the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your own probe branch is `embed/contact-depth-review-` followed by six random hex characters you generate now; open no PR.

## What you are reviewing

**PR 8634, `embed/contact-depth`**, at the frozen head `39f4dd1b99ea4a6c57d36434f481dc57ce59fdcf` (`git fetch origin embed/contact-depth embed/no-run-gate && git checkout --detach 39f4dd1b99`). It is stacked on `embed/no-run-gate` (PR 8537, which has its own review later), and its base is that branch's head `72682e4ba2c4f6c06ff97c19bad0bc8ba8b5a1d2`. Review `git diff 72682e4ba2...39f4dd1b99` only. That diff covers:
- `crates/topo/src/injective.rs` (about 2,200 lines changed);
- `crates/topo/src/clearance.rs` (the new refusal `EngineRefusal::TangentContact`) and `crates/topo/src/shell.rs`;
- `crates/topo/src/order_two.rs` and `lib.rs`: the shared `depth_within`, which came in from `embed/order-two-depth`. Main now carries its own copy through PR 9110 (the corner unit, which reads the proof's tangency); the two differ at a speed that is not positive (the body's merge note). Review this branch's copy and its callers here;
- one new sweep row (`a_brick_on_a_tangent_cylinder_holds_a_tie_and_a_horn`) and `crates/sweep/tests/all.rs`;
- the endpoint census in `crates/geom-core/tests/certified_endpoint_census.rs`;
- `docs/predicate-dimension-audit.md`;
- row files under `work/`.

no-run-gate's changes are not yours to review, but you may read them where this unit's code sits on them.

Read in full:
- the PR body (`gh api repos/evgunter/cad/pulls/8634 --jq .body`; `gh pr` porcelain does not work here);
- the unit's row on the head, `work/embed/beside-a-tangent-contact-the-certificate-reads-a-sign-and-a-depth.md`, and every row the diff files or edits;
- `docs/DESIGN.md`'s `[topology.tiers]` from "The piece's **order of contact**" through "It asks no angle." on main. This is the ratified contract: the general principle (settled with the owner on PR 8624), with the body's tangency (PR 8533, decisions 2, 4 and 5) as the case this unit builds.

**Terms.** ε is the tolerance (1e-9 m by default). *The band* is ε to K·ε (K = 10). *The embedding question* (`topo::clearance::embedded`) asks whether a finished body's surface meets itself. It walks pairs of cells (chart rectangles) of pairs of faces, and clears a pair by distance or certifies it by a local certificate (`crate::injective`: a separator's sign, with no distance in it). *Tier 3* is the topology tier's own facts about what two faces share (an edge classed `End`, `Seam`, `Crease`; a tied vertex). *A tangent contact*: two cells leave what they share along a common tangent direction, so the first-order rate is zero there to the band.

**The change.** Beside a tangent contact the certificate reads the parting one order up:
- **the sign**: the relative curvature across the contact, decided one strict sign over the cell against no band;
- **the depth**: rate² ÷ (2 × least relative curvature over the cell), in metres, decided within ε by `order_two::depth_within`, held on its own and never summed with the shared edge's certified error.

Both are read first at a point of the contact (an end's zero side's middle point; a tie's bends at the vertex); a failure there refuses at once (`TangentContact`, recourse the relative curvature's reciprocal), otherwise an unresolved cell splits. The rate is enclosed along the contact by a mean-value form (`sine_along`). The run at second order, the tie's arm, the cusp's ball reach and the production readers of `extent_of` go.

**Ruled by the orchestrator, which you may dispute with evidence:**
- The design contract above stands. What is reviewed is whether the code is it.
- `depth_within` is the shared home for the depth; reconciling this branch's copy with main's (PR 9110) is the merge's, not a finding, unless a caller here would read differently under main's form.
- The crescent-tip bodies' new `Crosses` (distance-0 touches between coincident edges that are not shared) are filed (`a-sound-crescent-tip-body-carries-two-coincident-unshared-edges`, P3) and are not this unit's defect. You may test that diagnosis.
- Inherited reds, not this unit's: `payload-rung-sweep --check` on near-run's `StrangerPart`; the sweep's hourglass and two-tipped-cones rows (filed main-reds); the tour's impeller bit-for-bit pin at 1e-12.
- Rules of this program:
  - a reading that newly certifies lands with a body beside it that must still refuse, on its live path;
  - no body main certifies may refuse on the unit's head;
  - a count or a depth chosen ahead of a decision may not decide a verdict;
  - a mutant counts only if it was built and went red on a row named in the report.

## Claims to falsify

The dispatcher's statement of what the PR asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The order-two argument is sound at each site.** Taylor: each line across the contact stands at least r·s + κ·s²/2 past the separator, whose least over s ≥ 0 is −r²/(2κ). Check it line by line against `contact_depth`, `end_parted`, `corner_depth`, `tied_parted`, `lens_bends` and `depth_within`:
   - Is r the largest rate on what is shared, and κ the LEAST relative curvature over the WHOLE cell, decided one strict sign?
   - Is the depth carried into metres the right way (an upper bound on metres), with `|∇ψ|` divided out and the chart's speed cancelling as the body says (`curving`'s `(ψ∘Φ)_ww / (|∇ψ|·|Φ_w|²)`)?
   - At `corner_depth`: is G ≤ |g_a| + |g_b| a bound on the rate at the corner point, L a bound over the rectangle, and G²/(2L) in metres over the same S?
   - Is the depth held within ε on its own, and is "summed with the edge's ε" truly not constructible (the body says no edge error reaches these readings)?
   - Any input where a reading here certifies and the two faces cross by more than ε beside the contact is a MAJOR.
2. **The rate's enclosure along the contact holds.** `sine_along`'s mean-value form g(t_m) + g′(T)·[−w/2, w/2], with the slope `Hψ[Φ_t, Φ_w] + ∇ψ·Φ_wt` enclosed over the piece (the mixed Hessian by polarising `Psi::second`). Is it an enclosure of the true rate over the piece, at f64 and Interval? Does `CONTACT_PIECES` (4096) only ever decide "split", never a verdict? Is the claimed 7.2e-15 against 0.07 on the kiss what you measure?
3. **The contact's point first.** "A reading that fails at a point fails on every cell holding it." Is that true of each reading as built (the sign and the depth), so that refusing at once can never refuse a body that a smaller cell would certify? Is `radius` (the least magnitude of the relative curvature's enclosure, inverted; infinite where it holds zero) the recourse the contract names? Can the point-first refusal fire on a pair tier 3 does not class as a contact?
4. **What went.** With the run at second order, `Tie.arm`, the `level` reading, the sagitta and the cusp's ball reach gone: does any body main certifies now refuse, and does anything now certify that the removed readings refused for a reason the new ones do not cover? Is any production reader of `extent_of` left?
5. **The cusp at a middle point** (a reported deviation). `cusp` reads whether the normals' sum excludes zero at the middle point of each presented side. Can it fire on a valid body (a G1 seam, a twisted loft, a wedge near but not at 0/2π), or miss a true cusp whose normals are opposed only near an end? It routes a refusal and certifies nothing: confirm.
6. **The pencil reads no depth at a lens node** (a reported deviation). Is the residual R really the zeroth-order distance holding the crossing beside the node within ε, so that κ's lower bound only sizes the ball √(2ε/κ)? Construct a lens where that is false if you can.
7. **The seam and the corner.** `seam_parted` certifies on `Within`, and a deep seam contact splits rather than refusing at once; the corner point splits where its depth is not within. Is each split able to resolve, or does it walk to the floor where the contract says the question refuses naming the contact?
8. **Must refuse, on the live path.** None builds (filed P3, with what was tried). Try yourself, each at both scalars, as built and turned:
   - an end broken by a real angle α at a reach where the depth passes ε;
   - a relative curvature changing sign along a contact;
   - a tie whose edges cross beside the vertex;
   - a cusp reached by a real body.
   Any `Embedded` on a body that is not valid is a MAJOR. Say whether the body's argument for why the first cannot be built (tier 3 classes it `Crease` first) holds.
9. **No body main certifies refuses; what moved.** The body's identity run: 32 moved or refusing rows rerun against main `7adcfa85a9`, no Embedded lost; the crescent tip and the turned tip read `Crosses` where main reads `Budget(Pairs)`; review_tilted's four solids refuse `Budget(depth 40)` where main says `Crosses`. Spot-check six rows of your choosing, including the end bodies (`door_in_every_pose`), the tie body, and one of the four the hooked reruns did not cover. Re-run the tour on the head if your box allows; otherwise say so.
10. **Mutants.** Re-run the PR's list by its definitions, at least: `m1` (depth dropped), `k1` (corner depth dropped), `m2` (rate over the box), `m4` (least curvature replaced by the middle's), `m6` (point not read first), `s1` (sign flipped), `g1` (`|∇ψ|` not divided out). Add your own:
    - the depth's κ read at the contact point only, not over the cell;
    - `sine_along`'s slope enclosure taken at the middle point only;
    - the radius from the enclosure's largest magnitude;
    - `CONTACT_PIECES` cut to 1 (it must change only splits, never a verdict);
    - the depth compared against K·ε instead of ε.
    A mutant that survives and turns a body that is not valid `Embedded` is a MAJOR.
11. **The census reads ask.** Run geom-core's `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` with `--run-ignored all --ignore-default-filter` on the head (the body says 374/149). Then read each new read (`least_curvature`, `sine_along`, `corner_depth`, `shared_normal`, `tied_parted`, `lens_bends`) for an enclosure's ends compared without the `is_certified` ask.
12. **The class sweep.** Find a reading beside a tangent contact that still uses an extent, a run, a reach or a band where the contract asks a sign and a depth, which this unit missed. Or say you looked and where.
13. **Docs say what the code does.** The module docs of `injective.rs` touched here, each new function's doc, `TangentContact`'s `say()` and the shell op's sentence, `docs/predicate-dimension-audit.md`'s rows, and every filing: is each sentence true on the head, and does each filing say what was measured and no more, at a band right by `work/README.md`'s definitions?

## Emphasis for the style lane

- **One depth, many sites.** The depth is read at an end, a seam, a corner point, a tie and a lens. Is it one function called alike, and are the sign readings one shape or several spellings?
- **The argument at the site.** Can a reader check the Taylor bound, its direction and the units of the depth against the code from each site's doc alone?
- **What went.** Does any doc, comment, test name or filing still describe the run, the arm, the sagitta, the ball reach or `extent_of` as live?
- **Q8.** `injective.rs` is very large; read every function this diff adds or rewrites in full, and every added or re-stated row. Say what you did not read.

## Runs

Reviewer runs are unique signal only. That means your own probes and mutants, plus the author's mutants re-run on this head, each stated by its definition in your report so anyone can re-run it. Your verdict rests on what you run yourself and on the author's listed runs, which you may spot-check; the orchestrator reads hosted CI.
- **Build:** one `CARGO_TARGET_DIR` outside the checkout (`/home/user/review-target`). A cold build is 16 to 20 minutes, so build once, and run one build at a time. On a box this size, gate-profile builds of the sweep tests need `CARGO_BUILD_JOBS=3` or the compiler is killed for memory.
- **Long runs:** launch anything that outlives a 600 s foreground call `setsid`-detached and poll it in the foreground; never arm a waiter.
- **Scratch:** keep private scratch in `~/.local/share/cad-work/contact-depth-review/`.
- **What not to run:** the slow sets whole, since several of main's boolean rows do not finish. The fast set is `cargo nextest run --profile ci`.
- **Pushing:** push probes to your own probe branch (named above), open no PR, and do not push to `embed/contact-depth` or `embed/no-run-gate`.

## The report

Send it to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), at most 220 lines, then end your turn. **Never name your model**, in the report or in a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict** on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings, with each claim above answered (held, falsified, or could not tell). Mark each MAJOR DEMONSTRATED (a red probe, a mutant gone red or surviving, a measured wrong value) or BY-INSPECTION, and give its defect class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style-lane document sets (file and line, two to five sentences, `sure` / `likely` / `unsure`, no proposed fixes, the long tail included), saying which of its questions you actually exercised;
- **spec deviations**, the ones the author reported and any it did not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against what you only read, and the wall-clock time the review took.
