## For Ev

**Short answer.** There is one principle. The paragraph you were shown should not stand as written: it describes one case as if it were a new rule. I would replace it, and the tangent-contact sentences you signed today, with the principle stated once and its cases listed under it.

**1. The principle (likely).** Most readings the proof stands on say which side of a zero something lies.
- *Zero set Z.* What the two cells share: an edge or a vertex.
- *Function f.* A function that vanishes on Z, restricted to something beside Z: a face, or one of a face's edges.
  - At a crease, f is the separator ψ read on the other face.
  - At a corner, f is the second edge's height off the first edge's curve continued past the vertex. On the witness that is ψ's sign carried along the face's boundary: the separator vanishes on the chart line v = v₀ that the height is measured from.
- *Fact.* f has one sign on the thing, off Z.
- *How it is read.* By Taylor's theorem along the direction leaving Z.
  - Read the lowest-order derivative whose sign is decided over the piece. Its sign is read off its enclosure and held against no band.
  - The lower orders are zero at Z only to within the stored data. Bound them as the depth of the wrong-side excursion they allow (for order 2: rate² ÷ (2 × least second derivative)). That depth is a distance, conceded within ε beside Z.
- *Which order.* The body's geometry sets it, not the cell. It is first order at a crease or a transverse corner. It is second order where the jet at Z is degenerate: two faces tangent along an edge's end, a tie, a straight angle of one face's corner. The lens node is the same reading in factored form: ψ = μ·P_e·P_f + R. The sign of each of the two planes P_e and P_f is first order, and R is the conceded distance.
- *Where the cases really differ: what an unresolved side means.*
  - Two faces at a contact: f is the gap between two bodies. An unresolved side means they stand within the band of each other, so the refusal names the contact.
  - One face's corner: Z is continued past the vertex, which is a line of the proof, not of the body. An unresolved side is the proof's limit, and the body is valid. So it refuses as unread and names no shape to change.

**2. Where else** (checked in `injective.rs` on main):

| site | f, or what is read | when it vanishes today | principle? |
|---|---|---|---|
| `sign_on`/`departing`, then `curving`/`curves_off`, `tied_parted` | face's sine off ψ | second order at an end or a tie | yes, ratified |
| `pencil` (lens node) | ψ = μ·P_e·P_f + R | factored second order, R within the band | yes, ratified PR 8077 |
| `leaves_line`, `leaves_curve`, `leaving` (a straight edge off a curve) | corner height | split to the floor, refused (the witness) | yes, this fork |
| row `two-rims-tangent-at-a-vertex-alone…` (P2, open) | ψ at a vertex shared alone, two tangent cones sharing a line | split to the floor | likely yes, not traced |
| `column_advance`/`advance`/`graph_slope`; the sibling row | a curve advances along an axis | `Local` forever | **no** |
| `monotone` (least eigenvalue) | the chart is one-to-one over a cell | vanishes at chart singularities | no |
| `cusp` | the faces' normals are opposed | none: it reads tier 3's end fact | no |
| `Zero::None` (`centred`) | a face away from what is shared | read as a distance past the band | no |

Why the "no" rows are not the principle's:
- `column_advance` and the sibling: the next order proves monotone, but with an unbounded slope at the vertex. The consumers need a bounded slope (the graph separator hulls the slopes) or a nonzero rate along the column (`sign_on`), so the next order does not prove what they need. It is a different question.
- `monotone` vanishes at chart singularities, which are tier 3's chart-singularity vertices.
- `cusp` reads tier 3's end fact and decides no side.
- `Zero::None`: a face tangent to the separator's surface away from Z has nothing shared to concede beside. Its answer is another separator, or the distances to the other face itself. A different question.
- `corner_lean` and `alone_run` hold a lean against the band, but only to choose a reading, not as a proof step.

**3. How far (likely).** The principle recurses: read the lowest order that is decided, and bound the lower orders' excursion as one distance. The code should read to second order only, where an enclosure of the second derivative exists (harmonic and iso chart rows now). The text should state the principle, say the certificate reads up to second order, and say that a side decided only past that order is unread.

Valid bodies that would still refuse:
- a straight corner that is curvature-continuous (a G2 joint) against a chart line;
- a tie whose curvatures agree. Tier 3 refuses this today as `HigherOrder`, a validity refusal (row `a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair`).

That is an asymmetry you may want closed. Tier 3 calls a contact that parts only at third order invalid, while this text calls a corner flat to second order valid but unread. I would make the tie's refusal a limit too; that is a separate question, which I am not putting here.

**4. The words.** Replace the passage in `[topology.tiers]` from "Where the two leave what they share along one tangent ray" through "these readings are the only ones", and the straight-angle paragraph, with:

> Most readings the proof stands on say which side of a zero something lies. The zero is what the cells share. The thing is a face, or one of a face's edges, beside it. Its side is read by its first derivative leaving the zero. Where the body's own geometry makes that derivative zero, it is read one order up, by two readings over each cell:
> - the second derivative's sign, read off its enclosure and held against no band;
> - the **depth**: how far the first order, zero only to the stored data, lets it stand on the other side first. It is a distance, decided within ε.
>
> The first derivative is zero in two kinds of place:
> - **A tangent contact.** Two faces leave what they share along one ray: an edge's end (a cusp or a knife slit), two faces' corners sharing a ray, or one face's two edges leaving a vertex along one ray.
> - **A straight angle.** One face's two edges leave a vertex along opposite rays. The second edge is then tangent to the first edge's curve continued past the vertex.
>
> That the two curvatures at a tangent contact are apart is tier 3's fact where it holds one (an end, a tied vertex). Neither that nor how far the faces part is decided again over a cell. A cell where either reading does not resolve is split. Where no smaller cell resolves it, the question refuses naming the contact. Its recourse is the relative curvature's reciprocal.
>
> At a straight angle the zero is no part of the body, so the body is valid whichever way the edge bends. Tier 3 keeps no fact of it. An edge that bends to the face's side is read from the first edge. One that bends away, or whose bend no cell decides, is read with the first edge as one curve through the vertex. Where neither reading holds, the corner is unread, and the question refuses naming the faces and what they share.
>
> No side is read past second order. Where tier 3 holds no fact, these readings are the only ones.

What changes in your signed sentences:
- The list of contacts and both readings stay word for word in substance.
- Their opening becomes the general statement, so they no longer read as the only place a reading goes up an order.
- "No side is read past second order" is new. It says where the principle stops in code.

**5. The units.**
- `embed/corner-order-up` builds the same thing, with one change: the reader is one helper (the rate at the point Z, the k-th derivative over the piece, the depth), called by `leaves_line`, `leaves_curve` and `leaving`.
- `embed/contact-depth`'s depth is that helper's depth, read along the contact. The two lanes should share the depth function and its conversion to metres, not write it twice.
- Neither lane's scope grows. The two-rims-at-a-vertex row is the helper's next consumer, after a trace.

## For the orchestrator

- **What I checked.** `departing`, `parts`, `curving`, `curves_off`, `sign_on`'s arms, `turn_read`, `pencil`'s doc, `leaving`, `column_advance`/`advance`, the call sites of `SELF_INTERSECTION_*` (14 constants), and the row titles in `work/embed*`.
- **What I did not check.** Whether the two-rims row's pairs part at second order (it says "no first-order separator parts them"). Whether any pinned body reaches a G2 straight corner or a tie decided at third order.
- **Possible filing.** Tier 3's `HigherOrder` refusal of a valid third-order tie is a validity refusal for a proof limit. Check its row before filing.
- **The paragraph already on PR 8624 is superseded** by section 4 if Ev takes it. That changes text Ev signed today, so it stays `[ev]`.
