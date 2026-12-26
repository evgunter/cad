# Review of PR 11736, `oneround/held-beside-the-piece`

Frozen head `fcd1d7e3239370c9a778f83bb3de2ab883db8911`, merge base `04945152344b38449e0334aa4bfd1b9abf77f510`. One review, style first.

## VERDICT: NOT-MERGEABLE-AS-IS

The import half is sound, and I would approve it alone, with a corrected sentence (MINOR 1). The split half is what stops the PR. Its stored point depends on the body and on its drawing order, where main's depended on the cutting plane alone. An editor's selection reads that point, and answers differently for it (MAJOR 1, demonstrated). The body's variables now stand in it as well, which is the likely cause of the reds that the implementer's slow run found (MAJOR 2).

## The claims

**1. The import's point: holds, with one wrong sentence.** Probed in `held.rs` by a scratch module, not kept.

- 20,000 drawn planes and lines. Every moved plane point is in the box, is `λ·n` cut to the box, and is kept bit for bit when asked again. Every moved line point is in the box and is likewise kept.
- A plane that touches one corner lands on the corner exactly. One step past the corner, it is left as stated. A line that touches an edge of the box lands on the edge, and one step past it is left.
- A normal with a component of 1e-17, 1e-300 or 5e-324 lands on the foot. A stated 1e300 or `f64::MAX` moves in correctly. An infinity, a NaN or a zero direction is left as stated.
- The rounded point is still in the box: each exact coordinate is in `[-E, E]`, `E` is an `f64`, and rounding to nearest keeps the order.
- "Computed exactly and rounded once" is true of the carrier that the kernel holds, and not of the one that the file states (MINOR 1).

**2. What is measured from the point: holds, by reading.** The point is replaced where the record is read (`Within::surface`, `entities.rs`), before anything is measured on the surface. The import reads no pcurve and no trim parameter off the wire. `u_ref` is untouched, so no azimuth moves. The snaps, the seam generators and the sections all read the surface after it. I found no reader of the old point.

**3. The split's point: does not hold up.** See MAJOR 1 and 2. What I can say of the parts:

- *Reload and replay*: stable. The order is the slot order of the point arena, which is deterministic.
- *A rigid motion*: stable. The split computes in its operand's own frame, and so does the box test.
- *An edit upstream*: not stable. Starting the same square at another corner moves the point 10 m.
- *Names*: by reading, `name_split` takes rows, keys and cells, and reads no surface's stored point. I found no name that changes because the point did. The one change in `emit_topo.rs` is to a test. What changes is what a name *answers* (MAJOR 1).

**4. One rule, one home: no.** The rule has one page and two unlike means. See Style 1 and 2.

**5. The turned row and the comments.** The turned row can fail, and what it says is true. The new split row fails on main's point at the default ε and at 1.37e-12. It does not fail when the box test that it is named for is removed (MINOR 2). One changed comment is not true (Style 5).

## MAJOR

### MAJOR 1. A cut face's answered position now follows the body's drawing order, and a selection changes with it (sure, demonstrated)

`held_beside`, `crates/editor-core/src/verbs/split.rs`.

`readback::face_pose` answers a planar face's stored origin. `entity_point` (`names/interrogate.rs`) hands that to `GeomPred::PlaneDistance`, and `face_frame` hands it to the API's callers. So the stored point of a cut face is an answer that users read. It is not only a rounding matter.

The probe (`probe_split_face_point.rs`, beside this report) cuts a 10 m block, (5..15, 5..15, 0..10), at `x = 10`, and asks where the cut face stands against the block's `y = 5` wall:

| | the cut face's origin | `PlaneDistance` against 0 |
|---|---|---|
| main's point, either drawing | (10, 0, 0) | outside |
| this head, the square drawn from its first corner | (10, 5, 0) | on |
| this head, the same square drawn from its third corner | (10, 15, 0) | inside |

The body and the plane are the same in every row. On main the answer was arbitrary, but it was a function of the plane alone. Now it is a function of which vertex the profile starts at. A `PlaneDistance` selection that a script holds can gain or lose the cut face when someone edits the sketch upstream, without the cut moving at all. The change also reaches every split, and not only the far ones that the unit is for: at everyday sizes the old point was in the box and served.

The PR body does not say that a split's stored point moves for every document. Its three committed digests say so (`the_split_documents_evaluate_to_their_committed_digests`, reported red to me by the coordinator).

The import asks for a new point only where the box does not hold the one it has. The split does not ask whether the box holds the plane's own foot before it leaves it.

### MAJOR 2. The stored point now carries the body's variables, which the plane does not (likely; by reading, with the reds reported to me and not run)

The coordinator asked what the point now depends on that the plane does not. From the code:

- **The coordinates of one vertex**, in `T`. The point is `p + n·(offset − p·n)`. Main's is `n·offset`. Every variable that moves that vertex now stands in the plane's origin. For a body that was itself cut, the vertex may be a crossing, with a quotient in it.
- **Which vertex that is**: the slot order of the body's point arena, so the profile's start, the order of the operations, and slots used again.
- **The session box**, read on that vertex's foot. The read is of a bracket, so the vertex chosen can differ between a run at `f64` and one over a box.

The in-plane part of the vertex cancels in `(q − origin)·n` only in exact arithmetic. Over a box of values a plain enclosure sees `p` several times and widens by its width. A symbolic form does cancel, but it is larger, and every offset from the plane and every section on it is built over it. That fits the reported reds:

- `a_slab_cut_level_and_then_upright_certifies_whole_in_one_leaf` drives a slab whose corners all vary, cut twice, so the second plane's origin is a vertex of the first cut's result.
- `a_part_split_or_rounded_later_keeps_what_its_flag_states` reads a flag off the section. `flag_in_body` reads the face's stored origin to stand the flag on the plane, and the row's own comment says that such forms already outgrow the door's budget.
- `the_split_documents_evaluate_to_their_committed_digests` feeds carriers' bits, which move for every split.
- `moving_a_variable_moves_no_key_outside_its_readers`, 24 minutes for 2: **unsure**. It rebuilds each node whose key moved. A plane read back off a cut face has the offset `origin·n`, whose last bits now follow the body's vertex, so more keys may move below a split. I did not measure whether that is the whole of it.

The PR's "Nothing that main builds is refused in the tests run" does not survive the first of these.

## MINOR

### MINOR 1. "Computed exactly from the stated numbers" is not true of a direction that is not unit (sure, demonstrated on the function)

`held.rs`, module doc, third paragraph; the same claim is in the README's "computed exactly and rounded once" and in the PR body's "off its carrier by at most 1e-13 m or so, however far off the file's point stood". The door is handed `frame.axis()`, which `RigidMotion::from_stated_directions` has normalised at `f64` wherever the file's direction is not unit to its rounding: a ratio triple, or a direction printed to 12 digits. Over 2,000 planes stated 1,000 km off by ratio normals, the held point is up to **7.2e-11 m** off the plane that the file states, and 2.6e-16 m off the one that the kernel holds. That is the size of error (9.7e-11 m) that the item gives as the reason for exact arithmetic. It is no defect at any admitted ε that I know of. The sentences claim more than the code does.

### MINOR 2. The split's box test and its fallback are pinned by nothing (sure, demonstrated)

`held_beside` says that it takes the first vertex *whose foot the box holds*. With the test removed, so that the first vertex always serves, the new row passes at the default ε and at 1.37e-12, and so do 198 editor-core split, naming and selection rows at the default ε. In the row's scene every vertex's foot is in the box. So the clause for which the item says "a vertex's foot can leave the box, so it is asked" cannot turn a test red. The unit test in `split.rs` now hands `plane_of` an empty body, so it reaches the fallback only.

### MINOR 3. The `driver` marker cites a ruling that does not cover the read (likely)

`split.rs`, both markers. The driver amendment (`real.rs`, `bounds_allowlist`, 2026-07-29) is about candidate pruning, box constructors, and the sweep and evaluation seams that feed them. `held_beside` prunes nothing: it selects a point to store. The ledger says that an extension "is not earned by RESEMBLING one already listed". By reading, `held_beside` needs no `Decide` either: `Body::points` and `PoseValue::plane_foot` ask `Real` alone. The tree has a class for this read, `sole-bounds: selection`, and `canonical_axis` (`crates/sweep/src/blend/reach.rs`) uses it to pick a point of an axis. The gate passes, since it checks a class word and no reason.

## NOTE

1. **"The body's first vertex" is the first *point*** (sure). The code walks `Body::points`, the point arena's slots. `Body::vertex_points` is the walk in vertex order, and the split's own classifier uses that one. On a finished body the two hold the same points, not necessarily in one order. The README, the doc comment, the item and the PR body all say vertex.
2. **The two choices of "beside" differ** (sure). The import's far point goes to the point nearest the world's origin, up to 1 km from the piece. The README allows it, since it reads the carrier alone. But "beside the piece" is then true of one of the unit's two doors.
3. **`None` means three things in `line_point` and `plane_point`** (sure): the carrier misses the box, a number is not finite, or the direction is zero. The docs name the first. All three end "as stated", silently. The finished-body gate catches what matters, as far as I read.
4. **`nearest` is not to the nearest `f64` among subnormals** (likely, not run). `Dyadic`'s bounds can stand three steps apart there, by its own test. No coordinate in metres is affected.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The four that matter most are 1, 2, 4 and 5.

1. **(Q1, sure) A second and a third way of choosing the point.** `held.rs` has two unlike algorithms, a run of parameters cut by the box's faces for a line and coordinates sent to the faces in order for a plane. `held_beside` has another for a plane, with another answer, in plain `T` arithmetic. A reader of the README's one rule finds three procedures in two crates, and nothing says why a split's plane does not take the import's rule for a plane: keep the foot where the box holds it, and otherwise move it in.
2. **(Q1, sure) The formulas are written again.** The foot of a point on a plane pose is `p − n·pose_distance(pose, p)`, and `pose_distance` is in `pose.rs`, where `PoseValue::plane_foot` also is. `topo::census::point::plane_foot` is the same foot again. `geom::plane_offset` calls itself "the one spelling of the formula", and exists because the plain dot loses digits when the two points stand far apart. `held_beside` spells the plain dot. This is a class: look for `(p - Point3::origin()).dot(` over `editor-core` and `sweep`.
3. **(Q1, sure) The box test is written twice**, `in_the_box` in `held.rs` and the closure of the same name in `split.rs`, and a third time in the new split row. `SESSION_BOX_EXTENT` has several such readers, in `topo` too. The predicate has no home beside the constant.
4. **(Q2, sure) The doc of `held_beside` argues against the nearest vertex, and not against the plane's own foot.** It gives the reason for *first and not nearest*, which is good. The alternative that a reader of main's code will ask about is the one that was there. The comment does not say what "first" costs, which is that the point follows the drawing order.
5. **(Q4, sure) `tier3_tests.rs`, `far_anchor_past_reach`: "which no construction and no import does" is not true.** The README says that a sketch's plane stays at the origin that its author stated, however far. An import leaves a plane that misses the box as stated. The refusal's being right does not need the claim.
6. **(Q4, sure) `Within::surface`'s doc was not told.** It says that the kernel surface is "its placement built". For a plane and a cylinder the placement's point is now replaced. That line is where a reader learns that the import does not keep the file's point.
7. **(Q5, likely) The name `held`** already means other things here: `topo/src/held.rs`, the `Held<T>` scalar wrapper, `held::Axes` in `geom-core`. `held::on_line` reads as "is it held on a line". The module says well what it does, but its name does not say that it is about where a carrier is anchored.
8. **(Q7, sure) `anchored_by_its_surfaces` is now a wrapper of one call**, with a doc that lists causes. Its name says who states the line, and not that the line is brought into the box. The row for `on_line` stays in `build.rs`, behind the wrapper, while `on_plane`'s rows are in `held.rs`. So the line's fixed cases have a 1e-12 m allowance that the exact code does not need, where the plane's are asked bit for bit.
9. **(Q7, sure) `frame` in two arms, `carrier_frame` in the others**, in one `match` of `entities.rs`. The two arms also repeat `frame.with_origin(held::on_…(frame.origin(), frame.axis()))`.
10. **(Q3, likely) "Bit for bit" in the far-plane row is asked by `==`.** `assert_eq!` over `f64` takes −0 for 0, and the held points there are zeros. The crate has a module about signed zeros, so the distinction is one that it cares about.
11. **(Q8, unsure) The README's paragraph now holds two rules, each with its own *Today's means*, about two crates that `geom-core` does not know.** Each addition is reasonable. The page names an editor's vertex order as part of a kernel rule.
12. **(Q6, sure) If the split half changes, three texts change with it**: the item's Resolution, the README's second *Today's means*, and the PR body. The item is closed in this PR.

## Observed, and wanting no change

The switch of `emit_topo.rs`'s test to `plane_of` removes a second copy of the lowering. `a_held_point_is_off_its_carrier_by_its_own_rounding_alone` checks its own premise (200 of 200 stated outside the box), and measures by exact arithmetic. Turning `a_seamed_cylinder_on_a_far_axis_point_is_a_fixed_point` into one claim at every ε is a better row than the one it replaces.

## What I ran, and what I only read

Ran, in my own worktree and target directory:

- step-import: `held` (its two rows and the line's row in `build.rs`), and my three scratch probes, all green.
- editor-core, one build with a scratch switch for the split's point (this head's, main's, no box test, the second vertex on):
  - my probe, under this head's point, main's, and the second vertex's;
  - the new split row at the default ε, under all four; and at 1.37e-12, under this head's, main's and no box test;
  - 198 split, naming and selection rows with no box test, green;
  - a wider set of 246 under this head's point. 243 passed. The other three are `split_pinch_keeps` rows, which fail in the same way under main's point: they share a recorder and need a process each, and I ran them in one. They are no finding.
- `scripts/work.py lint` and `scripts/gates/bounds-allowlist.sh`, green.

Only read: claim 2; everything on names in claim 3; MAJOR 2's mechanism; the new import integration row and the turned row, neither of which I ran; the `work/green` row. I did not run the four rows that the coordinator named, the slow sets, clippy, or anything at a third ε.
