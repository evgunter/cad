**You are a designer lane of the EMBED program** in `evgunter/cad`, a B-rep CAD kernel in Rust: a solid is stored as faces, each a piece of a surface bounded by edges. You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/designer.md` (binding: it says what a designer does, how to weigh, and the shape of your report);
- `memories/ev-profile.md`;
- `memories/refusal-text-is-not-cause.md`.

Work on `origin/main` and on `origin/embed/wedge-clears` (head `b014f389d8`) as you find them. Build and run what you need to check a claim:
- use one `CARGO_TARGET_DIR` outside the checkout;
- launch anything longer than 600 s `setsid`-detached and poll it in the foreground;
- on this box size, set `CARGO_BUILD_JOBS=3`.

Change no file in the repository and push nothing.

## The problem

The kernel asks one question of every finished body: is its boundary embedded, i.e. do no two different points of the boundary coincide in space. The question is `topo::clearance::embedded` (`crates/topo/src/clearance.rs`). Its answers are `Embedded`, `Crosses` (with a witness pair of points), or a refusal saying the question could not be decided. Pairs of faces are cut into pairs of cells by a walk. Each pair of cells is either cleared by a distance, certified by a certificate (`crates/topo/src/injective.rs`: a proof that two cells meet only on what they share), or split again.

ε is the tolerance (1e-9 m by default). The band is ε to 10ε: a distance decided past it is clear, one under ε is a coincidence, and nothing is decided in between. `docs/DESIGN.md` states this for a body's boundary in the clause tagged `[topology.tiers]`.

**What has been decided.** Between two faces that share an edge, a distance can only clear. It cannot tell a parting inside the band from a coincidence, and main has convicted valid bodies that way. The unit that builds this is PR 8359, `embed/wedge-clears`. On it, a pair of cells of two such faces that no distance clears is routed to the certificate (`Bound::pair`, `distance_clears`). That is ratified in `[topology.tiers]` ("Between cells of the two faces themselves a distance only clears") and in `docs/ERROR-DESIGN.md` E7 on the branch.

**What needs deciding.** On a body whose two faces share an edge and really cross away from it:
- what ends the walk of their routed pairs;
- what the user is told;
- at what cost, to those bodies and to valid ones.

The certificate's outcomes are `Certified`, `Split`, `Refuse` and `Cusp`. On the branch, nothing on the routed path ever convicts. Three stops have been measured, and each fails one way or another:
- **A stop at a pair depth of 40** for routed pairs. It refuses the crossings as `Uncertified { .., arm }`, with no witness, in about 0.3 s on a fast-set row and in tens of seconds on the sweep rows. But it also refuses a valid body that main certifies: `A ∖ B` in PR 9056's row `the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`, `Embedded` on main. The same holds at depths 41, 44, 48, 56 and 64. At 80 that body certifies, but the crossing rows walk to the pair budget again. No depth separated the two.
- **No routed stop** (the per-cell depth floor only, the branch's head). Every crossing is refused as `Budget { Pairs }` at 65,536 pairs, also with no witness:
  - the fast-set row `tongue_rows::at_f64::rows::a_face_through_its_neighbours_inside_is_refused` goes from 0.2 s to 26 s;
  - the tongue grid rows go from 1–13 s to 100–780 s;
  - the sweep's tipped base goes from 43 s to 644 s;
  - the slow set gains about 1 h 15 min.
- **Main, before the unit.** The same crossings are distance's `Crosses`/`Violated`, with a witness, in seconds. That is the reading now forbidden between faces that share an edge.

The program's rules, which any answer must meet:
- no body main certifies may be refused;
- no body that crosses may be told `Embedded`;
- a count or a depth chosen ahead of the decision may not decide a verdict.

## Where to look

- **The filed rows on the branch.** Each one's statement of the question is its filer's, a hypothesis like mine:
  - `work/embed/a-routed-pair-the-certificate-never-certifies-walks-to-the-pair-budget.md` (the measurements above);
  - `work/embed/a-crossing-between-faces-that-share-an-edge-is-refused-without-a-witness.md` (`design: true`);
  - `work/embed/no-row-has-a-crossing-close-inside-both-faces-of-a-routed-pair.md`.
- **PR 8359's body**, for the routing and the rows that pin it: `gh api repos/evgunter/cad/pulls/8359 --jq .body` (`gh pr` porcelain does not work here). Its unit row is `work/embed/the-verifier-reads-a-separation-inside-the-band-as-a-coincidence-where-the-tiers-clause-says-ambiguous.md`.
- **`docs/DESIGN.md` `[topology.tiers]`:** search the tag; read the certificate's paragraphs and the asks. `git log --all -S'<short phrase>' -- docs/DESIGN.md` finds who wrote a sentence and whether Ev asked for it.
- **Ev's earlier answers that bear on it.** Read each PR's body and Ev's comments with `gh api repos/evgunter/cad/pulls/<n>` and `gh api repos/evgunter/cad/issues/<n>/comments`:
  - PR 7994 (this unit's design);
  - PR 8452 (distances asked of what does not meet);
  - PR 7319 (a body that does not pass may be told a different rejection, as long as it is never accepted);
  - PR 8533 (what the certificate may read, and the two kinds of reading).
- **The walk:**
  - `Walk::split`;
  - the pair budget and `max_cell_depth` (`crates/topo/src/clearance.rs`);
  - `Outcome` and the certificate's arms (`crates/topo/src/injective.rs`);
  - `RegionMemo::station` / `FaceContainment` (`crates/topo/src/`), for a point placed on or off a face;
  - the verifier (`ask.confirms`), which is main's source of `Violated`.
- **What a user sees:** how a refusal and a `Crosses` are worded on the way out (`topo`'s error types; `crates/editor-core`'s `self_intersection`).

## The report

Follow `docs/prompts/designer.md` section 5: a `## For Ev` section (forwarded as written, unsigned; do not name yourself or your model) and a `## For the orchestrator` section, at most 150 lines in total. Send it to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), then end your turn.

Two other designers are weighing the same problem. You will not see their reports until all are in, and you must not look for them.
