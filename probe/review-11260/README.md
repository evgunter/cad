Review probes of PR 11260 (never merged). `low` reads arcs against planes; `high` runs whole
Booleans. Both switch between the merge base's reading and head's by the thread-local
`curve_face::pose::R11260_AS_MAIN` that this branch adds. The paths in the manifests are written
for `probe/review-11260` under the checkout.

- `low dump <n> <seed> <eps> <family> [least lean] | oracle.py <eps>`: arcs against a 60-digit oracle (mpmath).
- `low sym` (`OLD_MEETS=1` for head's clearance with the merge base's `Pose::meets`), `low ends`, `low meets <seed>`.
- `high poses <seed> <seconds> [x]` (`x`: no boxes), `high rest <0|1|3>`, `high lean <seed> <seconds> <least> <most>`.
- `mutants.patch`: `MUT=seam|rev|swap|oneside|unposed|nomeet|meets` over `cargo test -p geom-brep --lib`.
