**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/moving-corner-s1-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9666, `embed/moving-corner-order-zero`**, at the frozen head `d5d3cec4697`:
```
git fetch origin embed/moving-corner-order-zero && git checkout --detach d5d3cec4697
```
- Its merge base with main is `27fb1809604476baeb57bac4163887e40e0543bd`.
- The diff is `git diff 27fb180960...d5d3cec469`. It touches:
  - `crates/topo/src/injective.rs`, `rest_facts.rs` and `validate.rs`;
  - a new row file, `crates/topo/src/injective_corner_on_its_edge_rows.rs`;
  - `docs/DESIGN.md` (`[topology.tiers]`, order zero, its last sentence);
  - two row files under `work/embed/`.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9666 --jq .body`; `gh pr` porcelain does not work here);
- `work/embed/a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners.md`, all of it;
- `docs/DESIGN.md`'s `[topology.tiers]`, all of it, and especially order zero and how a shared edge's error is held;
- `crates/topo/src/validate.rs` check 5 (`read_edge_incidence` and what it decides, at what level);
- the design round's converged proposal, `briefs/design-moving-corner-round6.md` on the branch `embed/w3-briefs`. All three designers accepted it. This PR builds one of its anchors, E's carrier end with check 5; the rest is a later unit.

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10).
- *The embedding question* (`topo::clearance::embedded`) walks pairs of chart cells. `sign_on` signs a presented piece against a separator; its `Zero::Point` arm handles a piece that meets the separator at one point, the corner.
- A *corner* is presented from the frame origin `o`, `e1`'s chart end at the vertex (`two_edges`, `present_plane`).
- *Sym* is the symbolic-family scalar: a body over a range of a parameter h, read as enclosures over the range.

**The change.**
- `planes_through`'s one-line arm builds its plane only through `plane(r, m)`, which mints `BuiltThrough(r.key)`. `On.built` carries it.
- `Presented.corner_edge` records which edge the corner was presented off, and whether check 5 read that edge On the face's plane (a new tier-3 fact, `Tier3Facts::on_plane`).
- Where the two name the same edge (and ψ is Linear, the map Affine, the face a Plane, and the corner asked is the rectangle's origin), `corner_on_its_edge` signs the corner zero in parts:
  - along the edge, zero by the plane's construction, not read;
  - off the face, check 5's decided error, not decided again;
  - the frame's departure from orthonormal, `A(I − G⁻¹)o`, decided zero at the band.
- This is an OR beside today's value read.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **"Along the edge, zero by construction."**
   - The plane is formed in floating or interval arithmetic: `n ⟂ d`, `q = L(t_mid)`. Does the built plane contain the edge's line exactly, or only up to the rounding of `n`, `d` and `q`? If only up to rounding, is that rounding carried anywhere, or is it dropped by "not read"?
   - Is `o` on that line, or on the edge's carrier within the edge's own error? Over a Sym family, does the line move with h while the plane was built once?
   - A corner that is on the separator only within something the read never bounds is a MAJOR. Demonstrate it with a value: a family member whose corner lies off the plane by more than the band while the read signs it.
2. **The provenance cannot lie.**
   - Can a `BuiltThrough` be minted for a plane that is not through the key's edge?
   - Are edge keys stable across moves, grafts, absorbs and default? Could a key name a different edge after one of them, while `on_plane` and `BuiltThrough` still match?
   - Is the chain-of-lines exclusion exact?
3. **The tier-3 fact is current.**
   - `on_plane` is carried by default, graft, absorb and moves. Is it ever stale: carried onto a face whose geometry changed, or onto an edge re-read since?
   - Is check 5's decision the one the read needs: the same level (ε or band), the same face, the same edge, and the same body?
   - A fixture carries none; is that the only empty case?
4. **"Not summed" is DESIGN's rule, applied as DESIGN states it.**
   - The corner's offset is now composed as: the edge's error (check 5's, held), plus the frame's departure decided zero at the band. Read `[topology.tiers]` order zero, and say whether this composition is what it allows ("held within ε … beside the error of the shared edge itself; the two are not summed"), or a second concession the principle does not grant.
   - Say whether "decided zero at the band" for the frame's slack matches the principle's "decided within ε". The orchestrator has a separate open row on that gap (`work/embed/order-zero-is-decided-within-eps-in-the-principle-and-at-the-band-in-its-means.md`), so report only what this PR adds to it.
5. **The frame's departure is the whole of what the chart placement adds.**
   - Derive `A(I − G⁻¹)o` yourself from the chart placement.
   - Is `I − G⁻¹` formed before `o` multiplies it, as claimed? Is the enclosure sound at Interval and at Sym?
   - Is any other term of the placement (the origin's own rounding, A's rounding) dropped?
6. **The gate is exact.** Each condition: ψ Linear, map Affine, face Plane, the asked corner the rectangle's origin, the same edge on both sides, `on_plane` held.
   - Can a non-origin corner, a corner whose sector turns through the plane (row (a)), or a corner off the other edge (row (d)) get signed? Build your own cases beyond the PR's rows.
7. **No false sign.** Build must-refuse cases: a Sym family where the edge leaves the face's plane by more than the band at some members, a plane through a line edge that the corner's face does not contain, and a face whose frame is far from orthonormal. Run each through `sign_on`, and through `embedded` on a body where you can build one. Any signed corner off the separator is a MAJOR.
8. **f64 cannot move.** The PR claims the value read decides first at f64, so no f64 verdict or receipt moves. Check by reading the order of the OR and by one f64 body run with the read on and off.
9. **The pins cannot pass empty.**
   - Re-run the author's four mutants (provenance ignored, no check-5 bound, frame slack dropped, along-part kept for the other edge).
   - Add your own:
     - `on_plane` taken as always true;
     - the corner-is-origin check dropped;
     - the frame slack read at its value without dividing by |n|;
     - `BuiltThrough` minted for chain-of-lines planes too.
   - Report which rows go red, by name.
10. **The DESIGN sentence** (`git diff 27fb180960...d5d3cec469 -- docs/DESIGN.md`).
    - Does it state what the code does, and only that?
    - Is it a means under the unchanged principle, or does it change what the principle decides?
    - If it changes what the principle decides, that is a finding: such a change waits for the project owner.
11. **Cost and filings.**
    - Time the new rows alone in the gate profile. The bars are 0.25 s for an added row and 1 s for any row.
    - Do the two `work/` edits (the measurement section and the `where_it_meets` row) say what was measured and no more?

## Emphasis for the style lane

- **The argument at the site.** Does `corner_on_its_edge`'s doc prove its three parts in a form a reader can check against the code? Does the provenance proof at `BuiltThrough`'s type hold up?
- **One rule.** Does the gate read as one condition, stated once?
- **The rows.** Read the new row file in full. Say how much of `injective.rs` you read.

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
- **Scratch:** keep private scratch in `~/.local/share/cad-work/moving-corner-s1-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`.
- **Body-level Sym asks:** the author found that every Sym notch body asked at body level runs out of memory in `shown_to_cross` → `where_it_meets` (the same on main). Cap memory (`ulimit -v`) and time on any body-level Sym run.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/moving-corner-order-zero`.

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
