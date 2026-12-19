# Merge addendum: near-run (PR 8408), the merges after the delta-3 head

Your delta-3 read was of the frozen head `9e7425bc19` (APPROVE from both). This addendum covers what came after it. Read only the merges you have not approved:

- **Merge 1:** `c50ae8dec6` (parents `9e7425bc19` and main `bf4bee2c0d`), then `b173afe47b` (`mvfs(…, FaceSense::ALONG)` in the near-run bodies' builder) and `a91260640d` (rustfmt). R1 has read and approved it. R2's read stopped at the usage limit, so R2 reads it here.
- **The closing commit** `517f9b717a` (the delta-3 notes, A to E). The orchestrator has read it; you need not.
- **Merge 2:** `4321b9f37a` (parents `517f9b717a` and main `289bf39827`). Both of you read this one.
  - Against the true base `bf4bee2c0d`, only `.config/nextest.toml` and `crates/geom-brep/src/lib.rs` conflict. A shallow clone reports about 42 false conflicts: use `git merge-tree --merge-base=bf4bee2c0d` or fetch deeper.
  - The orchestrator's read: main's new `geom-brep` exports (`LeverSide`, `SpanGap`, `Spread`, `settle_at_bounds`, `settle_at_sides`, `span_gap_from_below`) are all kept beside the unit's `NearRun`, `RunFrom`, `RunPart`. The slow-set lines name the unit's renamed rows (the carvetail fold row, item 6; the narrow-faces row), as approved at `9e7425bc19`.

`4321b9f37a` is on `embed/near-run-pins`. The author is running the gates on it and will push it to `embed/near-run`, with a fix commit on top if a gate needs one; you will be told if one lands.

## Read
- Each merge's resolution against both parents. They must change nothing the unit decided, and drop nothing of main's.
- Whether main's commits since each base change anything the unit's reads rely on: the asks' sites in `clearance.rs` and `clearance/part_distance.rs`, `injective.rs`'s near-run module, `geom-brep`'s extent reads, and `FaceSense` at the asks' doors.
- **Run** the near-run rows at 1e-9 on `4321b9f37a`: `near_run_bodies`, `part_distance::rows`, `near_run::rows`, both hold rows, `share_nothing_rows`, `narrow_faces_rows`, and geom-brep's near-run rows. Main has one known red of its own, `geom-core` `enclosure_mints::every_variant_of_held_is_a_named_mint` (`Held::Located`, filed on SPLICE's slate); it is not the unit's.

## Report
At most 40 lines by `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`, then end your turn. Carry:
- a verdict;
- one line per merge read;
- the rows run and their results;
- anything changed under the unit's reads.

Never name your model.
