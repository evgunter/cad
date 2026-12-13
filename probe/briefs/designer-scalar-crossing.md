You are a DESIGNER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You build nothing, push nothing and comment nowhere: your deliverable is one report, sent to the orchestrator.

## Read first, in full
- `docs/prompts/designer.md`: binding. It says how to question the framing, how to treat ratified text, what to weigh, and the shape of the report (`## For Ev` first, unsigned; `## For the orchestrator` after; ≤ 150 lines).
- `CLAUDE.md`; `memories/ev-profile.md` (Ev prefers differential-geometry language to CAD jargon, and catches hand-waves).
- `docs/DUAL-DESIGN.md` whole (DL1 to DL6: what a dual is, and DL3, "a dual never passes a gate: each finish copies the base out"); `docs/DESIGN.md` `[scalars]`, `[unrepresentable]`, `[simple.conditioned]`, `[simple.checks]`, and whatever it says of certificates and of who may mint one.
- **The tree to read is PR 8523's branch, not main**: `git fetch origin boxfinish/body-scalar-map` and read at `4cc574df47` or later (the PR is approved and lands today; what it adds is half of this question). `gh` porcelain does not work here; `gh api repos/evgunter/cad/pulls/8523 --jq .body` gives its body.
- The row, on that branch: `work/boxfinish/a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries.md`.

## The problem
A geometry record (a curve, a surface, a frame, an edge's curve with its certificates, a whole body) is generic over its scalar, and the kernel moves records between scalars: f64 to an enclosure or a dual, a dual to its base, a number to its value. On PR 8523's head there are three ways to spell that move, built at different times for different callers:

1. an inherent `map_scalar(lift)` on each geometry family (`crates/geom/src/scalar_lift.rs` and its leaves; about twenty definitions, several hundred call sites across geom, geom-brep, topo and profile, many in tests);
2. `geom_core::value_view::OverScalar::map`, behind `Real::view` and each family's `value_view()`;
3. `geom_core::scalar_map::MapScalar::crossed_to`, with its derive and the sealed `Lift`, which PR 8523 adds as the map a body's copy-out is made of (`crates/topo/src/copy_out.rs`).

They are not three names for one function. On an approximating surface the first carries the surface's `OffsetCertificate` across as data and the third drops it, so that the target earns it again; on an edge's curve the third re-states a spec and re-earns, and there are `carried` constructors beside it that keep certificates. Until PR 8523's fix pass the trait's method had the inherent method's name, so method syntax silently picked the carrying one.

**What needs deciding: what the final state of the code should be for moving a record between scalars.** What a crossing is and what it promises at each pair of scalars it admits; what becomes of a certificate, a reach, a unit-length or orthonormality invariant, a stored reading, when the record under it crosses; how many doors there should be and what each of the present three is evidence of. Say what the issue is evidence of before you say what to do about it.

## Where to look (facts, not candidate answers)
- The three sites named above, each one's module doc, and who calls each (grep; separate production callers from rows). `Lift` and its implementors (`ValueChannel`, `Embed`, `Certified`, `Stated`, the slot dual's) and what each one's module-doc sentence says its image is.
- What already disagrees or is already filed, as evidence about the class:
  - `work/boxfinish/a-plain-build-carries-certificates-that-claim-less-than-the-record-as-it-stands-earns.md`, `…/the-gathers-finish-re-derives-certificates-its-moved-members-carry.md`, `…/a-lifted-copy-reads-exact-structure-on-the-value-channel-in-three-lanes.md`, `…/an-incidence-certificate-lifts-an-edges-residual-to-plain-interval-over-a-box.md`;
  - `work/scalar/unitvec3-map-scalar-takes-any-closure-so-a-witness-can-be-scaled-off-unit.md`, `…/a-value-view-door-may-return-a-number-and-spline-walls-feet-do.md`, `…/the-value-view-audit-left-four-reader-chains-untraced.md`, `…/f64-data-left-lifted-when-the-built-at-t-unit-closed.md`, `…/a-dual-over-an-enclosure-squares-a-frame-by-the-plain-formula-where-its-base-encloses-it.md` (the last filed by PR 8523: at a dual over an enclosure the copy is not the enclosure's own build);
  - on `origin/boxfinish/gather-carries` (PR 7723): `work/boxfinish/rigid-motion-map-scalar-carries-a-mirror-as-a-rigid-motion.md`;
  - on `origin/boxfinish/storing-door` (unmerged, stacked on PR 8523): which proof types gain or lose `MapScalar` there and why.
- `EdgeCurve::carried`, `ApproxSurface::map_scalar`, `ApproxSurface::spec_by`, `EdgeCurve::restated_spec` in geom and geom-brep; `HoldsNoScalar` and what the derive refuses.
- What a caller of each door needs: for each production use, what breaks if it went through one of the others, or did not exist.
- Ev on duals, for provenance: PR 8350's thread (`gh api repos/evgunter/cad/issues/8350/comments --jq '.[] | select(.user.login=="evgunter") | .body'`).

Check the premise before you build on it. In particular: is "three spellings" one phenomenon or several (a value view may be a different operation from a crossing; a move that carries may be a different operation from a copy that re-earns); and is each sentence you would lean on or change Ev's ruling, a designers' agreement the orchestrator took, or agent-written text (`git log --all -S'<short phrase>' -- <file>`).

## What I am not giving you
Candidate answers. The options are yours to find, including that nothing should change, or that something ratified should. If a measurement would decide between answers, say exactly which, on what, and which way each outcome points: a probe lane can run it.

## Report
One message to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, and printed as your final message. `## For Ev` first, forwarded as written, so: unsigned, naming no model and no lane; the recommendation first; every term defined; `sure` / `likely` / `unsure` on the recommendation and on each load-bearing claim. Then `## For the orchestrator`. ≤ 150 lines in all. If the brief is too thin to design from, return early with your questions.
