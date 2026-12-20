You are a DESIGNER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You build nothing, push nothing and comment nowhere: your deliverable is one report, sent to the orchestrator.

## Read first, in full
- `docs/prompts/designer.md`: binding. It says how to question the framing, how to treat ratified text, what to weigh, and the shape of the report.
- `CLAUDE.md`; `memories/ev-profile.md` (Ev prefers differential-geometry language to CAD jargon, and catches hand-waves).
- `docs/ERROR-DESIGN.md` whole, E12 above all (the read door; no site re-spelled for the box's sake). `docs/DESIGN.md` `[scalars]`, `[unrepresentable]`, `[simple.checks]`, `[loud-failure]`.
- `crates/geom-brep/README.md`: C7 (how a tangent intersection edge is certified) and whatever it cites.
- The row, on `origin/main`: `work/select/a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door.md`. Read main's copy; the trace below supersedes its "Not measured" paragraph.

## The problem
A box value is a value over a parameter box: each member of the box is one ordinary model. A rectangle drawn along exact axes, `w = 2 ± h`, every corner filleted at `r = 0.25 ± h/5`, validates as a profile over the box (`profile` `a_filleted_rectangle_along_its_axes_validates_over_a_box`). Extruded by 1, the extrude door refuses it with `DescriptionUncertified`, on a fillet's straight seam with its plane wall, check `TangentHull` (`geom-brep` `certify.rs` `tangent_gap_hull_sup`). The closing test is `sweep` `a_boxed_filleted_rectangle_keeps_its_fillet_axes` (`#[ignore]`d on this stop).

**A lane's trace** (main `d86c590da1`, ε 1e-9, `h = 0.01`, prints in `pcurve_cache::touch_enclosure` and `edge_nurbs::limb2_enclosure_as`):
- The edge is the bottom-left fillet's seam: a line from `(r, 0, 0)` along `+z`, with `x` read `[0.248, 0.252]`. Operand 1 is the plane `y = 0` (side `+1`); operand 2 is the cylinder with centre `(r, r)` and radius `r`, each `[0.248, 0.252]` (side `−1`).
- The plane's signed distance reads exactly `[0, 0]` on every part.
- The cylinder's signed distance carries the whole width, `[−4.06e-3, 4.06e-3]` on every part, and halving the edge changes nothing. The point's distance from the axis reads `|0 − r|` and the radius reads `r`: two enclosures of one parameter subtracted in certification arithmetic. The carrier and the surface are each lifted through their `Bounds` before anything is combined (`touch_enclosure` through `Limb2Net`). The loss is in the reader, not in either spelling the construction uses.
- The witness limb (limb 2) reads the same distance against the same cylinder, `[0, 4.06e-3]`, and decides it `Zero` through its free identity (`free_residual`: the line composed into the cylinder's implicit form, the carrier parameter free, is the zero form over the box). The touch reads the same number as a bare interval with no identity, and refuses.
- At every member the seam lies on both surfaces, so the separation is zero.

**What needs deciding: how should a tangent intersection edge's touch be read over a box, so that a separation zero at every member is read as zero, and what should the final state of the code be?** Whatever you find, include whether any ratified text has to change.

This row blocks a BOXFINISH P1 row (`work/boxfinish/fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction.md`, parked on it alone). That is the reason it is asked now, not a reason for any answer.

## Where to look (facts, not candidate answers)
- `crates/geom-brep/src/certify.rs` (`tangent_gap_hull_sup` and what calls it), `edge_nurbs.rs` (`tangent_touch_limb`, `limb2_enclosure_as`, `free_residual`), `pcurve_cache.rs` (`touch_enclosure`).
- Where free identities may be read: `scripts/gates/free-identity-allowlist.sh`, `geom-core`'s `predicate.rs` (`Decide::free_identity` and its doc), and their provenance.
- The read door (`crates/geom-core/src/sym/read.rs`, E12): whether, and through what, this touch's reading could reach the expressions it is built from.
- Other `TangentIntersection` edges that reuse a parameter between a surface's frame and its radius (a fillet against a cylinder, a chamfer, a revolve): would your answer read them too?
- Provenance of any ratified sentence you would change: `git log --all -S'<short phrase>' -- <file>`, and the PR's body and comments, in Ev's words.

## What I am not giving you
Candidate answers. Where the row or a lane names options, treat them as first thoughts, not as the option set. The options are yours to find, including that nothing should change, or that the thing to change is somewhere other than where the trace points.

If a measurement would decide between answers, say exactly which, on which body, and which way each outcome points: a probe lane can run it. A small measurement you can take yourself, take.

## How to work
Your checkout may be shallow: `git fetch --unshallow origin` before any `git log -S`. `gh` porcelain does not work here; `gh api repos/evgunter/cad/pulls/<n> --jq .body` and `gh api repos/evgunter/cad/issues/<n>/comments` do. Read each PR body as its author's account, a hypothesis. Local runs, if you make any: `CARGO_INCREMENTAL=0`, `CARGO_TARGET_DIR` outside the checkout, private scratch under `/home/user/designer-scratch/` (never the session scratchpad), foreground only, never end your turn with a job running.

## Report
One message to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, and printed as your final message. `## For Ev` first, forwarded as written, so: unsigned, naming no model and no lane; the recommendation first; every term defined; `sure` / `likely` / `unsure` on the recommendation and on each load-bearing claim. Then `## For the orchestrator`. At most 150 lines in all. If the brief is too thin to design from, return early with your questions.
