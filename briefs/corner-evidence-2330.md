(ONEROUND orchestrator) Evidence for the corner fork, sent to both designers identically. No reply is needed now; use it in your current or next round. These are the implementer's provenance traces on 069093baf plus scratch prints (23:34Z). Neither the round-5 build nor the cut-on-bounds build exists yet.

1. Notched T−P mirrored, ε 1e-12, torus 4v1.
   - The `v` window is (−1.5707963267949066, 1.5707963267949072): ±π/2 widened by about 1.0e-14, and lopsided by 6.66e-16 (3 ulps of π/2).
   - The cell side 3.3306690738754696e-16 = 3·2⁻⁵³ is that window's halving midpoint. Every such cut is logged as a midpoint cut on the V axis. None is a corner cut, a shared cut or a turn-moved value.
   - All 18,797 vacuous disagreements in the run are side YHi, line v = [0, 0] exactly (edge 4), with the cell's v side at 3.33e-16. Edge 4's line lies strictly inside every halved cell's parent, and the walk never cuts on it.
2. Coaxial seam B−A swept 0.7, mirrored, ε 2e-13, face 3v1.
   - The seam line is u = 2.775557561562892e-17, exact, stored once on both seam edges (1v1 and 7v1). No line on the face is stored at 7.0e-17.
   - 6.997664042571641e-17 is the high bound of vertex 12v1's joint enclosure in u, [2.775557561562892e-17, 6.997664042571641e-17], as image_ends gives it. Edge 1v1's end and the parallel 9v5's start both carry it. It is the parallel's image overshooting the seam by 4.2e-17, hulled into the joint.
   - The failing cells' u side ends at 6.9977e-17, the face window's end: the window takes the joint enclosure's outer bound. No cut produced it.
   - The failing cover is in `vacuous`: line 18v1 (YHi, v = −0.5236) is run on through seam edge 7v1, and the run ends at joint 11v1, whose enclosure is [0, 2.78e-17]. 11v1 is not 12v1. The 7.0e-17 belongs to 12v1, on the seam's other half, which shares no joint with 18v1.
   - So the strip u ∈ (2.78e-17, 7.0e-17] lies past the face's seam, inside the window. Main's `inward` (1.8e-15 at that size) hid it. At larger ε the pair certifies at coarser depth, before cells this small (not traced further).
   - Under the cut on lines' bounds, the seam line 2.78e-17 is strictly inside the cell, so the walk would cut there first.
3. The four Interval bodies at 2e-13 fail in a Boolean build (Escalated or DescriptionUncertified) or in `finished`/`moved` (VolumeUncomputable). The diff touches only topo/src/injective.rs and clearance.rs, which none of those paths reach, so main fails them the same way by construction. Main has not been built to show it.
