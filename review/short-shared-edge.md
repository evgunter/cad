# Review A: PR 8126, short-shared-edge (frozen head `a76bfb7b57`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. `far_corner`'s admission held against every cell I built, and against
every mutant I ran. Three MINORs: the unit row is not closed, the `present_walls` residue has no row, and one
row's red-claim does not reproduce.

**What I ran** (dev profile, on `embedcorner/review-short-shared-edge-a`):
- `cargo nextest -p topo --lib injective::`: 363 rows (362 + my probe `presentation_rows::probe_review_short_shared_edge`,
  which prints `PROBE` lines and asserts no certificate), all green.
- 9 mutants, each applied alone, over `injective::` (`review/short-shared-edge-mutants.{py,log}`).
- The two inherited slow rows on main (merge-base `14f4777fc`, before this PR).
- The kernel log of CI run 47191490225 (`gh api`), and the measure branch's walk and census files.

## Claims

**1. The admission is exactly {E, O, O′, V, F, V′, F′}: HOLDS.**
- Each of these reads `Local`: a lone vertex in the cell (plane); a second edge at V′ into the face, across
  the line, or listed before O′ (plane); and on the ruling, a second edge at V′ (either order) and one collinear
  with E. The ruling cases read `Structural`, which is still a refusal. I checked that `Structural` is
  pre-existing: it is the same with `far_corner` switched off (mutant OFF).
- Closed E: `corner_of` returns `None` for any closed wall (`injective.rs:7328`), so M7 cannot be reached.
- O = O′ (a lens): `corner_of` takes the end among `at`. Where V′ is admitted as F, `leaves_line` refuses O,
  because O ends on the line.
- F′ = V reads `Local`: `leaves_line` needs a strictly rising height, and O′ comes back to the line. F′ = F
  (a triangle) reads `Of`, which is correct. The re-asserted sphere-triangle row is this case, with F = F′ = T.
- M6's defence is true. Under M6, every one of my second-edge-at-V′ cells still refuses: the other edge touches
  the line at V′, and `wall_past` refuses it.

**2. `leaves_line` from both ends: HOLDS.**
- On the ruling, `Local`: O′ leaving V′ tangent (`u = 0.9 + 0.1 cos t`), dipping back across in R
  (`u = 1 − 0.01 sin t`), or leaving across.
- The walk is the shared `walk_from_vertex`, including its copy scan. The far end reads it with
  `copies_read: false` and with `Map::Chart` or the plane's frame.
- The far vertex is lifted by V's `k`. Production images are the pcurve's two ends on one lift
  (`clearance.rs:4357-4369`), which is the premise `forward` already rests on.

**3. Strict wall test past the near bound, over hull(R, cell): HOLDS.**
- WU (`wall_past` one ulp toward the line, both sides) reds both new rows and 6 others; WS (one ulp stricter)
  reds only the two existing one-ulp-clear rows, as expected.
- MR (R not widened to V′ on the line corner) reds the ruling row.
- Probe (plane): a cell stopping short of V′, so that R reaches V′ past the cell, reads `Of`. Adding a wall
  below the line in that strip makes it `Local`.
- The PR's own bracketed and short-cell cases cover the Interval line and MB.

**4. Connectivity from both ends: HOLDS** (by inspection, and by the probes in 2).
- `leaves_line` checks O and O′ on the same `sigma`, so neither leaves on E's other side, and an O′ turning
  back across the line in R fails the rise test. O and O′ leaning together leaves D empty of boundary.

**5. Mutants: HOLDS.** OFF reds the two new rows and the sphere-triangle row; M6, M7 red nothing, as declared.
- MV2, the two-ended reading forced for every corner: 25 rows red. I read every failure message. Each is a
  certificate lost (`Of`/`Structural` → `Local`, or a wider R). **None turns a pinned refusal into a read.**
- MV1, V′ admitted in the one-ended reach with O′ not read: see MINOR-3.

**6. Nothing certifies that should not: HOLDS** (method checked, not re-run).
- Census files: `Crosses` 0 before and after; torus 4v1 × cylinder across 7v1 is 1 ask before, 16 after (the
  PR's 15 moved; the row's "16" is the total).
- The walk files differ only in split counts. All three `bench` rows are `Crosses` in both.
- The oblique cut's 14 → 10 is a count of certificates that read a corner. A drop is what larger certified
  cells give. I did not re-run it with `far_corner` off.

**7. Rows carry the residue: PARTLY.** The new P0's evidence reproduces from the census file. The
`present_walls` residue is filed nowhere (MINOR-2).

**8. CI on the frozen head: HOLDS.**
- Kernel is red on exactly three rows: the cone-legs row (×3 eps), `a_cone_cut_out_through_its_base_…` and
  `a_nodes_corners_hold_…`.
- On main (`14f4777fc`) both slow rows are red with the same messages: "AsBuilt: refuses uncertified: Embedded"
  and "∪, mirrored across a generic plane at Interval: refuses off the nodes: Holds".

## Findings

- **MINOR-1: the unit row is not closed on the branch.** Its frontmatter is still `status: dispatched`, with no
  `closed:` date; only `## Resolution` was added. Sibling lanes close on the branch (`d3e983c4f`, wall-strict).
- **MINOR-2: the `present_walls` residue is unscheduled.**
  - The §5 sweep names `present_walls` (`only(.., &[c.vertex])`) as the same shape, out of scope.
  - `git grep` of `work/` finds no row for it. "No witness reaches it" is a reason for its priority, not for
    having no row.
  - The closed row's title ("every corner reading admits the read edge's own far end nowhere in reach") is still
    true of that one reading.
- **MINOR-3: one row's red-claim does not reproduce.** The doc of
  `a_line_corner_refuses_its_lines_own_far_end_in_reach` (`:23448`) says "Each red if the line corner admits `Q`
  without reading the edge leaving it from `Q`".
  - Under MV1 (Q admitted in the one-ended reach, O′ unread) the row stays green.
  - The reason: O′ then becomes a wall beside that touches the line at Q, and `wall_past` refuses it.
  - It reds only under MV3, where O′ is admitted as an edge and not read. The sentence should say that.
- **NOTE: the vertex refusal V′ is subsumed by the wall test, like M6.** This is the same "guard no row can red"
  class that the three PR 8062 reviews found, and here it is undisclosed.
  - Wherever O′ is in reach with a wall path, it touches the line at V′, and the strict wall test refuses it.
  - So "otherwise, in `R`, the face could come round it" (`:8547-8549`, `:7401`) is a premise held twice.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7; Q5 light. **Q8 not done:** I read `injective.rs:7300-9700` only, of 37k lines.

- **Q1, sure.** `injective.rs:8555-8571` and `:8696-8711` are the same fallback, spelled twice:
  `corner_beside` → `far_corner` → `rect` → `corner_beside` with the four vertices. The prose above each is also
  duplicated. A third line corner would copy it again. Look next at `present_quadrant` and `present_wall`'s
  admissions.
- **Q1, likely.** The line corner's `lift` (`:8494-8500`) re-spells `wrap`'s body (`:1331-1335`,
  `if k == 0.0 {..} else {.. + turns(k)}`). It does so to share V's `k` with V′. Nothing at either site discloses
  the copy.
- **Q7, likely.** The plane corner rebuilds `FarCorner { path: f.path.in_frame(..), ..f }` (`:8727-8732`) only
  to call `leaves`. The frame belongs as a `leaves` argument. As written, `FarCorner` carries a path whose frame
  depends on the caller.
- **Q6, sure.** The reason M6 and M7 are kept "as defence" lives only in the PR body. `far_corner`'s doc
  (`:9405-9416`) says "`None` where … none is chosen" without saying that neither `None` is load-bearing, or
  that each is subsumed (`corner_of`, the strict wall test).
- **Q6, likely.** `far: far_end(rim, vertex)?` and `End::of(rim, vertex)?` (`:9433-9435`) are unreachable
  `None`s: `rim.ends` contains `vertex` by the filter. The PR body says so, but the code does not.
- **Q4, likely.** `corner_of`'s doc (`:7310-7313`) says a lens's "other end lies outside `R`". Since
  `far_corner`, R can be widened to hold V′. The lens is still refused (by `leaves_line`), so the sentence rotted
  and the code is right.
- **Q3, sure.** See MINOR-3: a row whose stated mutant does not red it.
- **Q2, unsure.** `FarCorner::leaves` maps every error, `Structural` included, to `Local` (`:9389-9400`). That
  is sound, because it is weaker. But a reflex corner at V′ that only the two-ended reading meets now reads
  `Local`, where V′'s own cell would read `Structural`. Whether escalation then wastes depth there is not
  measured.
- **Q7, unsure.** `far_corner` counts every boundary edge at V′, a seam included (`:9420-9424`). A cylinder
  parallel ending on its seam therefore always refuses, though the seam is no boundary to `walls_beside`. This
  is a lost certificate, not a hole. No witness is shown.
