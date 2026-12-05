# Review B mutants (frozen head ee1992136), `cargo test -p topo --lib injective::`
- M1 touch dropped + sides not moved (PR's "false sign" mutant): red on
  a_cell_opposite_a_reflex_corner_names_the_corner,
  the_opposite_quadrants_corner_is_signed_only_at_the_vertex (line 36921, the sphere),
  and probe_b_a_turn_away_the_corner_lies_past_the_vertex. 317 pass, 3 fail.
- M2 zero_of gate `!clips.any(ends_of contains v)` dropped: red on
  an_open_side_makes_a_corner_point only (428 pass, 1 fail).
- Probe: probe_b_a_turn_away_the_corner_lies_past_the_vertex (passes at head):
  cylinder, cell a turn away, side at wrapped line's lo 6.783185307179586;
  rect corner placed at hi 6.783185307179587, line width 8.9e-16; V's true u
  = 0.5 + 2pi lies strictly inside the enclosure, so the corner lies past V
  and edge 2's points (v = 1/2, u in (V.u, corner]) are in the rectangle.
