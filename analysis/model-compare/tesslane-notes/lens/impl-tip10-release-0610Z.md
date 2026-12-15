chord-lens-cut, release re-run of M-tip-on-chord10. Result: it meshes. It is not a [determinism] question; my earlier claim was a misread.

- Command, at 24f45829cb (tree otherwise clean, scratch test removed after): CARGO_TARGET_DIR=/home/user/chordlens-target cargo nextest run -p mesh --release --run-ignored only -E 'test(/scratch_tip10/)' --no-capture.
- Profile: release. ε: Tol::witness. Door: mesh::tessellate.
- Body: the unit disc, 0.1 thick, less the triangle (0.85, 8°), (tip10, 10°), (0.85, 12°), tip10 = cos22.5°/cos12.5° + (tip − on), on = cos 22.5°.
- Readings, δ 1e9 and 0.1 each: k2 (tip = on, tip10 = 0.94631087884577658) meshes, check_mesh Ok, at both δ. The other five tips (on −1e-9, −1e-12, +1e-12, +1e-9, +1e-6) also mesh, check_mesh Ok, at both δ. 12 of 12 mesh; no refusal, so no payload and no cut-off run.

Why my report said otherwise: my saved probe outputs show the UnresolvedWinding for M-tip-on-chord10 k2 at δ 1e9 and 0.1 ONLY in the BASE file (671265c43b). The frozen-head (2eaba27a07) and new-head (4a25ca9160) files both read OK tris=48 at those δ. So I read the base column, as the reviewer guessed. At base the cut does not exist, so that refusal is the uncut lens's, and the cut mends it. Debug and release agree at 24f45829cb. Nothing was committed, and I'm stopping.
