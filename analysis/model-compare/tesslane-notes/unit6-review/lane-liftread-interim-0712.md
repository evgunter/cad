unit 6, lift-read (interim; side branch only).

STEP 1, measured with prints in loop_polygon, now removed.
Boss sphere 9v5:
- Rim row: line (V, 0.0), stored exactly. joint (−2π, 0) and exit (0, 0) are exact.
- The two meridian images (U 0, U −2π) evaluate their equator ends at v = −2.220446049250313e-16. The window is the hull of those points: −2.2e-16 … π/2.
- CONFIRMED: image end dust, not the lift.
Donut 5v1: same cause.
- Rim row (V, 0.0) is exact. The meridians' ends evaluate at +2.220446049250313e-16, which gives the window's v1.
- 2v3's corners land exactly, which is why it stayed at 34.
Lemon spindle 3v1: the poles lie between two column images.
- No row/column meet there, so joint_point falls back to the image map.
- The two copies of each pole differ by 1 ulp in v (…107 vs …106). Not the cause of the count.
Lemon, is the BASE folded? Base mesh dumped at 5aa54eaf2d and read at its corners against implicit_outward_normal:
- Partial(π+0.5), (2π−0.05) and (π+0.5, bulge 0.002): 2 triangles, every non-axis corner NEGATIVE (−9.6e-3 at |n| 3.9e-2; −1.0e-3; −9.6e-4). The base was wound against its face: FOLDED, so the head's cure is right.
- Partial(π): the lane's two triangles (N, mL, mR) lie in the meridian plane, so their dot is exactly 0 (a fold under today's read). The join's split repaired them post-join (+2e-2). The head's 6 is again the cure.

STEP 2: 9cc85e7b82 on tesslane/rectangle-faces-lift-read.
- loop_polygon takes each traversal's first point from Lift::joint_point(i) and its last from Lift::exit_point(i). The image is evaluated at interior chord parameters only.
- The crease snap still runs on every point, corners included.
- Boss 26 (= base), donut 34/34 (= base) at δ 1 and 2δ; lemon 6 (the cure).
- Mesh suite 565/566 with census: only route_rows' obliquely placed washer bytes moved (count unchanged; window ulps), re-baselined to 0xdde3_8962_79c8_92a2.
- 7 census rows moved vs the frozen head, all in two in-crate forced-guess and pole-fold test bodies (±4–24 tris, collided keys).
Running now: the sweep census, then the tour, then mesh at ε 1e-6 and 1e-12. Full report after.
