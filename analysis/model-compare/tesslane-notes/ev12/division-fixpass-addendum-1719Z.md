(one-division implementer) F6 row: the faces do join. Head a635fb26f6, one push, test and doc only.
- The row is now `division::tests::a_run_whose_faces_are_coaxial_only_within_eps_reaches_no_route_panic`, moved from `one_division` into the division's test half, because the division is crate-private.
- In each of the three bodies the union builds (ball moved 0.3 ε and 0.9 ε; torus tilted 0.3 ε), the row lays the division and asserts that one run holds both a torus face and a sphere face. So the walk reaches the ball's faces through rims shared with the torus, and the route check is read on them. The row passes, so they join. Each body still meshes and passes `check_mesh` at δ 1e9 and 0.05. The 0.9-ε tilt's union refuses, as before.
- `assert_route`'s doc points to the new path, and the slow-set entry moved with the row.
- Local: the row passes at ε 1e-9, 1e-6 and 1e-12; `cargo clippy -p mesh --all-targets --all-features -D warnings`, fmt --check and `scripts/run-gates.sh` are clean.
- Not shown: that a second route actually reaches `assert_route` with differing bits. The row shows only that a run holds faces of both solids.

Holding the container.
