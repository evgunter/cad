# Brief: the graph separator's corner value across a run's junction (P1)

Row: work/embedchart/the-graph-separators-corner-value-on-a-run-is-not-shown-across-the-junction.md. Read it in full, and PR 9466 (merged at 56f93362ff) with its comments.

Branch: embedchart/run-junction, from origin/main. Open a PR titled "embedchart: graph corner value across a run's junction". Close the row in that PR (status closed, closed/pr/branch set, plus a log line in work/embedchart/log.md).

## Goal
Make `Psi::corner_value`'s graph arm sound where the graph runs on past a listed vertex V, so the docs no longer have to concede the step `sup|∇ψ|·(tol_e+tol_o)` at `s(V)`.

## Steps
1. Measure first. Prototype "refuse the run side" (the row's cheap option) on a measure branch. Report which rows and bodies lose a certificate: the straight-angle row `a_straight_angle_of_two_conics_at_a_vertex_alone_parts_a_corner_off_it`, the topo lib door (ask-by-ask diff against main, as PR 9466 did), the sweep conic witnesses, and the fat bar (253 / 12).
2. If refusing costs only unit rows that can be re-posed honestly, take it. If it costs a body certificate, or the straight-angle row's certificate is one we want, implement "two roots" instead. In that case, name what γ is between s_e(V) and s_o(V), whether the two graphs overlap there or leave a gap, and show that the hull holds there. If neither works cleanly, stop and report; that is a design fork.
3. Add a unit witness: a run whose two carriers meet V a tolerance apart, with a corner on the run's side, that the old reading signs and the new one does not (or signs only within ε). Make it go red under the conceded reading.
4. Update corner_value's doc and the module docs (present tense) to drop the run-case concession. Re-pin the census if the counts move, and say why.

## Constraints
- Shared ground: crates/topo/src/injective.rs. clearance.rs is EMBEDWALK's; don't touch it.
- Change no DESIGN.md decision. If one would need changing, stop and report.
- Run: topo lib nextest --profile ci, clippy -D warnings (topo, geom-core), fmt, work.py lint, certified_endpoint_census.
- Report to @parent with your measurements, the choice and its reasoning, the mutants (each guard you add, shown to go red), and the gate ok result on your head.
