# Probes for the review of PR 11690

Report branch only. Nothing here goes on the PR's branch.

| File | What | How it was run |
|---|---|---|
| `oracle.py` | 50-digit distance from a point to a spheroid's meridian ellipse (Eberly's root, checked against a brute-force search), and ports of `off_spheroid` and of the residual | imported |
| `gen.py` | writes `off_spheroid_points.txt` and `off_spheroid_boxes.txt` (the oracle's distance, rounded **down** one place) | `python3 gen.py` |
| `off_spheroid.rs` | `geom` test target `review_m8_off`: the Rust `off_spheroid` at `f64` and `Interval` against those files. Its assertion trips on rows where the bound equals the distance, by the one place the file was rounded down; read the two summary lines it prints | `cargo test -p geom --test review_m8_off -- --nocapture` |
| `edges_on_spheroid.rs` | `geom-brep` test target `review_m8_edges`: one carrier against one spheroid at the pcurve doors and the edge certificate | `CAD_TOLERANCE_EPS=… cargo test -p geom-brep --test review_m8_edges -- --nocapture --test-threads=1` |
| `edges_truth.py` | the 30-digit distance of each moved carrier in that table | `python3 edges_truth.py <table> <eps>` |
| `sweep_bodies.rs` | `sweep` test target `review_m8`: revolved bodies, sound and unsound, asked of tier 3 and of the embedding. Tables, no assertions | `CAD_TOLERANCE_EPS=… cargo test -p sweep --test review_m8 -- --exact <test> --nocapture` |
| `rollmut.py`, `rollmut.txt` | the rolling ball at the least radius and at the equatorial radius against the oracle | `python3 rollmut.py` |
| `sweep1.py`, `sweep2.py`, `sweep3.py` | the port of `off_spheroid` against the oracle, and its tightness by depth | `python3 …` |
| `hooks.py` | the script that put the env-switched mutants into the sources | already applied |
| `out.tar.gz` | every table the report cites | — |

`unsound_bowl_inner_through_outer` and `unsound_bored_bowl` in
`sweep_bodies.rs` are **not evidence**: restating a wall moves it off its
own seam meridian, so tier 3 refuses for the edge. They are kept so that
nobody writes them again.

## The mutants

`geom_core::review_mutant(name)` reads `M8_MUTANT` once. Unset, every
site is the frozen head's code. Each name and its site:
`grep -rn 'review_mutant("' crates`. One run:

```
M8_MUTANT=<name> cargo nextest run -p geom -p geom-brep -p topo -p sweep \
  --ignore-default-filter \
  -E '(test(spheroid) | test(/an_ellipse_arc_centred/)) & !test(/symbol|review_m8/) & !binary(/review_m8/)'
```

The topo crate also holds one probe in a module's own tests,
`spheroid_region::tests::review_m8_room_lost`.

## A re-association is not bit-identical

`(x*y)/r` and `x*(y/r)` differ in the last place for 34 805 of 100 000
triples drawn uniformly from `[-1, 1]² × [0.5, 2]` (Python floats, seed
1), for instance `x = -0.8715265366755249`, `y = 0.026774969650198654`,
`r = 0.5586485917049483`: `-0.04177061737077539` and
`-0.0417706173707754`.
