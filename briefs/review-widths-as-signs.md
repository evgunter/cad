**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/refusal-text-is-not-cause.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify and the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your own probe branch is `embed/widths-as-signs-review-` followed by six random hex characters you generate now; open no PR.

## What you are reviewing

**PR 9120, `embed/widths-as-signs`**, at the frozen head `3b6b60477ef97bb6c793c4aee96b2df8ba04322d` (`git fetch origin embed/widths-as-signs && git checkout --detach 3b6b60477e`), against `origin/main` at `c5f57c3545a45413461ee3e13c4762286b2745ae`, which the head has merged. `git diff c5f57c3545...3b6b60477e` covers `crates/topo/src/injective.rs` (about 720 lines), `crates/topo/src/clearance.rs` (one line), a new row module `crates/topo/src/narrow_faces_rows.rs`, `crates/geom-core/tests/certified_endpoint_census.rs` (one pin) and row files under `work/`. Read in full:
- the PR body (`gh api repos/evgunter/cad/pulls/9120 --jq .body`; `gh pr` porcelain does not work here);
- the unit's row on the head, `work/embed/the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate.md`;
- the rows it files or edits beside it;
- `docs/DESIGN.md`'s `[topology.tiers]` (search for "no rate in that proof").

**Terms.** ε is the tolerance (1e-9 m by default). *The band* is ε to K·ε (K = 10); a separation in the band is neither a coincidence nor a gap. *The embedding question* (`topo::clearance::embedded`) asks whether a finished body's surface meets itself. It walks pairs of cells (chart rectangles) of pairs of faces, and clears a pair by distance or certifies it by a local certificate (`crate::injective`: a separator's sign, with no distance in it). A pair that is neither is split. *A lever* is a rate multiplied by a length (a cell's or a piece's width, an edge's length) and held against the band. *A sign* is read off the rate's own enclosure (`enclosure_sign_as`, `Margin::sign_of` under `Band::enclosure_sign`) and held against no band.

**Why it exists.** The owner ruled in `[topology.tiers]` (PR 8533, 2026-12-06): a certified pair of cells is proved to meet only on what the cells share; no rate in that proof is multiplied by a length; each reading it stands on is a sign or a distance. The certificate still held nine sites, each proving something of one face alone, as a lever. This unit reads each as a sign.

**The change.** Each site, its fact and what tolerated the body's ε before and after, is listed in the PR body's "Each site" section:
- `leaving` (`leaves_graph`);
- `leaves_curve`'s rise;
- `leaves_line`;
- `column_advance` / `line_advances` / `advance`;
- `monotone`;
- `present_plane`'s three leans (the cap over the base, the strip end's far ends, `ray_inside`);
- `present_vertex_corner`'s second axis.

A face narrower than the band no longer reaches the leans' path: the PR says each such body is refused earlier, by its builder, by tier 3, or by the door's distance, and pins the last two in `narrow_faces_rows`. Eight presentation rows are re-stated.

**Ruled by the orchestrator, which you may dispute with evidence:**
- The owner's ruling above stands, and it is the reason a lever cannot be kept where a sign exists.
- These stay levered in this unit, each filed:
  - `in_quadrant`, wedge-clears' site: `a-two-line-corner-is-decided-acute-by-its-far-ends-leans-in-metres-at-the-band`;
  - the strip middle's cap height × the base's length, added by EMBEDCORNER's PR 9056 after this unit was measured: `work/embedcorner/a-strips-middle-decides-its-caps-height-times-the-bases-length-at-the-band.md`.
- `curves_lean` and `straight_through` are the straight-angle corner's (PR 9110, stacked on this branch). The cusp and every reading beside a tangent contact are the contact-depth unit's.
- Rules of this program:
  - a reading that newly certifies lands with a body beside it that must still refuse;
  - no body main certifies may refuse on the unit's head;
  - a mutant counts only if it was built and went red on a row named in the report.

## Claims to falsify

The dispatcher's statement of what the PR asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **Each sign proves the fact its site needs.** For each of the nine sites, read the fact the PR states (item 1 of its list) against the code:
   - Does a strict sign of the enclosed rate over the parameters the site reads give that fact over the WHOLE piece or cell, or only where the enclosure was taken?
   - Is the enclosure taken over the right set (the piece's parameters, the columns', the rectangle's)?
   - Is the sign's direction the face's side, as the site needs?
   - `monotone` is the one site that is not a scalar rate: does a positive-definite symmetric part of `J(L∘S)` over a convex rectangle give one-to-one there, and is "the eigenvalue's sign" read off an enclosure of the whole rectangle's matrix?
   - Any site where the sign holds and the fact fails is a MAJOR.
2. **Where the lever stood, something else now stands.** Item 2 of each site names what the band tolerated and what tolerates the body's ε now (mostly `on_vertex`, a distance concession at the vertex). For each, check that the named concession is on the same path and covers what the lever covered. Look for a site where the lever was the only thing between a body ε off and a wrong certificate. That is exactly what the ruling forbids turning into a sign: find one, or say where you looked.
3. **A face narrower than the band is refused before the leans.** The PR's five candidates (builder, tier 3, door distance) and `narrow_faces_rows::a_face_narrower_than_the_band_is_refused_by_tier_3_or_by_a_distance`. Build narrow faces of your own that might reach the leans' path:
   - a sliver triangle whose short edge is just past the band (so no builder refuses it) but whose apex angle makes the lean a rounding;
   - a narrow strip end between two faces that share both its long edges;
   - the same turned off the axes and mirrored.

   Each at both scalars. Any body that is not valid and reads `Embedded` is a MAJOR. Any valid body that newly refuses, against main `c5f57c3545`, is a finding.
4. **No verdict moves; receipts only.** The PR's populations: topo whole (5437 rows), sweep's embedding modules (1452 rows), the tour walk (84 bodies). It reports no verdict move, identical red sets, and receipts moving on 26 sweep rows and one tour body. Spot-check: six sweep rows of your choosing (two among those whose receipts moved), three tour bodies, and the fillet model's pair `2v1` × `9v1`, which certifies on the head and refused on main. For that pair, by your own measure, what parts plane and cylinder at the short arc's corner, and is the body valid there?
5. **The rows re-stated.** Eight presentation rows changed their expectation from `Structural` / not presented to presented (or to `Local | Structural`), the last three at the freeze, for ε 1e-6 only. For each, is the new expectation what the fixture should read under the ruling? Does the row still hold a must-refuse half: the opposite lean not presented, a pair not certified, a rounding-level spike `Structural`? Or has it become a row that passes on anything? `a_spike_or_a_slit_is_cut_by_its_sides_sign_and_not_at_a_rounding` reads a 1e-17-rad spike as `Structural` "because its lean is a rounding": is that a property of the enclosure at every ε and both scalars, or of this one fixture?
6. **The rows added.** The six "however small" sign rows, `a_short_next_conic_is_read_leaving_by_its_rises_sign` (band-relative since the freeze) and `narrow_faces_rows`. Re-run them at ε 1e-9, 1e-6 and 1e-12, both scalars. Can any pass having read nothing, for example a fixture that stops building at some ε and is skipped silently?
7. **Mutants.** Re-run the PR's table by its definitions: flipped; midpoint, not enclosure; an enclosure holding zero taken positive; the old lever restored. Do this at least for `leaving`, `leaves_line`, `monotone`, the cap and `ray_inside`, over the PR's 534-row set. The PR reports four cells green and argues each differs from the sign only at a rounding, at a straight angle or a tangent contact, which this unit adds no reading for:
   - `monotone` midpoint;
   - `present_vertex_corner` midpoint, zero-held and lever;
   - the strip end's midpoint and zero-held;
   - `ray_inside` midpoint.

   Try to build a fixture, or better a body, that tells a surviving mutant from the head. A surviving mutant that turns a body that is not valid `Embedded` is a MAJOR. If none can be built, say what you tried.
8. **The sweep of the shape.** The PR's pattern: every decision in `injective.rs`'s non-test code (`decide(`, `interval_sign_as(`, `definite_as(`, `is_zero(`) read for a rate times a width or a lever. Its hit list and blind spot are in the body. Find a site of the shape it missed, in `injective.rs` or in a helper it calls, or say you looked and where.
9. **The endpoint census.** `crates/geom-core/tests/certified_endpoint_census.rs` was re-pinned from 368 to 364 for `injective.rs`. Run `cargo nextest run -p geom-core --profile ci --run-ignored all --ignore-default-filter -E 'test(=certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned)'` or the equivalent on the head. Do the four reads removed match the ones the body names (`leaving`'s `ts.hi() − ts.lo()`, `advance`'s `t.hi() − t.lo()`)? Does any read the unit ADDED compare an enclosure's ends without asking whether it certifies?
10. **Docs say what the code does.** `SELF_INTERSECTION_CORNER`'s doc now says which readings are signs and which are still at the band. Every touched function's doc, the module docs and `narrow_faces_rows`' doc: is each sentence true on the head? Name any that describes the lever that is gone.
11. **Filings.** `a-two-line-corner-is-decided-acute-by-its-far-ends-leans-in-metres-at-the-band`, the EMBEDCORNER strip-middle row, the square-wall fuzzer row (`work/germ/…`) and the edit to `five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep`: does each say what was measured and no more, and is each band right by `work/README.md`'s definitions?

## Emphasis for the style lane

- **One reading, one helper.** Nine sites now read a sign off an enclosure. Is it one helper used alike, or nine spellings? Do any still carry a lever's argument, a band or a length, that no longer decides anything?
- **The argument at the site.** At each site, can a reader check the fact from the doc against the code with each step's direction stated, without the PR body?
- **Rows that pin a property, not a value.** Do the "however small" rows say what they would catch?
- **Doc and row honesty**, and Q8: read every changed function in `injective.rs` in full, `narrow_faces_rows.rs`, and every added or re-stated row. Say what you did not read.

## Runs

Reviewer runs are unique signal only. That means your own probes and mutants, plus the author's mutants re-run on this head, each stated by its definition in your report so anyone can re-run it. Your verdict rests on what you run yourself and on the author's listed runs, which you may spot-check; the orchestrator reads hosted CI.
- **Build:** one `CARGO_TARGET_DIR` outside the checkout (`/home/user/review-target`). A cold build is 16 to 20 minutes, so build once, and run one build at a time. On a box this size, gate-profile builds of the sweep tests need `CARGO_BUILD_JOBS=3` or the compiler is killed for memory.
- **Long runs:** launch anything that outlives a 600 s foreground call `setsid`-detached and poll it in the foreground; never arm a waiter.
- **Scratch:** keep private scratch in `~/.local/share/cad-work/widths-as-signs-review/`.
- **What not to run:** the slow sets whole, since several of main's boolean rows do not finish. The fast set is `cargo nextest run --profile ci`. The PR body lists the reds on this base that the author says are not the unit's.
- **Pushing:** push probes to your own probe branch (named above), open no PR, and do not push to `embed/widths-as-signs`.

## The report

Send it to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), at most 220 lines, then end your turn. **Never name your model**, in the report or in a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict** on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings, with each claim above answered (held, falsified, or could not tell). Mark each MAJOR DEMONSTRATED (a red probe, a mutant gone red or surviving, a measured wrong value) or BY-INSPECTION, and give its defect class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style-lane document sets (file and line, two to five sentences, `sure` / `likely` / `unsure`, no proposed fixes, the long tail included), saying which of its questions you actually exercised;
- **spec deviations**, the ones the author reported and any it did not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against what you only read, and the wall-clock time the review took.
