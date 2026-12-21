**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/placement-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9713, `embed/rest-trim-bound`**, at the frozen head `2b81a56124ae31d063fc8f46d5a6ded96daa8a01`:
```
git fetch origin embed/rest-trim-bound && git checkout --detach 2b81a56124
```
- Its merge base with main is `d96775f6fa`, the merge of PR 9669, the rest of an edge.
- Read the unit's own diff as `git diff d96775f6fa...2b81a56124`. It touches:
  - `crates/topo/src/cell_region.rs`: `Near`, `NearPiece`, `near_region_lifted`, `CELL_REGION_NEAR`, `NEAR_CUTS`, and the `margin_rows` rows;
  - `crates/topo/src/clearance.rs`: `RegionAsk::Near`, and `RegionMemo::near` with its window rules;
  - `crates/topo/src/clearance/part_distance.rs`: `by_projection`, where `ask` calls it, and the `RegionAsk::Near` arms of the row stubs;
  - `crates/topo/src/rest_rows/rows.rs`: the slotted pyramid's and the neck's rest rows;
  - `crates/topo/tests/recourse_roster.rs`: the new carrier;
  - `.config/nextest.toml`;
  - four rows under `work/embed/`.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9713 --jq .body`; `gh pr` porcelain does not work here);
- `docs/DESIGN.md`'s `[topology.tiers]`, all of it, and especially the rest's second distance: "That distance is bounded from below over the face's surface less what is decided outside its trim";
- the closed row this unit builds, `work/embed/a-rest-parted-from-the-other-face-only-through-its-trim-spends-its-cuts-beside-the-head.md`, with its "Built" section and the 1e-12 trace;
- the open row whose item 2 decided the placement, `work/embed/a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim.md`;
- the P3 row this unit filed, `work/embed/the-projection-onto-an-interval-plane-is-as-wide-as-its-normals-width-times-the-lever.md`;
- the cell reading it parallels: `cell_region_lifted`, `stop_clear`, `clear_of_boundary`, `StopError`, `placement_band` and `place`;
- `geom_brep::NearRun` (`run.low()`, `run.high()`, `step`, `cuts`), enough to judge the bounds it returns.

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10).
- A *rest* is the stretch of an edge past where it first leaves the band of another face. It must read `Clear`, or be read within the band (`InBand`).
- A *stop* is a vertex or an arc of a face's trim, lifted to 3D, carrying its *certified error* (`StopError::Certified(miss)`) or none (`StopError::Band`).
- *The placement* (`near_region_lifted`) decides where a connected set of the face's carrier, read about a piece, lies.
  - Step 1 clears every stop past its certified error, by the piece's own distance to the stop from below, less the set's reach.
  - Step 2 places one station of the set by the face's point door.
  - The outcomes are `Inside`, `Outside` and `Undecided`.
- *The projection reading* (`by_projection`): for a straight part beside a plane face, the part's feet on the plane are a segment. If the placement says that segment is `Outside` the face, the part's distance to the face is its distance to the trim, so the part reads `Clear`.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **`Outside` means every foot is off the face, and then the trim distance bounds the part's distance from below.**
   - On a trimmed plane face (with holes, non-convex), is the nearest point of the face to a point whose foot lies off the face always on the face's boundary?
   - Is `trim_low`, as the caller hands it, a bound from below on the part's distance to that boundary, over the whole part?
   - A part read `Clear` while it lies within the band of the face is a silent wrong verdict. That is a MAJOR; demonstrate it with a body or a fixture.
2. **The projected set holds every foot, at every scalar.**
   - The projection uses the plane frame's `Interval` origin and normal, then `UnitVec3::chord` of the projected ends. Does `NearPiece::Span(line, (0, length))` enclose the true feet of the whole part when the ends are enclosures?
   - Consider a direction read from a short chord, a near-zero `lo(length)` that is still positive, and the hull branch when `lo(length) <= 0`.
   - Is the plane's own rounding (its stored frame against the face's true carrier) inside the set, or outside it?
3. **The set is connected, and one station decides its side.**
   - The set read is every carrier point within `within = max(near.within, off)` of the piece, where `off` is the station's distance to the piece from above. Does that set hold the station, the feet and nothing that could cross the trim unseen?
   - On a plane the reach is unbounded. Is "under a quarter of the reach" vacuous there, and is anything else needed?
   - Is the station's chart point (`chart_point` of the projection's middle) a point of the set? What if `chart_point` lands far off it?
4. **Step 1 is sound.** `stop_clear(CELL_REGION_NEAR, run.low(), ball, error, band)` with `ball.reach = within`.
   - Is `NearRun::low()` a certified bound from below on the piece's distance to the stop, at every cut?
   - Does "clear past the certified error" mean the stop cannot cross the set?
   - Can a stop the walk does not read (`Unreadable`), or a band-errored stop, pass?
5. **Only what it claims is read.**
   - `by_projection` returns `None` for:
     - a posed window;
     - a non-plane face;
     - a non-line part;
     - a singular foot.
   - `RegionMemo::near` returns `Undecided` for a placed window.
   - The row stubs answer `RegionAsk::Near` with `Undecided` (one answers `Inside`; check which and why).

   Is any other path able to reach `Outside`?
6. **`Inside` and `Undecided` change nothing.** Is the reading before this unit still what runs on them? Check that no verdict that was `InBand` or a refusal on main becomes `Clear` except through claim 1's argument.
7. **The DESIGN sentence is unchanged, and the unit is a means under it.** The orchestrator ruled, without Ev, that B reads `[topology.tiers]`'s "bounded from below over the face's surface less what is decided outside its trim" directly. Judge whether that is true. A reading that changes what the principle decides is a finding: it waits for the project owner.
8. **The 1e-12 stand-down is honest.**
   - The slotted pyramid's rest row stands down under ε = 1e-10 and skips slots under a thousand ε.
   - The P3 row says the residue is the `Interval` plane's projection width, which leaves the placement `Undecided`, not wrong.

   Is the stand-down a test hiding a defect, or a liveness limit that is truthfully filed? Measure one case.
9. **The pins cannot pass empty.**
   - Re-run the author's mutants (M4, P1 and P2, as defined in the PR body or the row).
   - Add your own:
     - step 1 skipped;
     - the reach taken as `near.within` alone (`off` dropped);
     - `run.high()` in place of `run.low()` in step 1;
     - `Outside` answered where the station is `OnEdge`;
     - the projection taken without the hull branch.
   - Report which rows go red, by name.
10. **Cost and filings.**
    - Time the new rows alone in the gate profile. The bars are 0.25 s for a row in a file the diff edits and 1 s for any row.
    - The lane reports the slotted pyramid's rest rows at 0.86 s and 1.09 s, and the neck's at 0.26 s and 0.30 s, all in the slow set.
    - Do the `work/` edits say what was measured and no more?

## Emphasis for the style lane

- **One comparison, one home.** `stop_clear` is shared by the cell reading and the placement. Is anything else spelled twice: the reach rule, the station's placement, the hull branch?
- **The argument at the site.** Do `by_projection`'s and `Near`'s docs prove what they claim, in a form a reader can check against the code?
- **Stubs.** The `RegionAsk::Near` arms of the row stubs: do they say why they answer what they answer?

## Runs

Reviewer runs are unique signal only:
- your own probes and mutants;
- the author's mutants, re-run on this head.

State each by its definition in your report, so anyone can re-run it. Your verdict rests on what you run yourself and on the author's listed runs, which you may spot-check. Hosted CI is read by the orchestrator.

How to run:
- **Builds:**
  - Use one `CARGO_TARGET_DIR` outside the checkout (`/home/user/review-target`). A cold build is 16 to 20 minutes, so build once.
  - Gate-profile builds of the sweep tests need `CARGO_BUILD_JOBS=3`, or the compiler is killed for memory.
  - Time rows at the gate's settings, opt level 1 through CI's `CARGO_PROFILE_*` environment. Read `.github/workflows` for the values.
  - One build at a time.
- **Long runs:** launch anything that outlives a 600 s foreground call `setsid`-detached, and poll it in the foreground. Never arm a waiter.
- **Scratch:** keep private scratch in `~/.local/share/cad-work/placement-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`. The unit's rows: `cargo nextest run -p topo --lib margin_rows rest_rows part_distance`.
- **The known red:** `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` is red on main, filed as `work/embed/main-red-the-recourse-roster-has-no-line-for-9654s-collapsed-side-names.md`. Check only that this unit's carrier, `CELL_REGION_NEAR`, is not among its failures.
- **rustdoc**, if you change or add docs on a probe: `RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" cargo doc --no-deps --document-private-items -p topo --all-features`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/rest-trim-bound`.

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

Begin the report's first line with `PLACEMENT REVIEW` and nothing else identifying.
