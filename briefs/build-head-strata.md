# Build: the rest head reads three strata (row C, item 3)

You are an EMBED implementer lane (Opus). Read first, in full:
`CLAUDE.md`, `docs/prompts/implementer-discipline.md`, `work/README.md`.
Then read the design you are building, row C's **Decided** section:
`work/embed/a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim.md`
(on `embed/rest-trim-bound`). Its record is
`analysis/design-fork/embed-rest-head-sliver`. The design is settled
(two designers converged; a means under PR 9619's ruling, not Ev's).
Do not re-open it. If the code shows it cannot be built as written,
stop and report why.

## Branch

Start a new branch `embed/rest-head-strata` from
`origin/embed/rest-trim-bound` @ 48f75dc8b6. That head holds items 2
and 4: the placement of a connected set in `cell_region`
(`near_region_lifted`, `Near`, `NearPiece`, `RegionAsk::Near`,
`Regions::near`) and B reading it (`part_distance::by_projection`).
Read that diff first (`git diff 93420ca27d 48f75dc8b6`).

The stack under you is not yet on main:
- `embed/rest-of-an-edge` is PR 9669. Its fix lane is still pushing
  there, touching the stall stop, `head_level` and the RestLine stop.
- Stay off the stall stop and `head_level`.
- When the orchestrator says 9669's fix pass has landed, merge it in
  (merge only, never rebase).

## What to build: item 3

The head (`within_band_from`, `piece_within` in
`crates/topo/src/clearance/part_distance.rs`) reads three strata of
the other face's closure: its surface, each boundary edge's curve, and
each vertex.

A piece is within the level of a stratum where:
- its feet on that stratum's carrier are decided on the stratum:
  - a vertex: trivially;
  - an edge: the foot parameters lie within its span, past the end
    vertices' error;
  - the surface: **Inside** its trim, by the placement at
    48f75dc8b6;
- and the enclosure of its distance to the carrier is within the
  level.

"Both ends suffice", by convexity, is how that enclosure is made
exact for a straight piece against a line or a plane. It is a means
inside the arm.

Remove the station arm, the plane chart-box arm and `foot_on`'s
guessed point. The Lipschitz arm stays, last. A carrier with no
closed-form foot keeps the Lipschitz arm; with item 1, it refuses
honestly on budget.

Item 1, the refusal as a typed budget, is the 9669 fix lane's. Do not
build it.

## Expected, and what to measure

All with the rest ask wired locally (uncommitted), the way the
placement lane measured.

Expected:
- the taper (`crates/topo/src/near_run_bodies/rows.rs`,
  `the_taper(clear(), …)`): the head passes the stop's error in about
  17 cuts and reaches its leave at about 0.22 in log cuts;
- both EMBEDCORNER junction shapes reach their tangent leave (about
  6.6e-5) in log cuts.

Unprobed until now; measure and report each:
- the lens wall
  (`crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`);
- the ruling witness's 136 `Sliver`s;
- the turned pose's B ∖ A;
- the taper with P's chart turned 45°.

For each body in the placement lane's table (cube, pyramid 1e-3 and
1e-6, neck 100 and 0.5, tongue), report head cuts and rest time before
and after.

## Rows and mutants

Add rows that pin each stratum's arm:
- a piece decided on a vertex;
- a piece on an edge, inside its span and past it;
- a piece on the surface, Inside and Undecided;
- the taper's head reaching its leave.

Each row's doc names what it would turn red. Run a mutant per removed
or added arm:
- the surface arm read without the placement;
- an edge's span check dropped;
- "both ends" read on a curved carrier;
- the Lipschitz arm moved first.

Report caught or survived for each.

## Checks

- gates;
- clippy `-D warnings` (all-targets, all-features);
- the rustdoc step: `RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" cargo doc --no-deps --document-private-items -p topo --all-features`;
- `python3 scripts/work.py lint`;
- topo and sweep ci;
- the diff's slow filter;
- the ε sweep (`CAD_TOLERANCE_EPS` 1e-9 / 1e-6 / 1e-12) on new and
  edited rows;
- the slow-row cost bar: 0.25 s for any added or edited row. A slower
  row goes into `.config/nextest.toml`'s slow set with a timing
  comment.

## Report

Send `HEAD STRATA BUILT <head>` to the orchestrator session that
dispatched you, with the measurements, rows, mutants and checks above.
Push the branch; do not open a PR. If a design question comes up, stop
and send `HEAD STRATA QUESTION` with the code evidence (file:line).
