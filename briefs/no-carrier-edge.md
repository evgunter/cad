You are an IMPLEMENTER lane for the ONEROUND program of this repository (a B-rep CAD kernel in Rust). The ONEROUND orchestrator (cloud session `session_01EdpJs4dRmhgaKbdqQzfNmw`) dispatched you; report to it with the `send_message` tool, and to nobody else. Do not look at any other session with the session tools.

YOUR BASE is `origin/oneround/ev-no-carrier-edge` (PR 8277: Ev's approved text for `crates/topo/src/null.rs`'s module doc and its fork-log row), with `origin/main` merged into it. Create your branch `oneround/no-carrier-edge` from that merge. Push interim commits, after every coherent step, to `origin/oneround/no-carrier-edge-wip` (no PR on it). When the unit is whole, push `oneround/no-carrier-edge` ONCE and open your PR against `main`, not a draft. Its body says it carries PR 8277's text, which I close unmerged once yours lands. Every later push to that branch cancels the hosted run in flight, so a pass is one push. Merge `origin/main` in (merge only, never rebase or force-push) before that push.

READ FIRST, in full:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md` (binding);
- your row `work/oneround/an-edge-with-no-locus-of-its-own-has-no-carrier.md` (the spec);
- PR 8277's body and comments (`gh api repos/evgunter/cad/pulls/8277 --jq .body`; `gh api "repos/evgunter/cad/issues/8277/comments?per_page=100"`). Ev's answer is the comment by `evgunter` with no parenthesised role tag: "1. i don't have the full context, but the placeholder sounds bad, so removing it is presumably good 2. sure";
- `docs/DESIGN-FORK-LOG.md`'s row 8277;
- the two measurement reports on `origin/oneround/null-joint-probe`: `analysis/oneround/null-joint/report.md` (at `0eef3ca8c2`) and `report-2.md` (at `870903763`);
- `crates/geom-core/README.md`'s "Float rounding" section;
- DESIGN `[verdicts]` and `[tolerance.recourse]`.

THE PRINCIPLE YOU BUILD UNDER: one concept, an edge with no geometry of its own, has one representation, the carrier-less entry. Nothing states a region an edge does not occupy, and nothing decides that two points are one by comparing their bits (Ev on PR 3156; the gate `scripts/gates/bit-identity-consumer.sh`). Two stored points are one point when their distance, decided in the band, is Zero. That is the same-point read `vertices_meet` makes today (`k_stats::decide_magnitude_reported(Margin::norm3(a − b), Band::linear(tol))`). You add no door to `geom_core::running`, and no `f64` rounding charge, pad, ulp count or `EPSILON` multiple anywhere.

THE ROW'S FIGURES ARE HYPOTHESES ABOUT THE TREE. They were measured on 2026-12-05/06, and main has moved since (PR 7272's box check now runs inside the mint, `MintedEdge::minted`; main deleted `certify_carrying`; `crates/mesh/tests/split_rulings.rs` is gone). Check every site and every figure you rely on against your base. A site that has moved, gone, or is not what the row says is a correction you report.

WHAT YOU BUILD (the row's "recommended final state" and "What the unit converts"):
- `EdgeCurveSpec::self_loop_circle_at` (the placeholder unit circle) goes, with every reader that recognises it by shape: `chord_join::lone_site_placeholder`, the circle arm in `splitting/containment.rs`, `fate::along_spec`, `chord_join::closed_edge_spec`. Every edge with no locus is the carrier-less entry. The session-box clause is unchanged.
- **A null joint** (`mef`/`mekr` null forms, as `mev_null` does) sits on one `PointKey`. It is refused typed across two keys, and its kill moves nothing: what `kev`'s docs assume today becomes what the mint checked.
- **A move** joins two vertices on two `PointKey`s:
  1. the distance between the two stored points is decided in the band: Zero joins, apart refuses typed, in band escalates;
  2. one vertex is rebound onto the other's key;
  3. every edge ending at it is certified again (`certify_rebased_run` over its fan).

  A refusal leaves the body untouched. `fuse` makes the move first, then the null joint. `Body::share_point`'s callers, both the seam-tied classes (`point_classes`) and the record-tied ones (`record_classes`), go through the one move door.
- The full revolve (`sweep/src/revolve/full.rs`, three null joints) shares the key where it copies the point. Whether it goes through `fuse` (`pub(crate)` today) is your call; say which and why.
- The blend (`sweep/src/blend/surgery.rs`: `mef_trim`'s one-foot arm, `lone_host_trim`) states its real closed trim circle at the mint.
- The chord sugar at a one-vertex site (`topo/src/euler.rs`'s `NewCurve::spec`, `topo/src/splitting/reassembly.rs`), and `step-import`'s self-loops through it, are carrier-less until described.
- The sentences "bitwise coincident … never zips approximately" in `zip.rs`, `fuse.rs` and `certify.rs` are replaced with what the code now does, not made true.
- Name the entry (it covers a self-loop whose final curve has positive length: "no carrier", not "zero length"). If the name binds other programs' public surface, send me the choice before the push.
- `sweep`'s `session_box_reach::a_full_revolves_seam_placeholder_past_the_box_refuses_a_cone_inside_it` becomes the cone's build: with no placeholder circle there is nothing past the box, so that cone, wholly inside the box, builds.

STILL OWED BY THE ROW, shown in the PR:
- A blend's real trim circle minted at the session box's face, inside a real blend.
- The rows that read a point on the circle (`split::tests::split_self_loop_edge`) state a real circle.
- The margins of the before and after fan runs where a verdict is close.

WHAT MUST BE TRUE AT THE END, shown rather than asserted:
- **Base against head, counted,** over the `ci` sets of topo and sweep at ε 1e-12, 1e-9 and 1e-6, and five more crates at 1e-9 (as report-2 did): every row by outcome. Nothing that builds today refuses or escalates. The site rows the ~1,077 failed walks dropped will now exist: count the row and decision-ledger moves and say what they are.
- **Newly refuses:** any class of valid bodies that built on base and refuses on head is sent to me BEFORE you push the PR branch, with one body.
- **Mutants:** the move's distance read replaced by a bit comparison; the move without the fan's re-certification; a null joint across two keys admitted. Each goes red on a named row.
- **No bit-identity reader** is added. `scripts/gates/bit-identity-consumer.sh` passes, and its list loses whatever the unit retires.

GROUND. This ground is not ONEROUND's alone: `topo`'s Euler doors and `fuse` (TOPO), `sweep`'s full revolve (LATHE), the blend surgery (BAND), the split's lone sites. Run `python3 scripts/work.py territory --base origin/main` early and before the PR. Tell me at once which programs have a row IN FLIGHT (`dispatched` or `review`) on a function you change, and leave a coupling note on each such program's `log.md` in the PR.

HOW TO WORK.
- Interim pushes go to the `-wip` branch, often (a preempted container loses unpushed work); the PR branch gets one push per pass.
- Hosted CI is the verification of record. After the push, confirm a run started for your head (`gh api "repos/evgunter/cad/actions/runs?head_sha=<sha>"`; only `gh api` REST works here). A PR that conflicts with main gets no run (`git merge-tree --write-tree origin/main HEAD`). Poll the run in the foreground until it concludes, read `gate ok` and the step conclusions, and report in the same turn. Never end your turn with a build, a test or a CI wait still running.
- A red you meet is yours until you have run it on your merge base and seen it there; name no cause you have not read or run. Read GREEN's `work/green/main-red-*` rows before you call a red yours or not. When you reproduce a slow-set red, use the slow job's settings (ci.yml `slow:` env plus `RUSTC_WORKSPACE_WRAPPER=scripts/rustc-test-crates-opt0.sh`).
- Never arm waiters or background chains. A job that would outlive a 600 s foreground call is launched `setsid`-detached and polled in the foreground. Use one `CARGO_TARGET_DIR` of your own, outside the checkout, and a private scratch directory. Read `git status` before every `git add`.
- No baseline is a target to preserve. A pinned value, count or golden that moves is re-baselined, and the PR says what moved and why. A test that pinned only the placeholder is deleted; a test that pinned behaviour through it is re-stated on the behaviour.
- A fast-set test you add or edit costs under 0.25 s on the gate's scaled clock, or goes in the slow set in the same PR. Never print `.config/nextest.toml` whole.
- A public signature that changes also breaks `demos/tour` and `demos/wild`: `(cd demos/tour && cargo clippy --all-targets -- -D warnings)`, and the same in `demos/wild`.
- The PR body is the logical documentation: per site what went and what stands in its place; what moved, counted; corrections to the row; rows filed or edited. Comments state invariants, not history. Name no reviewer, review arrangement or model.
- Tracker: do not close your row (I do that when the unit lands). File what you find outside your fence on the slate of the program that owns the path. `python3 scripts/work.py lint` must pass.
- If a DESIGN QUESTION appears (several viable answers, the choice binding other units or another program's public surface), do not pick: send it to me with what you found, and carry on with what it does not touch.

FINAL REPORT, by `send_message` to me, at most 150 lines:
- the PR number, the head sha, and the hosted run id with its conclusion (each red in it, with where else you ran it);
- per site, what was done;
- what moved, with counts;
- any class of bodies that newly refuses or changes its answer, with one body of each;
- corrections to the row;
- rows filed or edited, and programs with work in flight on your functions;
- any deviation from this brief.

Then stop and wait: a review follows, and its fix list comes to you once.
