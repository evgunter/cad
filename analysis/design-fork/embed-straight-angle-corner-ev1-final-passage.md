# The passage as agreed after Ev's question (PR 8624, branch embed/ev-straight-corner @ 9691d7e023)

  **A side, and the order it is read at.** Where that proof parts two
  pieces, it shows a *side*. A piece of a face or of an edge touches a
  *separator* only on what is shared. Elsewhere it lies strictly to
  one side of it. A separator is the zero set of a function the proof
  chooses: a face's own surface, a plane, an edge's curve continued
  past its end.

  Follow that function along the piece, leaving what is shared. The
  piece's **order of contact** is the order of that function's first
  derivative there that is not zero. A piece that leaves the separator
  at an angle has order one. A piece tangent to it has order two or
  more.

  The side is read at the order of contact, by two readings over the
  piece:
  - The derivative of that order is decided one sign, off its
    enclosure.
  - The lower orders are zero on what is shared only to within the
    stored data. How far they could carry the piece across the
    separator is bounded as one distance and decided within ε. That
    crossing the proof concedes. It is held within ε on its own,
    beside the error of the shared edge or vertex itself; the two are
    not summed.

  An order is not enough where its derivative's enclosure holds zero
  at a point of what is shared. No smaller cell holding that point
  changes that. The next order is then read. Orders one and two are
  read; a contact of order three or more is not.

  At order two the conceded distance is the **depth**. Take the
  derivatives of the piece's distance off the separator. The depth is
  (the largest first derivative on what is shared)² ÷ (2 × the least
  second derivative over the piece).

  A tangency is the body's or the proof's. That decides what a failure
  means.

  **The body's tangency.** Two cells leave what they share along one
  tangent ray. Every separator between them is then tangent to that
  ray, so order two cannot be avoided along it. The two leave along
  one ray in these places:
  - an edge's end, a cusp or a knife slit;
  - at a vertex, two faces' corners sharing a ray;
  - at a vertex, one face's two edges leaving it along one ray.

  There the second derivative is the two cells' relative curvature
  across the contact, and the depth is how deep they could cross
  beside it. A cell where either reading does not resolve is split.
  Where no smaller cell can resolve it the question refuses, naming
  the contact; its recourse is the relative curvature's reciprocal
  ([tolerance.epsilon]).

  Two things are not decided again over a cell. That the two
  curvatures are apart is tier 3's fact where it holds one (an end, a
  tied vertex). How far the faces part is asked by the distances
  between faces that meet, listed above. Where tier 3 holds no fact,
  the two readings are the only ones.

  **The proof's tangency.** A cell is tangent to a separator the proof
  chose, and shares its leaving ray with no other cell. The body is
  valid whichever way the cell bends, so tier 3 keeps no fact of it.
  Where the side does not resolve, the proof reads the cell another
  way. Where no reading presents the cell or a smaller one, the
  question refuses, naming the two faces and what they share. It does
  not refuse as a tangent contact.

  This arises at a face's corner where two of its edges meet at a
  *straight angle*: they leave the vertex along opposite rays. The
  corner is read from one edge, against that edge's curve continued
  past the vertex, and the other edge is tangent to that curve. Where
  the other edge bends to the face's side and its depth is within ε,
  the corner is read from the one edge. Otherwise the two edges are
  read as one curve through the vertex, where the chart has that
  reading. It asks no angle.

