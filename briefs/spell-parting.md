# Lane `heldrecords/spell-parting` — the parting's row is spelled in input cells through `spell`; the Boolean's rows admit no result cell

Row: `work/heldrecords/editor-core-cannot-name-a-partings-result-cell-row.md` (P1, design: true). It is designed now, so read it whole. Also read:
- the parked P2 `plane-lines-cite-the-partings-own-row.md`;
- `work/coincide/a-sweeps-result-cell-row-is-not-named-or-proven-by-the-document.md` (the half revolve's caps).

Branch `heldrecords/spell-parting` off `origin/main`; PR base `main`.

## The design (three designers converged, 2026-12-07; no ratified text changes for the Boolean)

- **The parting is the outlier.** `boolean/ops.rs` `spell` is "the one door a decision's cells pass to become a row's". It reads a cell the op made back to the input cell it lies in, widens a minted vertex to its edge or face, restates a point decided on a widened cell as a `Meet` of input cells, and refuses `JoinDesync` where widening would change a non-point relation. `join_rows`, `respell_through_cuts` and `material.rs` `respell` all pass through it. `slit.rs` `edge_on_face` alone writes `RowCell::Result` directly, on `kept`/`on` after the parting's own division. Those are not the cells it read.
- **The verdict is a function of the operands' carriers.** `holding` → `carrier_on_surface` reads the edge's carrier on the face's surface. Carriers are unchanged by merge or division, so the row is keyed in the input cells those carriers belong to: the `(edge, face)` it read, spelled through `spell`. That is what [coincidence.door] already says: "names its cells as the reads they entered the deciding operation through and their names there".
- **The Boolean's output rows admit only Input|Tool cells, by type.** `RowCell::Result` stays only on rows a body or construction decides about its own cells: the at-rest census, and `Body::one_record_across` (the half revolve's caps). editor-core's `name_rows`, for an operation node, then sees no result cell by type, so its `unreachable!` goes. Choose the type shape (a parameterised `Coincidence<Cell>`, two row types, or other) and say why.
- **No new `NamedCell` variant.** The caps (not this lane's row) will be named `Entity { input: own_read(node), Cap(Start|End) }`, the way the fold names its own cells (`eval/wire.rs` `own_read`, `in_member_space`). If your type split needs editor-core to name own-construction rows somewhere, use that shape. Do not build the caps' naming beyond what the type split forces.
- **A rider edge with no input spelling** (a section edge minted in a third face) refuses typed at the parting, as an `EdgeInFaceGap` variant whose name says that. It must not fall through to `JoinDesync` or a panic. No door reaches it today; pin it if you can build it.

## Owed
1. **Verify the premises first and report any that fail:**
   - which body `holding` reads (join stage, or the result after earlier partings in the loop);
   - that `spell` fits the parting's `(edge, face)` directly;
   - that the door's carrier-pair rung (editor-core `coincide`) handles an edge × face `OnCarrier` pair on a plane and on a curved floor. `SplitOn` is edge × tool.
2. Re-key `edge_on_face`'s row through `spell`. Thread what it needs from `boolean/ops.rs` to `part_riders`.
3. Enforce the type split. Remove `name_rows`' `RowCell::Result` arm.
4. **A possible defect to settle (from the weighing):** today, in the cut-in and material re-entry paths, the parting's result-keyed row passes `respell_through_cuts` (`continue` on a Result cell) and `material.rs` `respell` (`Ok(())`) without being re-keyed. Before your change, probe whether that leaves it keyed in an intermediate arena. Say what you found: under your change it is gone by type, but it may be a live wrong-row bug on main worth naming in the PR body.
5. Then do the parked P2 `plane-lines-cite-the-partings-own-row` in the same PR if it falls out cheaply. Plane lines cite the parting's own row, now input-keyed, and `line_backing`, `LineBacking::Structure` and `EdgeInFaceGap::Unbacked` retire. Its WIP margin pin and mutant are recorded in that row. If it is not cheap, say why and leave it for a follow-up. Either way, answer the open item: a `Structure` chord whose edge and face come from ONE operand is that operand's meeting, carried ([coincidence.booleans]). Is a Boolean row owed there at all?
6. **File as rows** (`work.py new … --program heldrecords`, with file:line):
   - (a) `join_rows` silently drops, through `filter_map` with `?`, a class-zero row whose edge the op minted (`join_input_edge` → None for a chord or section edge). Check it against [coincidence.door] "a door that makes cells one on a class it read … records it". File it if it is a gap; note it if it is intended.
   - (b) Two editor-core refusals the designers hit while trying to build a repro. Re-run each and file what reproduces:
     - a V-ring revolved about y, subtracted from a block whose y=0 face holds the apex circle as a closed ring: `Naming(Emission "a copy of a corner held as several meets no recorded discard between them")`;
     - a straight V-keel along a ruling of a revolved cylinder, wall to wall: `ResultInvalid { DescriptionNotAdjacent, MergeableFacesAtRest }` on the revolve's seam after the ruling divides the lateral face. `heldrecords/output-merge` may fix the MergeableFacesAtRest half, so tell the orchestrator if it is the same class.
     - Fixture hint: `slid(doc, Operand::output(ring,0), block, …)` resolves the Revolve port.
     - Link the coincide caps row's `refs` to this one.
7. **Parallel lanes in the same files:** `heldrecords/output-merge` (`boolean/ops.rs`: a second coplanar merge after the parting) and `heldrecords/rim-wrap` (`boolean/slit.rs` `part`/`part_riders`/`joined`). Keep your diff narrow at those sites. Merge main as they land.
8. Evidence: the bar in `briefs/common.md` against the merge base. Hosted `probe.yml` for the topo, sweep and editor-core ci profile at default ε and 1e-12, including the unfiltered editor-core suite. You may push `heldrecords/spell-parting-base`.
9. Report: head sha, the premise checks, the type shape, the intermediate-arena finding, the rows filed, the per-test diff at both ε, `gate ok`. Do not merge.

Review tier: dual (two Opus 5.5 reviewers; the user asked for Opus throughout, so the protocol's Fable seat runs on Opus). The reason: it changes the row type every door reads, which is broad and hard to change later.

Standing rules: `briefs/common.md` on this branch.
