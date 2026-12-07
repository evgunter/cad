# MEASUREMENT ONLY: the census door and the mutants for PR 8644

**Census door.** EMBED's `TMP_GATE`, ported as on
`embedcorner/brick-steep-end-measure`. `validate.patch` is that branch's
`validate.rs` hunk; `clearance-append.rs` is its `tmp_gate` fn, appended to
`crates/topo/src/clearance.rs` (the patch's `clearance` hunk no longer
applies by line). It ran the 90 tests in `census-tests.txt` from
`sweep::all`, on the dev profile at opt-level 1, with `TMP_GATE=1` and a
private target directory (`census.sh`).

| file | tree |
|---|---|
| `census-base.txt` | main `2970819785` (the PR's merge base) + the door |
| `census-arm.txt` | `0d12953769` (the PR's last `src` change; later commits change rows, docs and `work/` only) + the door |

`python3 arms-diff.py census-base.txt census-arm.txt`:
- Both sides: 3171 asks, 2923 Embedded, 97 Crosses, 84 refused at an
  edge, 43 at a vertex, 24 Budget.
- Crosses byte-identical. No verdict moves.
- 8 receipt lines differ, all Embedded with fewer splits
  (`blend_recourse_followability`).

**Mutants.** `python3 mutants.py <name> [file]` applies one to
`injective.rs`. `mutants-table.txt` is the fix pass's run at head
`e05d34741a`, at the default ε, over the PR's rows
(`acute|quadrant_holds|the_two_pieces_hold`).
