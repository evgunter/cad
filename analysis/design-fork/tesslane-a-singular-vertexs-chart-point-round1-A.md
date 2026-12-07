Round 1 reply (designer A), on report-B.

**1. What moved me, and where we differ.**
- Moved: B's trace of the base is better than mine. `walk.rs` set a pole entry to `vp` exactly and picked a horn's copy with `vp.copysign(v of the leaving meridian)`. That is `apex_side`'s rule spelled earlier in the mesh, which strengthens "which copy is the joint's".
- Moved: B's reason for rejecting "make the image end on the line" (it stores an end, which the clause forbids) is better than mine (it cannot be exact in f64). I adopt it.
- Moved: on stored versus re-decided, B is right that I over-promoted it to Ev's fork. See 4.
- New to me from B: `SingularEnds` / `PoleEnd`. A sphere conic's image is already derived with its pole end stated by the producer, so its `u` at the pole is well-conditioned. That supports the rule for an image holding no line: its own coordinate along the line, the line's value across it. I agree with B that folding `singular_ends` into the joint is a follow-on.
- Still differ: what is stored (2), whether the clause states the side (3), scope (5), and one claim. B says the replacement of an image's end at a singular joint has "no stated bound" and joins the open CHARTTAIL row. I hold it is bounded by the decision itself: vertex within the band's zero width of the point, carrier end within ε of the vertex, image within ε of the carrier (likely; chained from `decide_joint`'s doc, not run).
- Neither of us traced whether the mesh's band can differ from the mint's. B assumes it can, I assumed not. The recommendation does not depend on it.

**2. What is stored: a label.** I hold: none / one `Singularity` / two `ChartSide`s for a net's corner. The value is read from the one home and carried by the row's deck.
- Checked: `topo::joint::JointElement(pub Deck)` derives `Clone, Copy, Debug, PartialEq, Eq, Hash` and is not generic over the scalar; its module is titled "the integer half of a pcurve row". It lives in `Body.joints`, read by `Body::joint`.
- Writers: `Body::write_joint` through `link_half_edges`, `attach_pcurve` and the public `Construct::attach_joint` ("stored as given", tier 3 re-decides); by algebra `JointElement::then` (`Body::bridged_joint`) and `inverse` (`revert.rs`); also `split.rs`, `euler_ring.rs`, `finish.rs`, `surface_boundary.rs`.
- Persisted: no. There is no persist crate in this tree and no `Serialize` on the type. That closes the "format change" item in my first report.
- Why a label: a stored value makes the element generic over the scalar and float-valued, so tier 3's "the stored element is the one the decision gives" becomes a float equality. It also copies onto every joint a number DESIGN's extensibility paragraph says the kind fixes "with no tolerance" (a net's by its stored knots). B's "value on the stored copy" carries no more than the label: `SheetApexUp` / `SheetApexDown` is the copy. The lift moves it by the row's deck either way.

**3. The clause says SIDE.** Under "only where each end's chart point is":
- A net's corner (`SideWalk::Corner`) has its two ends on different lines. Two points do not say the chain goes through the chart's corner; a reader joining them cuts it.
- A reader cannot tell a singular joint from an ordinary one by its points. A zero turn (a spur's tip at a pole) has exit and entry bitwise equal. So the mesh keeps `singular_vertices`, the second incidence read, to learn where its doubled vertex, its collapsed-side walk and its dropped triangles go, and props keeps inferring its fourth side from a step.
- "Every window, hull and winding" is a method on the lift; a hull of the chain needs the side.
- It is also what the companion text already says: the topo README row has the lift as "the face's boundary in the chart, through a pole or an apex along the face's turn there", and `topo::joint` calls the joint "a side of the face's region".

**4. Stored or re-decided: not Ev's question, with one caveat.** The text that settles it:
- DESIGN `[one-way.places]`, same row: "one joint decision (`decide_joint`), read from the stored rows or decided at a band, as the caller names".
- topo README, its matching row: "`Lift::read` takes the rows a finished body stores, with no band … The caller names which, and neither falls back to the other."
- A read that re-decides the side at a band is the fallback that sentence excludes.
- Provenance: both written by commit `ccd4828d6d4` (2026-11-12, "docs: the lift in [one-way.places] and topo's README", branch `onedoor/three-walks`), agent-authored. I found the commit, not Ev's sign-off, and may not read the PR thread.
- So I would tell Ev it is settled by that sentence, and give the independent reason in one line: the element and the side are one decision, and storing one while re-deciding the other lets them disagree.

**5. Scope.**
- The one home for the singular lines' values is part of the final state, not a follow-on. With a label stored, the lift must turn it into a line at every scalar, and today the values exist only in `Chart::poles` (`f64` only), the mesh, `quad_lane` and `side_walked`.
- `props::quad_lane`'s rule (`trim_rectangle`'s step inference, `joint_defect`'s `at`) is part of the final state too: the day the clause lands it is a second place under the table's header. It can be sequenced after the lift change, but the filed row must name it, or it stays as the mesh's rule would have.
- Follow-ons: `singular_ends` / `on_a_pole`; the spline lane's own copies at a collapsed side; `spline_known::corners`.

**6. Wording I would sign** (replacing from "and every joint's chart point" to "there"):
> and every joint's chart point: where two held lines cross, their meet, and elsewhere the image's value there. A joint on the chart's singular set holds the singular line it walks there (two, round a net's corner), recorded with its element, and is a side of the loop along it: each image ends on that line, at its own coordinate along it.

**For Ev unchanged except:**
- Under "The final state", second bullet, replace "A label, never a number. It is stored with the element, so …" with: "A label, never a number: the joint's element stays the integer half of the row, and the line's value is read from the one home. It is stored with the element, so `Lift::read` has it with no band, `Lift::decided` has it from the same call, and tier 3 re-decides it with the element. The element is not persisted, so no format changes."
- Replace "Yours to decide" item 1 (the whole "Stored or re-decided" item) with: "Not a question unless you reopen it: the same row already says the joint decision is 'read from the stored rows or decided at a band, as the caller names', and topo's README that `Lift::read` takes no band and 'neither falls back to the other' (both from commit `ccd4828d6d4`, 2026-11-12, agent-written; I could not check your sign-off). Re-deciding the side at read would be that fallback, and it would let the stored element and the re-decided side, one decision, disagree."
- "Yours to decide" is then one item: the clause's wording. Replace the suggested wording under "Ratified text to change" with the sentence in 6.
- In "Premise check" 3, replace "The retired curved lane gave a pole entry 'the chart's pole v' as well." with: "The retired walk (`walk::loop_polygon`) set a pole entry to the chart's pole `v` and chose a horn's copy by the sign of the leaving meridian's `v`, the rule `apex_side` now decides in the lift."
- Add to "The final state", after the first bullet's last sentence: "This home and props' rule are part of the final state, not follow-ons."
