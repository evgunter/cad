# KINDSTRUCTS — the plan

## The slate, in dependency order

1. **`analytic-surfaces-spell-their-frame-field-by-field`** (P1, H).
   Re-scope it against main before anything is built: each `Surface`
   variant already holds a `geom::Frame`, and the frame is held as a
   `RigidMotion`, which the row's "Decided" section had rejected. What is
   left is the named struct per kind, the spiric, the gate against
   struct-like variants, and the remaining holders.
2. On 1, beside each other:
   - **`circle-frame-structs-re-spell-geom-circle`** (P1, M): check which
     of its four structs still stand.
   - **`face-geo-restates-carrier-desc-curved-arms`** (P1, H, design):
     whether `CarrierDesc`'s kinds hold `geom`'s structs or mirror them is
     decided with 1.
   - `placement-holders-the-frame-sweep-found` and
     `plane-and-line-tuples-restate-the-placement` (P2): the second asks
     whether a plane with no seam needs a type of its own.
3. `frame-azimuth-waits-on-the-frame-module` (P3): its trigger, PR 6463,
   has merged, so it can go at any time.

## Posture

- The sweep of 1 is one PR over some thousands of destructures, so it
  collides with every lane that adds a match on `Surface`. Land it in a
  quiet window, and merge main and compile just before the merge.
- OVOID mints a new surface kind. Whichever lands second takes the
  other's shape, so agree the order on both logs.

## Exit criteria

None set: the program closes when its slate is empty.
