Review A mutants on ee1992136 + probes (apply with `git apply`):
- m0: rect_corners off (main's behaviour) -> PR rows red; two-points probe GREEN (main names the two-clip Point).
- m1: sides moved to the lines' INNER bound (lo for a high side) -> every PR row green; only review_a_probe_a_wide_line red.
- m2: touch dropped + sides not moved -> the_opposite_quadrants_corner_is_signed_only_at_the_vertex red (false sign), a_cell_opposite red.
- m3: touch dropped, sides moved -> only a_cell_opposite red (expectation); the sphere sign row stays green (None).
