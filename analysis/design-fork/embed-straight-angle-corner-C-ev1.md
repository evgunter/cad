## For Ev

**Answer.** Yes, it generalizes, and the paragraph you were shown was the wrong thing to write. It described one site in private words (first edge, second edge, bend, dip). It also repeated, one paragraph down, what the sentences you signed today already say. Both follow from one definition. I recommend stating that definition once in `[topology.tiers]` and making the tangent contact and the corner two cases of it. Confidence: high on the principle; medium that the inventory below is complete.

**The principle.**
- A *separator* is the zero set of a function the proof chooses: a face's own surface, a plane, an edge's curve continued past its end.
- Every step of the certificate proves a *side*. A piece of a face or an edge touches a separator only on what is shared, and lies strictly to one side elsewhere.
- Follow the separator's function along the piece, leaving what is shared. The *order of contact* is the order of its first derivative there that is not zero. Crossing is order one. Tangent is order two or more.
- The side is read at the order of contact, by two readings. First, the derivative of that order is one sign over the piece. Second, the lower orders are zero in the model but only within tolerance in the stored body. How far they could carry the piece across is bounded as a distance, within ε.
- An order is not enough where its derivative's enclosure holds zero at the shared point itself. No smaller cell changes that. The next order is read.

It is one principle, with one distinction that explains every asymmetry between the two readings: **whose tangency it is.**
- *The body's*: two cells leave what they share along one tangent ray. Every separator between them is then tangent to one of them, so order two cannot be avoided. Which way they curve apart decides legality, so tier 3 holds it. A failure names the contact.
- *The proof's*: a cell is tangent to a separator the proof chose, and to no other cell. The body is valid either way. Tier 3 holds nothing, the proof may choose another separator, and a failure is "unread".

**Where else** (functions are in the orchestrator's section).
- Same reading, reached by a body or a filed row: (1) a corner at a straight angle read from a line: the witness, refused today; (2) the same corner read from a curve, and a straight edge leaving a curve tangentially: read as one curve on planes and tori today, by nothing on a cylinder, cone or sphere; (3) an edge's end, a tied vertex, the lens node: your ratified reading.
- Same reading, no measured body reaches it: an edge leaving a vertex tangent into another face's corner. A filed row says no one decides it.
- Avoided by choosing another separator, so no order two is needed: a smooth seam between two faces (a plane across the edge crosses both); two collinear lines at a vertex (the corner is cut on its bisector); two edges on one curve (read as one curve, by identity).
- A different question: a chart curve tangent to a chart column at a vertex (filed row). Order two would prove the curve's side of the column. The consumer there needs a graph of bounded slope over that axis, and the slope is unbounded at the tangency at every order. The answer there is another axis. Likewise a chart's pole or apex: a fact of the chart, read by structure.
- Order three or more (a curvature-continuous joint of two distinct curves; a tie the code calls curve-alike): refuses today. No body in the suites reaches it.

**How far.** The definition recurses. The code should read orders one and two, and the text should promise exactly that. Order three needs an enclosure of a third derivative, and no measured body asks for it. (The second derivative's enclosure exists for three curve forms only, on the lane's branch.) A valid body would still refuse at: a contact of order three between distinct cells; a corner bending away on a cylinder, cone or sphere (EMBEDCHART's open row); a fitted curve, which has no derivative enclosure; a stored tangency so loose that the dip exceeds ε; the column tangency above. Confidence that orders one and two are the right promise: medium-high.

**The words.** The sentences you signed stay word for word, and become the first case. Two things are added around them: the definition before, and one clause PR 8533 decided but the text never stated (the dip's formula). The corner paragraph of PR 8624 is replaced by the second case. Proposed text, placed after the list of the two kinds of reading (sign, distance):

> **Side, and the order it is read at.** Each step of that proof shows a *side*. A piece of a face or of an edge touches a *separator* only on what is shared. Elsewhere it lies strictly to one side of it. A separator is the zero set of a function the proof chooses: a face's own surface, a plane, an edge's curve continued past its end.
>
> Follow the separator's function along the piece, leaving what is shared. The *order of contact* is the order of its first derivative there that is not zero. A piece that crosses the separator has order one. A piece tangent to it has order two or more.
>
> The side is read at the order of contact, by two readings over the piece:
> - The derivative of that order is decided one sign, off its enclosure.
> - The lower orders are zero in the model. The stored body holds them only within tolerance. How far they could carry the piece across the separator is bounded as a distance and decided within ε. That crossing the proof concedes.
>
> An order is not enough where its derivative's enclosure holds zero at the shared point itself. No smaller cell changes that, so that point is tested first. The next order is then read. Orders one and two are read. A contact of order three or more refuses.
>
> At order one the conceded distance is the gap at what is shared. At order two the *dip* is added: (the first-order rate at the shared point)² ÷ (2 × the least second-order rate over the piece).
>
> Whose tangency it is decides what a failure means:
> - **The body's.** [the signed sentences, unchanged, from "Where the two leave what they share along one tangent ray" to "the two readings are the only ones"]
> - **The proof's.** A face's corner is read from one of its edges, against that edge's curve continued past the vertex. Two edges meet at a *straight angle* where they leave the vertex along opposite rays. The corner's other edge is then tangent to the continued curve. The body is valid whichever way the other edge bends, so tier 3 keeps no fact. Where it bends to the face's side and its dip is within ε, the corner is read from the one edge. Otherwise the proof chooses another separator: the two edges read as one curve, which asks no angle. Where no separator reads the corner, the question refuses as unread, naming the two faces and what they share.

**What you would be deciding.** (a) The principle is stated once and both readings are its cases. (b) The text promises orders one and two and says order three refuses. (c) The four decisions of PR 8624 stand unchanged inside the second case. If you would rather not touch the passage you signed today, the fallback is the second case alone, with a first sentence pointing up at the tangent contact. I think that leaves your question unanswered in the text.

## For the orchestrator

**Inventory by function** (`/home/user/cad/crates/topo/src/injective.rs` on main; funnel sites in brackets, each prefixed `SELF_INTERSECTION_`).
- `leaves_line`, `leaves_curve`, `leaving`/`leaves_graph` [`CORNER_DEPARTS`]: the other edge's rate off the read edge, walked from the vertex by `walk_from_vertex`. A zero rate at the vertex ends `Walked::Unread`. Same reading at all three.
- `curves_lean`, `corner_lean`, `alone_run`, `reading_in` [`CORNER`]: the sine between the two leaving directions picks the reading. A zero sine falls to the `Reflex` table (`OneRun` on planes and torus, `Unread` on cylinder, cone, sphere). This is where order two is tried first.
- `sign_on`/`departs` [`DEPARTURE`, `DEPARTURE_SIDE`]: the sine at which a face leaves a separator across a shared side. Zero at an end goes to `second_order_edge`/`end_parted`; at a tie to `tied_apart`/`tied_parted`; at a lens node to `lens`/`pencil` [`SECOND_ORDER`, `PENCIL`]. All three are the contact-depth unit's.
- `wedge_advances`, `column_advance`, `line_onward`, `curve_onward`, `graph_slope`/`graph_run` [`COLUMN`, `GRAPH`]: a chart curve's advance along a column axis. `wedge_advances`' own doc says an arc turning in `u` at the vertex "is read by no run over `u`" at any depth. This is the different question above (row `work/embed/a-curve-tangent-to-an-axiss-columns-at-a-vertex-is-graphed-over-it-in-no-cell.md`).
- `monotone` [`MONOTONE`], the cone's nappe [`NAPPE`], `present_plane`'s `ray_inside`, `straight_through`: facts of a chart or of structure, not Taylor readings.
- [`ON_SHARED`], [`CORNER_VERTEX`], [`SPAN`], `Zero::None`, and all three decisions in `clearance.rs`: distances, not first-order signs. A face tangent to a separator away from what is shared is a zero distance between the faces, so it is not a valid body's case.

**The unit.** `embed/corner-order-up` keeps what it is building, with two changes. First, put the order-two reading where `walk_from_vertex`'s three callers share it, so `leaves_curve` and `leaving` get it with `leaves_line`; they have the same hole, though the measured witness needs only the line. Second, give the dip one function and one name shared with `embed/contact-depth`: both compute rate² ÷ (2 × least second-order rate) and both test the shared point first (PR 8533, decision 5). `embed/contact-depth` builds what its row already says; nothing changes there but the shared helper. It is stacked on the no-run part one and the corner lane is on main, so the helper lands with whichever merges second. Neither waits on the other.

**Checked this round, on the tree:** the fourteen `SELF_INTERSECTION_*` sites and their docs; `second_order_edge`, `end_parted`, `curves_off`, `tied_apart`; `wedge_advances`; `curves_lean`; the three decisions in `clearance.rs`; PR 8608's short-sentence form of the passage (open; my text is written against it and reads the same against PR 8533's long form); the row `work/embed/beside-a-tangent-contact-the-certificate-reads-a-sign-and-a-depth.md`; `origin/embed/corner-order-up` at `58f5987795`.
**Not checked:** there is no `part_distance.rs` in the tree. The seam claim rests on `departure`'s documented separator order (a plane through a straight shared edge, a conic's own plane, the shared edge's graph), not on a traced body. I did not read the surroundings of all 35 decision calls in `injective.rs`, which is why completeness is medium. `embed/contact-depth` is not pushed, so I read its row, not its code.
**One note for the text's reviewer:** every site is one-sided (a piece leaves what is shared along a ray), so an odd order's sign proves a side as well as an even one. The definition needs no parity clause.
**Correction to my earlier rounds:** I called the column tangency simply "a different question". More exactly, order two would prove half of what its consumer needs (the advance is one sign) and none of the other half (a bounded slope).
**The tie's separator:** at a tied vertex the separator in code is a plane the proof builds (`tied_apart`), not the other face's surface. That is why the text's two cases are named by whose tangency it is, not by who owns the separator.
