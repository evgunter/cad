chord-lens-cut, item 1: M-tip-on-chord10 no longer reproduces.
- Measured at 24f45829cb, debug (test profile), Tol::witness, through mesh::tessellate. Scratch test, not committed. It is the reviewer's body exactly: the disc 0.1 thick less the triangle (0.85, 8°), (tip10, 10°), (0.85, 12°), tip10 = cos22.5°/cos12.5° + (tip − cos22.5°), all six tips, at δ 1e9, 0.1, 0.03, 0.01. All 24 mesh, and check_mesh is Ok on each.
- My earlier `ERR UnresolvedWinding` for k2 (δ 1e9 and 0.1) came from the reviewer's probe in RELEASE, at 2eaba27a07 and again at 4a25ca9160. Its line printed the variant name only, so I have no payload.
- I did not re-run release at 24f45829cb: those builds are gone (disk). So the difference is either release against debug or what the merge of main brought, and I cannot say which without a release rebuild (about 10 min; say if you want it).
Both scratch worktrees are removed. No code or tracker changes were made, and the head is still 24f45829cb.
