**You are a designer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust: a solid is stored as faces, each a piece of a surface bounded by edges; "B-rep" is that boundary representation). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/designer.md` (binding: it says what a designer does, how to weigh, and the shape of your report); `memories/ev-profile.md`; `memories/refusal-text-is-not-cause.md`. Work on `origin/main` as you find it. Build and run what you need to check a claim (one `CARGO_TARGET_DIR` outside the checkout; anything longer than 600 s launched `setsid`-detached and polled in the foreground); change no file in the repository and push nothing.

## The problem

The kernel asks one question of every finished body: is its boundary embedded, meaning no two points of the boundary that are different points of it coincide in space. The question is `topo::clearance::embedded` (`crates/topo/src/clearance.rs`), decided by a certificate (`crates/topo/src/injective.rs`) and, where the certificate does not hold, by a verifier that looks for two boundary points that coincide. Its answers are `Embedded`, `Crosses` (with a witness pair of points), or a refusal that says the question could not be decided.

Every geometric decision in this kernel is made against a tolerance ε, with a band around it: a quantity clearly above the band is one thing, clearly below is another, and inside the band the kernel refuses rather than guess. `docs/DESIGN.md` states that for a body's boundary in the clause tagged `[topology.tiers]`.

**What needs deciding:** what the embedding question tells a body two of whose faces meet along an edge and, away from that edge, lie a positive distance apart that is inside the band (a wall thinner than ε). Three things in the tree answer differently today:
- the verifier answers `Crosses`, with the two points as its witness (its doc: a separation in the band is a coincidence);
- `[topology.tiers]` has a sentence saying a reading inside the band refuses as ambiguous, never as holds or violated;
- tier 3 (the at-rest validity checks every finished body passes before this question is asked) passes such a body, and a test on main asserts that body valid at tier 3.

So a user who builds a sliver gets one of several texts depending on which reading reaches it first, and a body main's suite calls valid at one tier is rejected at the next. Decide what the body IS (not a finished body at all; a finished body whose question is ambiguous; a body that meets itself), what it is told, and what that makes of the clause's sentence, the verifier's doc, tier 3's check and the test. The clause is ratified text; `docs/prompts/designer.md` section 2 says how to treat it.

## Where to look

- The row: `work/embed/the-verifier-reads-a-separation-inside-the-band-as-a-coincidence-where-the-tiers-clause-says-ambiguous.md`, all of it: the body (a five-face sliver wedge from `contact9_side_codes::a_sector_parallel_at_a_short_arm_is_coplanar_only_if_its_bounds_read_on`), the numbers, what was read at which head. Its statement of the question is the filer's and is a hypothesis like mine. Re-measure what that body reads on main today before you rely on the row: it has moved twice.
- `docs/DESIGN.md`: the clause `[topology.tiers]` (search the tag; the long table row and the "Validity tiers" entry), and D-numbered decisions it cites. `git log --all -S'<short phrase>' -- docs/DESIGN.md` finds who wrote a sentence and whether Ev asked for it.
- `crates/topo/src/clearance.rs`: `embedded`, `Embedding` and its variants' docs, the verifier and the "strict site"; `crates/topo/README.md`'s clearance-engine paragraph.
- Tier 3's side: `crates/topo/src/edge_wedge.rs`, `crates/geom-brep/src/dihedral.rs` (check 4, the wedge at an edge read at stations), and RESTFRONT's rows `work/restfront/check-4-*.md`.
- Ev's earlier answers that bear on it: PR 7319 (a body that does not pass may be told a different rejection, as long as it is never accepted) and PR 7095 (how the departure of two faces from a shared edge is levered); read each PR's body and Ev's comments with `gh api repos/evgunter/cad/pulls/<n>` and `gh api repos/evgunter/cad/issues/<n>/comments` (`gh pr` porcelain does not work here).
- The gate that will ask this question at every finish: `work/embedgate/the-at-rest-gate-certifies-embedding.md`.
- What a user sees: how a refusal and a `Crosses` are worded on the way out (`topo`'s error types and the editor's rendering of them in `crates/editor-core`).

## The report

As `docs/prompts/designer.md` section 5 sets it: `## For Ev` (forwarded as written, unsigned; do not name yourself or your model) and `## For the orchestrator`, at most 150 lines in total. Send it to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), then end your turn. Another designer is weighing the same problem; you will not see its report until both are in, and you must not look for it.
