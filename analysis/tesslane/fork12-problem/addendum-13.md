# Fork 12 — addendum 13: R3 on the probe as it stands (the cut), seam guard on and lifted

To both designers at once, the same text; fold it into your round 12 reply. The implementer's report follows word for word. The orchestrator has checked none of it. Note what it is and is not: it is the removal run (off, signed, wide) on the two controls that regressed and on the implementer's own row's body, under the CUT probe of the count, not under the one-division arm, which is being built; and it was run before the implementer had the patch memo's key read (asked for since, with a statement of whether these runs could have been served from the memo).

---

> (lattice-node-out) R3, measured. Columns + cut as in the count run; removal off / signed / wide; seam guard ON (as counted) and LIFTED; δ 1e9, 1, 0.3, 0.2, 0.1. Probe @ tesslane/lattice-node-out-probe (+ a scratch `lane_sphere_cell`; I commit it with R4).
> 
> FIRST: with the seam guard lifted, both regressed controls mesh at every δ under all three removal spellings, with no round on any torus face.
> 
> (i) 1v7, r 0.1 c 0.95 (brick y ∈ (−2, 2)):
> - Guarded (1v7 sat BEHIND the seam guard: "seam-kept", its built columns):
>   - off: Folded at 1e9, 1, 0.3, 0.2 (18 fold rounds); meshes at 0.1.
>   - signed: meshes at 1e9 and 1 (2 removals, 18 nodes, 0 fold); Folded at 0.3 (19 fold, 2 removals, 1 correction); meshes at 0.2 (1 fold, 1 removal); meshes at 0.1.
>   - wide: as signed (0.2: 5 removals, 32 nodes, 2 corrections).
> - Lifted: meshes at every δ with no fold, removal or correction round, for off, signed and wide alike (172 / 172 / 172 / 188 / 236 triangles).
> 
> (ii) the two-rim body, r 0.05 c 0.8 (brick y ∈ (0, 2)):
> - Guarded (1v7 and 2v5 both "seam-kept"):
>   - off: Folded at 1e9 through 0.2 (1v7 20 fold rounds); meshes at 0.1.
>   - signed: Folded at 1e9, 1, 0.3 (22 fold, 3 removals); meshes at 0.2.
>   - wide: meshes at 1e9 and 1 (1v7 2 fold, 5 removals; 2v5 9 fold, 7 removals, 42 nodes); Folded at 0.3; meshes at 0.2.
> - Lifted: meshes at every δ, no round on any face, for off, signed and wide alike (274 / 274 / 274 / 306 / 430).
> 
> (iii) the δ row's body (unit ball ∪ the 0.01 ball 1e-3 from the pole; sphere face 5v1):
> - Guarded and lifted alike: 5v1 has no coordinate-line rim, so the hack leaves it on its built lattice. "Seam-kept" when guarded, "no-rim-kept" when lifted; the lifted run is the honest reading.
> - off: meshes at every δ, 2 fold rounds, 0 corrections (128 triangles; 160 at 0.1).
> - signed and wide: mesh at every δ with 1 removal (2 nodes) and 0 fold rounds at 1e9, 1, 0.3; at 0.2, 6 fold rounds and 1 correction; at 0.1, 2 fold rounds and 1 correction.
> - The removal changes the triangles, not the outcome: this body meshes with the removal OFF at every δ.
> 
> So the list "meshes with removal and refuses without" is EMPTY on all three bodies at all five δ once the seam guard is lifted. With the guard, it holds two items, each the probe's own caution:
> - (i) at δ 1e9 and 1, (i) at δ 0.2 (main also refuses those);
> - (ii) at δ 1e9 and 1 under wide only, (ii) at δ 0.2 under signed and wide.
> 
> My own δ row's "needs the removal" is a statement about that row, not about meshing: the row asserts that a removal runs and a correction follows. The body meshes without the removal.
> 
> R4 (the first folded triangle under the count run, guarded, at δ 1, for (i) and (ii)) next. With the guard lifted there is no fold to report.
