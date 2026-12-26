# Unit: a sphere's seam region is counted whatever its edges are

P1, cost M. Row: `work/scalar/a-turned-sphere-face-with-an-edge-that-is-no-circle-is-not-counted.md`
(read it first; it has the body, the numbers and what is no fix).

- Branch: `scalar/a-sphere-region-is-counted-whatever-its-edges-are`, from `1810063dd013a08eb318ded6e890cd1f4dcdc9df`.
- The red row: `f622a1b752` on `scalar/review-a-torus-face-of-arcs-is-counted-by-its-closed-form-a`,
  one test in `crates/sweep/tests/seam_region_cover_census.rs`. Bring it in (no trailer) and see it red first.
- The rule to keep: `crates/geom-brep/README.md`, "A region has to be claimed exactly once", and its
  *Not yet* note, which goes with this PR.

## What is wrong

`read_seam_regions` (`crates/topo/src/props.rs`) reads a sphere's or a spheroid's region through
`geom_brep::props::seam_loops` and drops a refusal with `.ok()`. A region with an edge that is no circle
then has no count, no pole read and no finding.

## What is wanted

1. **The count is read for such a region**, from the reader that measures the faces. PR 11343, now in main,
   settled the same for a torus: `torus_claim` and `torus_region_cover` take a face's area from the closed
   form where it reads the face, and from the quadrature lane for the rest, as an enclosure at every scalar.
   I believe that a sphere's region can go the same way, with the lane's entry of a sphere's face. That is
   a belief about the tree: check it. In particular, check what a lune through both poles gives in the lane, and
   that its area is then of the face under *its bit*, since that is what the count needs.
2. **One rule, and not a third count.** Where the sphere's and the torus's census can share their last step (a sum
   of claims against whole surfaces, over enclosures), let them. The circles' reading stays where it reads:
   it decides exactly over a box, and no body that it reads may cost more than today.
3. **What still cannot be read is reported**, by check 6 and by `seam_refusals` at the measurement, and not dropped.
   **Before you turn a dropped refusal into a finding, count who is refused by it**: sound bodies that main
   builds may not be. If some are, stop there and tell me which, with the reading that fails.
4. **The region's side** (`sphere_region_material_sign`) has the same `loops`, so it too is unread there. Say what a
   single flipped member, and a region with one pole inside, answer today with such an edge; mend it if the same
   reading gives it, else file it.
5. **A spheroid's region**, whose edge is no parallel and no meridian: the same question. Mend or file, with a body.
6. The guard `!region.pinched` drops the count too. Say what a pinched region of two members, both turned, answers. File
   it if it passes.

## Keep out of the way

- PR 11362 (open) changes how check 6 tells the side of a face through both poles
  (`crates/topo/src/spline_trim.rs`). Do not touch that file. A lune that encodes no side is the count's to catch.
- PR 11325 (open) changes `torus_region_cover`'s region rim in `props.rs` and
  `crates/geom-brep/src/props/quad/rotational/torus_cover.rs`. It lands first, very likely. Keep your edits to
  what is shared small, and merge main when it is in.

## Rows and evidence

- The row's ball, turned and as built, with the volume; the same with the rod off to one side, tilted, through
  a pole, and two rods; lunes of unequal width; three lunes; a rod that crosses one boundary only.
- **A generator of sound bodies**: balls cut into lunes and by planes, less rods, boxes and cones at random poses,
  main against your branch: none newly refused, volumes equal, every all-turned one refused. Say the counts.
- At `Interval` and `Sym` over a box: what answers on main answers here.
- Time: the check-6 cost of the new reading on the row's ball, against main.
- Mutants: the area taken bare, one member's claim left out, the refusal dropped again.

Verify as `implementer-common.md` says. Known red on main: the chord-site row at ε 1e-6 (PR 11725), and the rows
that GREEN holds under `work/green/main-red-*`.

Report to the orchestrator's session when the PR is up as a draft and its tests have run, or at once at a stop.
