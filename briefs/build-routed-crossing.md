# wedge-clears: build the conviction by a change of side (Ev approved PR 9184)

You hold `embed/wedge-clears` (PR 8359) at `b5cfbedd5a`. Ev approved PR 9184 on 2026-12-14 ("yes of course, very weird that this wasn't there already!") and it is merged: `[topology.tiers]` on main now carries the paragraph **"A pair of cells shown to cross."** Read it on main in full before you start; it is the contract, and this brief only says how the unit meets it.

- **Standing discipline:** `docs/prompts/implementer-discipline.md`, by path, in full.
- **First:** merge `origin/main` into the branch (merge-only), and re-run the rows you own on the merge before building anything.

## What to build

1. **The reading.** Two cells are shown to cross when one cell holds two points decided more than the band from the other face's surface, on opposite sides of it, joined by a path in the cell that is decided inside its own face, and every point where that path can meet that surface is decided inside the other face's trim, off what the two cells share. Read it as enclosures:
   - the two sides are signed distances decided past the band (closed form where the carrier has one, e.g. `Psi::Implicit`); nothing inside the band is read;
   - the rest are placements in the faces (trim containment), not distances;
   - no length, count, depth or reach constant decides it. Where a search needs a reach, it is searched, not fixed.
2. **Where it is read.** Only where it is cheap: seek a common point of the two cells first, or read at subtree roots; the designers' two prototypes differed by an order of magnitude on valid bodies (flat cone 86 s → over 900 s; control tongue 101 s → 134 s) on exactly this. Where it is read changes cost only, never which body is accepted; say in the body where you read and why.
3. **Scope.** The clause covers any two cells. Write the reading once, for a pair of cells, with nothing routed-specific in its signature. Call it at least wherever a routed pair splits; whether the unrouted walk calls it too is yours to measure and report (cost and verdicts on the drum, the lune and the tour). **Distance's conviction stays where it reads** (pieces that do not meet). Whether distance stops convicting beside a vertex the faces share alone, or for a face against itself, is NOT this unit's (PR 8359's classes 2 and 3).
4. **The outcome and the witness.** The walk's outcomes gain one conviction: a pair neither certified nor shown to cross is split; what never resolves ends at the budgets, as now. `Crossing` gets two variants: a **coincidence** (a separation within ε between pieces that do not meet; today's `distance` field moves here) and a **passage** (where it crosses, and the two sides it was shown by). E7 and `Embedding::Crosses`' doc name both. Design the outcome as one enum growing, not a patch beside it: designer B's class is that "walks to the pair budget" is main's since PR 8930 (`work/embedcone/a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget.md`), where typed-stuck would be the "cannot" for touches at a shared cell. Do not build typed-stuck here; shape the enum so it fits, and say how in the body.
5. **Free-form carriers.** With no side presented on a carrier, the reading does not fire and the walk goes on as today. File one row (P2, on this slate) for an existence test on a box (interval Newton or Miranda) as the way to present a side there, with what you measured, unless the reading presents one cheaply already.
6. **The `Departure` refusal text** names the shared edge whichever pair did not certify (`a-departure-refusal-names-the-shared-edge-when-the-undecided-pair-lies-elsewhere`, P3). Fix it here if the text is in the code you touch; otherwise leave the row.

## Rows

- **The crossing rows** (the tipped base, the seam cylinder, the carvetail, the graze row, the mitre, the tongue rows, the dip grid, the face-through grid): told `Crosses` with a passage witness, at the depth the shape needs. Name each row's time on the head against `b014f389d8`. The fast-set tongue row should come back under the 0.25 s bar; any row that cannot goes to the slow set with its measured time.
- **Valid bodies the certificate cannot yet certify** (the control tongue, the turned flat cone) keep pinning "never `Crosses`".
- **The far-corner grid** is not a crossing (an edge or corner within the band, no passage). It stays at the budget until near-run's part ask lands. Do not make this unit end it.
- **The carvetail fold.** Designer B's probe reads it as a transversal crossing off the seam, not only a wedge inversion at the seam, as its row's doc says. Check with the passage witness and correct the doc to what is true.
- **Mutants, built, each red on a named row, the tree diffed clean after:**
  - sides read without the trim placements;
  - one side only past the band (the other in it);
  - a side read inside the band (reach under the band);
  - the crossing point taken as decided (one point placed by the intermediate value theorem instead of the set);
  - the cells' shared part not excluded.
  The second and third must convict a valid body on some row (an edge stored ε off at a shallow angle θ crosses in a strip about ε/sin θ wide at depth about ε): build that row if none exists.
- **No body main certifies may refuse** on the head, and **no body the head certifies is invalid** in anything you run. A body that is newly told `Crosses` where main told it something else is listed in the body with its witness.

## Gates (all, on the final head)

- `scripts/gates/` whole, as `ci.yml`'s lint job runs it (`GATE_BASE` = main's sha), including the separate `ci.yml` step `payload-rung-sweep.py --check`;
- rustfmt;
- `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`;
- the doc gate;
- `python3 scripts/work.py lint`;
- the endpoint census: geom-core's `certified_endpoint_census`, run with `--run-ignored all --ignore-default-filter`; a read site you add asks first whether its enclosure certifies;
- the fast-set bars (`scripts/check-fast-set-times.py`): 0.25 s for every test in a file the diff edits (file-level), 1.0 s for every fast test;
- topo and geom-brep at ε default, 1e-6 and 1e-12; sweep's embedding rows; the slow set's rows in every file you edit; the tour (`demo-tour` at 1e-12), with summed walk time against main.

## Report and rules

- Report to the orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`) with `send_message`: the head, what was built, where it reads, each row's verdict and time head-against-`b014f389d8`-against-main, the mutant table, the gates, the costs (drum, lune, tour, slow set), the rows you filed. Then freeze. The same pair of reviewers takes a delta round on the frozen head.
- Commit and push to `embed/wedge-clears` after every coherent step. No trailer on commits. Do not open or edit PRs.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, record its PID, and poll it in the foreground. Never end a turn with background work active.
- Your own `CARGO_TARGET_DIR`, outside the worktree; your own scratch directory, never the session scratchpad.
