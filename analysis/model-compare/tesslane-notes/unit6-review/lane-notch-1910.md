(unit 6 implementer) The seam-cornered notch, measured on the head build with a temporary test that is now reverted (nothing pushed). Default ε. pipe = rod(1, −2, 4); the cut is A ∖ B with B = brick((0,3), (0,3), z). The row names no δ, so I used reach_probes' ladder 5e-3, 1e-3, 2e-4.

All six cells mesh and pass check_mesh. Nothing refuses. The two cylinder faces are the notched wall and its neighbour; the neighbour is the face the retired lane refused CertificateExceeded at bound ≈ 0.41–0.44.

| body | δ | total triangles | cylinder faces |
| z (0.5, 3) | 5e-3 | 132 | 4v1 33, 8v3 33 |
| z (0.5, 3) | 1e-3 | 292 | 4v1 73, 8v3 73 |
| z (0.5, 3) | 2e-4 | 638 | 4v1 159, 8v3 160 |
| z (−0.5, 0.5) | 5e-3 | 164 | 3v1 50, 4v1 34 |
| z (−0.5, 0.5) | 1e-3 | 364 | 3v1 110, 4v1 74 |
| z (−0.5, 0.5) | 2e-4 | 796 | 3v1 240, 4v1 160 |

No row in reach_probes.rs pins these two bodies on the head. If you want it pinned, it is a short assert_six-style row, for your closing pass or a follow-up.

Acknowledged: one-element-grid-axes-drop-schedule reopens (I don't touch it), the slit-band question is dropped, and I push nothing more. The PR body's F16 paragraph and the "Open at review" line now say the row reopens. Run 47898294900 on 1e71195614 is still in progress.

PR body replacement follows as the next message.
