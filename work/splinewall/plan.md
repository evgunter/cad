# SPLINEWALL — the spline leg and the exact NURBS wall (plan)

The build spec is each unit's own body; the ruling is OVOID's parent
row (`work/ovoid/an-ovoid-cannot-be-authored.md`, "Weighed" and "Cut")
and `docs/DESIGN.md` `[surfaces]`.

## The slate, in dependency order

1. **What a closed wall lacks**, each clear of the others:
   - `a-spline-walls-collapsed-side-is-not-read-at-a-dual` (E): an egg at a dual;
   - `a-closed-collapsed-side-has-no-turn-or-side-reading` (H): an egg at rest;
   - `a-section-ring-that-crosses-a-closed-walls-seam-is-read-as-open` (M): a
     level cut.
2. **`the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits`** (H, on OVOID's pair
   rows): one wall for each run, in the quartic of four spans.
3. **`a-profile-segment-is-a-rational-spline-and-the-nurbs-legs-lower-to-it`**
   (H, on NEWVERBS's spline segment).
4. **`extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment`**
   (H, on NEWVERBS's extruded spline): the loft's walls and the sweep's.
5. **`the-egg-and-the-elliptic-prism-meet-the-bar`** (M, on 1 to 3, LATHE's
   elliptic cylinder, SPLICE's and RESTFRONT's rows on a pole, and TESSLANE's
   on a partial egg's mesh).

## Exit shape

Every unit merged and the parent row closed: an egg and an elliptic
prism meet the bar parts 1 and 2 meet. No exit criteria are set, so no
walk is owed.
