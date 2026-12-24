# ORIGIN leaves the tracker — 2026-12-23

ORIGIN (the D5/N6 identity channel: what a description's source says, and
what the `Live` guard proves) opened 2026-09-20 in TOPO's priority-seam
cut. The channel it was opened for has since left the tree, its P0 rows
are closed, and what was left is P2 or lower. Its plan set no exit
criteria, so it closes without a walk.

## Where the open rows went

| row | where |
|---|---|
| `material-read-back-walks-hops-into-tool-keys` | done in the closing PR |
| `readback-no-canonical-frame-names-the-kind-as-a-free-string` | done in the closing PR (`topo::CarrierKind`) |
| `the-edge-curve-view-gate-cannot-see-a-whole-arena-read-of-the-curves` | done in the closing PR: the gate reads every use of the field |
| `a-source-expr-nests-one-level-per-placement-and-every-copy-clones-the-chain` | closed: its subject is gone, with `topo/src/source.rs`, `GeomSource`, `SourceExpr` and the axis tokens |
| `axis-channel-serves-only-the-line-reading` | closed: its subject is gone, with `topo/src/source.rs`, `GeomSource`, `SourceExpr` and the axis tokens |
| `set-surface-source-stamps-a-recipe-without-checking-the-descriptions-agree` | closed: its subject is gone, with `topo/src/source.rs`, `GeomSource`, `SourceExpr` and the axis tokens |
| `window-site-scan-reads-items-by-line` | closed: the scan and its file (`boolean/wall_section_rows.rs`) are gone |
| `live-tuple-constructor-point-free-is-unseen` | dropped: `Live`'s field is private to `live.rs`, so the constructor is out of reach of every other file, and that module's docs state the blind spot |
| `a-live-spliced-into-another-body-is-caught-by-nothing` | `work/topo/` |
| `body-split-root-stops-at-a-parent-an-output-stage-killed` | `work/topo/` |
| `split-root-refuses-typed-a-cycle-the-taxonomy-says-panics` | `work/topo/` |

The moved rows went by `git mv`, ids and bodies unchanged, and TOPO takes
back the four paths it ceded: `provenance.rs`, `source_walk.rs`,
`readback.rs` and `live.rs`. Its band closes with it.

Recover the program, plan and log files and the closed rows at
`53c87b10a1ec54df7fbb2284fada1b171b287c57`:

    git show 53c87b10a1ec54df7fbb2284fada1b171b287c57:work/origin/<FILE>
