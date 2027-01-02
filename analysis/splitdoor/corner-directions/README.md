# The probes of `splitdoor/corner-directions` (PR 11586)

They ask what the corners that the Boolean and the splitter cut make of a
spline edge, and were run on main, on the PR's base and on the PR.

- `short_edges.rs`: an edge at the cut corner that is short against the angle
  between its two faces. Roofs hipped at both ends, whose ridge is the edge (its
  two faces 0.01, 0.1, 0.6 and 1.6 rad apart), and a prism with one short side. Each
  is 2 to 10,000 ε long, and a line, a straight spline, a spline that leaves one
  end 0.3 ε aside over a tenth of its length (`hook`), or one that leaves both
  ends so over a hundredth, along `y` or `z` either way (`steep`, up to 84° off
  its line at 15 ε). In the third family, `cut`, a first split leaves the short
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

Filled in when the runs on all three trees are done.
