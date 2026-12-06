## For Ev

**Final state, stated whole. It has not moved in substance; I take one refinement from the run-only report.**
- The rate at the vertex's own parameter is read first, as a sign at a point (the run-only report's trigger, decision 5's method). If it is one sign, the corner is read at first order as today.
- If it contains zero, the certificate reads the next edge's piece at the vertex one order up: the sign of its bend off the shared edge's curve continued, and the dip, at most rate² ÷ (2 × least bend), decided within ε.
- Bends to the face's side: the corner is read from its shared edge, the zero staying on that edge.
- Bends away, or no piece decides the bend: the two edges are read as one run through the vertex, on every chart. The surface-kind table that withholds the run goes.
- Tier 3 keeps nothing new. All three reports agree on that.

**The strongest arguments against it, answered.**
- *"The dip would be a concession about a separator that is no geometry"* (run-only report). The certificate already concedes exactly this at every corner read from its line. `on_vertex`'s own doc says the next edge "may start that far on the read edge's other side, and stand there over a stretch". The dip bounds that same stretch where the rate is not signed. On the witness the continued circle lies in the partner's plane, so the dip is how deep the cylinder face could pass through that plane beside the vertex.
- *"Two readings of one corner would have to be kept in step"* (run-only report). Both exist today and nothing keeps them in step: `present_corner` tries the reading from the shared edge and falls back to the run, and each argues its own region. The run-only state keeps both as well, since a decided convex corner is still read from its edge. The two states differ only in where the switch sits: at the first order's zero, or one order later.
- *"The run moves the zero but not the separator, so the same side is still owed"* (order-up-everywhere report). The tree says otherwise, and it cuts both ways. In `sign_on`, a zero that runs on along the next edge is read only under a graph separator built along that same edge. Under a plane, and under a face's own carrier, it answers nothing. So the run does change the separator, and the side of the continued circle is not owed under it. The run also gives up the plainest proof of the witness: that the cylinder face lies on one side of the partner's plane. That is why I keep the order-up reading in front of it.

**Point 1, the final state: disagree with both, in part.**
- Against run-only: checked as above, the run can be signed only by a graph separator. Whether one exists for this pair is unmeasured.
- Against order-up with no run: a straight corner that bends away from the face is a valid body. The reading from the shared edge is false there at every order, so only the run can read it.
- I agree with the order-up report on the form of the reading: the rate at the vertex plus the bend over the piece.

**Point 2, the sibling: still no, with one change.**
- Reading the column advance one order up makes that axis a graph whose curve is tangent to its own columns at the vertex. `sign_on` reads the separator's rate along the column, and that rate is zero at such a point. So no cell holding the vertex is signed, and the sibling's four corners stay unread.
- Changed: I accept from the run-only report that the sibling's typing comes from the same point test (a rate whose enclosure at the vertex contains zero fails in every cell that holds it). So the rows share a helper. They do not share an answer.

**Point 3, the text: unchanged, and it follows point 1.**
- If the order-up reading is built, the certificate concedes a depth at a reading of one face alone. You asked "by how much?" of the last such concession, so it should be written down: my two sentences.
- If the final state is run-only, no words are needed and I agree with that report.
- I would not take the other report's clause as drafted. It names the sibling, and it gives a flat joint a recourse ("the joint's bend") when a flat joint is a valid shape with nothing to move.

**Point 4: which measured outcome would change my recommendation.**
- The run presents the corner on the cylinder and the pair certifies, in both fillet orders: I move to the run-only state. The order-up reading would then be a mechanism no body needs. It gets filed, to be built for the first body the run presents and no separator signs.
- The run presents the corner but the pair does not certify, while the second-order numbers do: my state stands.
- The run does not present the corner on a cylinder's chart: my state stands, and the fallback needs more than deleting the table.
- Neither route certifies: the corner is not the whole obstacle, and no final state should be chosen before the next refusal is traced.

## For the orchestrator

**Checked against the tree (read only).**
- `sign_on`, `Zero::Curve` arm: with `c.run` set, the graph arm requires `on.run` to name the same edge; the non-graph arm and the carrier arm (`on` is `None`) both require `run.is_none()`. `past_read` requires `against`, so it never holds in the carrier arm. `curving` also answers nothing for a run.
- `present_corner`: the reading from the line, then `.or_else` the run. The comment on the `Reading::Wall` arm says the run is "sound as a second reading" because it argues its own region.
- `run_from_line` gates on `reads_curve`, and `Reflex::OneRun` is given only on a torus. Both are as the run-only report says.
- `tied` returns false on a sense decided negative and keeps nothing, as the order-up report says.
- `Pcurve::rate_box` (`pcurve_cache/rate.rs`) has eight row kinds. `Fitted` has no rate box at all; `General`, `Spiric`, `FocalSection` and `Projected` each have their own. A rate-of-rate enclosure is immediate for `Harmonic`, `IsoLine` and `IsoArc` only.

**Not checked.**
- Whether `line_onward` and `graph_read` present the run over a cylinder's periodic `u`, and whether `graph_of` builds for `2v1` against `12v1`. That is the measurement.
- The isotone claim (a piece's rate box contains the box at the vertex's point). I did not read `harmonic_rate`. My state uses the point test only to choose a reading, never as a proof step. The sibling's typing would rest on it, so it needs the test the run-only report asks for.
- That a graph tangent to its columns is unsigned in every cell: argued from `sign_on`'s `departs`, not run.
- The face kinds of `12v1` and its neighbours.

**Corrections to my first report.**
- I said the sibling's remedy "sits with the reflex-run work". Its typing can come from the point test; only an actual reading of those corners sits with that work.
- Second-order numbers in `f64` cannot show the dip bound. The measurement lane should log the rate's enclosure at the vertex and the least bend over the piece, so the depth can be read off them.

**If the split stands for Ev.** It is one question: whether a straight corner is read from its shared edge when the bend allows it, or always as one run. The measurement in point 4 answers most of it. I would not send it to Ev before that result is in.
