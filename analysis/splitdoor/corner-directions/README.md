# The probes of `splitdoor/corner-directions` (PR 11586)

They ask what the corners that the Boolean and the splitter cut make of a
spline edge, and were run on main, on the PR's base and on the PR.

- `short_edges.rs`: an edge at the cut corner that is short against the angle
  between its two faces. Roofs hipped at both ends, whose ridge is the edge (its
  two faces 0.01, 0.1, 0.6 and 1.6 rad apart), and a prism with one short side. Each
  is 2 to 10,000 ε long, and a line, a straight spline, a spline that leaves one
  end 0.3 ε aside over a tenth of its length (`hook`), or one that leaves both
  ends so over a hundredth, along `y` or `z` either way (`steep`: 42° off
  its line at 100 ε, the shortest that tier 3 certifies). In the third family, `cut`, a first split leaves the short
  edge of a roof's ridge a metre long. Four planes through the edge's end cut
  each, as a split and as ∩, ∖ and ∪ with a brick.
- `hooked_prisms.rs`: an edge a metre long that leaves the cut corner at a slope
  off its faces. Nine ways to leave, six sizes of the hook and nine planes,
  each as a split and four Booleans.
- `run.sh <tree> <out-dir> <name>`: puts both into a checkout, runs them at the
  three tolerances and takes them out again.
- `compare.py <out>/head-<eps>.txt <out>/base-<eps>.txt`: what one run of
  `short_edges.rs` builds that the other does not, and every volume of both
  against the closed form.
- `hooked.py <out>/*.hooked`: what each run of `hooked_prisms.rs` builds, every
  volume against the straight prism's.
- `slope-everywhere.patch`: every spline edge read by its slope, on which the
  hooked rows of `fitted_corner_rows.rs` go red.
- `corner_tests.txt`: the 85 slow tests of `topo` and `sweep` that cut a corner
  which a spline edge leaves, found with a counter at 672858a2. Four of them have
  since been renamed on main.

## Results

Main is 0bc6d30acd0 (2027-01-02), the base #11070 at b3868077a5c, which has main
of 2026-12-30 in it, and the head the merge of that into this branch
(69625c400ab; only comments have changed in the code since).

`short_edges.rs`, the same counts at ε 1e-9, 1e-6 and 1.37e-12. The three build
the same cuts, and no volume is off the closed form by more than 5e-10, which is
what they are printed to:

| edges | cuts | main | base | head |
|---|---|---|---|---|
| straight, hook | 1,600 | 1,512 | 1,512 | 1,512 |
| steep | 1,344 | 1,288 | 1,288 | 1,288 |
| line | 1,104 | 960 | 960 | 960 |

The 1,600 are the cuts of a first count, on main 8cdb4a699 of 2026-12-26, which
built 1,448 of them. None of those is lost. The other 64 came with main, and the
corner that refuses a short edge, which this branch had before, lost 232.

`hooked_prisms.rs`, hooked prisms alone; no volume is wrong on any:

| ε | cuts | main builds | base builds | head builds |
|---|---|---|---|---|
| 1e-9 | 1,980 | 1,271 | 671 | 953 |
| 1e-6 | 1,350 | 790 | 429 | 617 |
| 1.37e-12 | 1,980 | 1,480 | 689 | 971 |

The head builds all that its base builds, and 282, 188 and 282 more. Main builds
600, 361 and 791 that the head refuses, every one where the spline crosses the
plane inside the band (`Crossing(OnEdge…)`): main has come to read that since
the base took it in. Run this again once main is merged, since those poses then
reach the corner.
