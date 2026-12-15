# Lane: bridge-touch-end — the bridge union's touch-end point no vertex names

Base: `main`. Branch: `heldrecords/bridge-touch-end`. Row: `work/heldrecords/a-bridge-union-carries-a-touch-line-onto-two-edges-tangent-at-a-point-no-vertex-names.md` (P1). It is on `origin/heldrecords/bridge-touch-end-row` until PR 9371 merges; read it there if it is not on main yet. EMBEDGATE's gate landing waits on this row.

Read also:
- EMBEDGATE's diagnosis: `git show origin/embedgate/edge-curve-ties:work/embedgate/the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid.md`, its sections dated 2026-12-15;
- the tie rule from `[ev]` PR 8574 (`crates/topo/README.md`, the at-rest gate's tie reading: tie points are named only by records or keys);
- the topo README carry paragraph;
- `crates/topo/src/boolean/records.rs` (`landings`);
- the union's build of the pinched face;
- the related row `a-union-bridging-rods-or-a-slab-across-their-touch-line-leaves-the-tangent-line-unrecorded.md`.

**The defect.** In `crates/sweep/tests/face_face_touch.rs`, the bridge union (`:277`, and the cut's tool `bridged_rod(0.0, true, true)`, `:957`) carries the first union's plate/rod face–face record onto `EdgeEdge(31v3, 42v1)`.
- `31v3` is a line, the bridge's bottom `z = 0.6` against the plate `y = 2`. `42v1` is a half circle, r 0.5, the bridge's bottom against the rod wall.
- They touch, tangent, at `(0, 2, 0.6)`, inside both edges. That point is where the touch line ends under the bridge, and no vertex names it.
- The bridge bottom `19v1` is pinched into two lobes there.
- On main the body passes tier 3′. On `embedgate/gate` the at-rest gate refuses `SelfContactUnread { kind: EdgeCurve }`, because it names tie points only by records or keys.

**Task.**
1. Find which door should name that point: the union building the pinched face, the carry landing the record, or both.
   - Does any ratified text already say a face pinched at a point, or a carried record's end, gets a vertex? Check how the vertex case does it (a touch ending at a point on an edge).
   - If ratified text settles it, build it: both edges split at the touch's end, and the record landing as VV/VE the gate reads.
   - If not, stop and report the fork with the options.
2. Sweep for the class: the other doors that can leave a carried contact on two edges meeting at an unnamed interior point (intersect, subtract, the fold). List hits with dispositions and the blind spot.
3. Pins:
   - Both rows on main.
   - A test that, on `embedgate/gate` merged locally into your branch, the two rows pass the gate. Probe only, not committed, if the gate is not on main.
   - Report it in the PR body.
4. Evidence per `briefs/common.md`.

Then the standing rules in `briefs/common.md` (on this branch).
