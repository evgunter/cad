# What the lane has seen since the first reports

A local prototype at eps 1e-6 on ten poses (lofts of half-widths 1, 1.2, 1 at
z 0, 1, 2, degree 2; round; twisted 0.2 rad a section; cut by z > 0.6, by
y > 0.13, by a notch; one with its operands swapped). Two spline walls with
equal knots and weights whose farthest control-point pair is decided within
the zero are glued at the face-pair door.

- A glued pair is answered from the glue's record at the corners and never
  measured, for analytic and spline walls alike. No kind gate is in the way.
  Seen by print, on a cylinder of four quarter walls too.
- The `ConicBend` stop is the cut edge, a spline, read against the other
  half's cap plane. The curve's departure answered `On` in all ten;
  `side_read` drops that and asks for a bend. It is being fixed as a defect
  under the topo README's present rule on an edge that lies in the surface,
  outside this fork.
- With that `On` taken: seven poses stop at the next sector reading, against
  the wall (most likely the cap's cut edge against the spline wall; being
  printed). Three get past the corners and stop in `one_segment`, which joins
  only lines and circles.
- No union has been built by the lane. B built 6 of 24 at eps 1e-9 with
  shortcuts and the interior-loop guard switched off (its report).
- The control cylinder unites with its volume, cut across and along.
