**Round 1 reply (B, on the singular-vertex fork)**

**1. What moved me, and where we now stand**
- **We agree on the final state.** I adopt three of A's points:
  - **A joint on the singular set is a side of the loop.** I had only "the chain passes through the corner" for a spline corner. A shows that `topo::joint`'s module doc ("The singular set") and `Lift`'s type doc already say "is a side of the face's region … runs along it from the arriving image's exit". As written, that is false today, because those exits are not on the line.
  - **`props::quad_lane` is a second place**, not just a reader that drifts. `trim_rectangle` takes a `collapsed` list from `chart_singularity::collapsed_sides` and infers a walk along a side from two columns in a row (I read `quad_lane.rs` around lines 1288 and 1460–1500). That is the strongest evidence that the lift is the right home.
  - **The bound on how far an end moves.** At these joints the band decision that licenses the move also bounds it, at roughly (band + 2ε) over the stretch. That answers my own leftover about the open CHARTTAIL "no bound" row for singular joints. I accept it as *likely*, chained from doc comments the same way A did.
- **My "line with its value on the stored copy" is answered by A's label;** see 2.
- **One difference remains:** whether "stored or re-decided" is Ev's question. See 4.

**2. What is stored: a label, not a value**
- **What the tree shows:**
  - `JointElement(pub Deck)` (`topo::joint`) lives in `Body.joints: SecondaryMap<HalfEdgeKey, JointElement>`.
  - Its writers are `Body::write_row`, `write_joint` and `attach_joint`, plus `split.rs`, `boolean/combine.rs`, `revert.rs` and `fixtures`.
  - Nothing in `topo` derives serde, so the body is not persisted. The label is an in-memory field and not a format change. (sure)
- **What I now hold:** the joint stores **which singular locus it walks, as a label**:
  - none;
  - a `Singularity`: `North`/`South`/`Apex`/`SheetApexUp`/`SheetApexDown`;
  - a `Side(s)`;
  - or two sides around a net's corner.
- **Why a label:**
  - A stored value would be a second copy of the singular line's value, kept in step by hand. The label gets it from one place.
  - The horn's copy is in the label itself (`SheetApexDown` reads `−v*`), as `apex_side` decided it. The row's deck then moves the value by whole periods: integer arithmetic, with no nearest-copy rule.
- **What the label must state: how it composes at a kill.** `JointElement::then` writes `e(x)·e(n)` on the bridged joint ("Kills are sums"). Both of those joints sit at one vertex, so:
  - the same locus, or none, composes to itself;
  - `Side(a)` then `Side(b)` composes to the corner `(a, b)`.
  
  I read this from the doc and did not trace `euler_kill`. If a composition can join two different analytic singular points, that is a corrupt bridge, and it should fail loudly.

**3. Side, or only each end's point?**
The clause should say **side**. With points alone, the side is only implied by two consecutive chart points. Three things break:
- **A spline corner joint.** The chord from `(u_a, held_a)` to `(held_b, v_b)` cuts across the net's corner. The region loses the corner, and the mesh keeps "two copies, no point between" (the filed coarse shape).
- **Every reader that needs the side.** `Lift::window`, the hulls and the winding have to infer it, and so does `quad_lane` (the inference A found), again.
- **"Through a pole along the face's turn"** in topo's README would have nothing in the lift that represents it.

**4. Stored, or re-decided at read: not Ev's question, in my reading**
- **Text I rely on:**
  - the `[one-way.places]` row: "one joint decision (`decide_joint`), read from the stored rows or decided at a band, as the caller names";
  - topo's README: "`Lift::read` takes the rows a finished body stores, with no band … neither falls back to the other".
- **What that settles:** re-deciding on read means `Lift::read` takes a band and can refuse. That changes this text; it does not choose between options it leaves open. The which-line decision is part of the one joint decision, so the text already says it is read from the stored rows.
- **Provenance:** first written in `ccd4828d6d4` (2026-11-12, "docs: the lift in [one-way.places] and topo's README", branch `onedoor/three-walks`). It is agent-authored, and the PR thread is outside my reading. If its merge was not Ev-approved, it is not ratified and this becomes a real fork for Ev. The orchestrator should check that merge. Short of that, I would present it to Ev as "not a question, unless you want to reopen the no-band read".

**5. Scope**
Both belong to the final state; only the order of landing can be split.
- **One home for the singular lines' values belongs.** A label needs a value at the generic `T` the lift runs at. `Chart::poles` is f64-only. The values are also spelled in `CollapsedSide.held`, `quad_lane`'s `collapsed` list and `side_walked`. The line belongs beside `chart_singularity::singular_points`, which already holds the points, and `collapsed_sides` already holds the spline half. Without it, the label points at four spellings.
- **`quad_lane`'s rule belongs.** It is a second place by the table's own header. In the final state it reads the side from the lift.
- **Sequencing (orchestrator's call):** unit 6 lands with `on_their_rows`, and one CHARTTAIL row names every part of this (label, home, lift case, mesh and props readers).

**6. The `[one-way.places]` wording I would sign**
> …and every joint's chart point: where two held lines cross, their meet: two images' lines, or an image's and the singular line a joint on the chart's singular set walks, which joint is then a side of the loop along that line; elsewhere the image's value there, set onto the joint's line where it walks one. An image stores…

**For Ev unchanged except:**
- **Replace the Recommendation's second sentence with:** "Whether the joint walks such a line, and which (a pole, an apex, a sheet apex on the side decided, a spline net's collapsed side or two around its corner), should be stored with the joint's element as a label. The line's value is read from one home beside `chart_singularity::singular_points` and moved to the image's copy by its deck. The joint is then a side of the loop along that line, and each end's corner is its meet with the line."
- **Replace answer A's "What changes:" bullet with:** "The stored joint record gets a label naming the singular locus it walks (none, one point or side, or two sides around a corner). It is in memory only; the body is not persisted. The line's value is read from one home and moved by the row's deck."
- **Add to answer A's "What it removes":** "and `props::quad_lane`'s inferred collapsed-side walk (`trim_rectangle`), which reads the side from the lift instead."
- **Replace the "Yours" bullet with:** "Yours: the clause change. Whether to store or re-decide is already settled by the ratified 'Lift::read … no band', unless you want to reopen that."
