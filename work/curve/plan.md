# CURVE — the plan

Present state only. The story is in `log.md`, and the rows' live state is
in their files.

## The P1 slate

None of these waits on another, except where the table says so.

| row | cost | ground |
|---|---|---|
| `a-construction-whose-centre-runs-off-still-stores-a-centre` | H | the four mints |
| `an-azimuth-over-a-box-that-reaches-zero-length-reads-angle-zero-and-says-nothing` | M | `geom/src/azimuth.rs`; ATTEMPTS waits on it |
| `a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent` | M | `geom-core/src/dual.rs` and five readers |
| `greville-linear-precision-hull-has-five-homes` | M | `geom_core::spline` |
| `a-spline-window-restriction-has-four-spellings` | M | `geom_core::spline`, after the Greville row, which adds to the same module |
| `a-plane-or-pair-lane-on-a-spline-wall-ends-an-off-carrier-as-its-limbs-bound` | M | `edge_nurbs.rs` |
| `limb-2-logs-other-decisions-at-an-enclosure-scalar-than-at-the-witness` | M | `edge_nurbs.rs`, one lane with the row above |
| `a-centre-held-far-conics-touch-is-dropped-by-a-carrier-walk-on-points-evaluated-about-its-centre` | M | parked on ONEROUND's rounding-reach row; PR 9160 is held on it |

## Conics: what was decided

PR 7523's body holds the three designers' final texts (A, B, C; they agree, and differ only in two details named below). The fork's seven rounds, the first reports and what Ev was sent are on `analysis/design-fork/conic-reader-interface`; `docs/DESIGN-FORK-LOG.md` row 305 is the summary. In one paragraph:

A conic states where it is as one opaque position about the point it stores. One polynomial along a conic, in `geom`, is built from that position; `geom` states numbers (values with a rounding bound read at the point, ranges, coefficients about an anchor the caller names, and at degree one the extremes and roots posed by the placement's own rule) and `geom-brep` makes every decision. A point is read against a conic three ways (its parameter, its height over the conic's plane, its level). Two conics are compared through three doors. The centre is a wrapped datum for reporters and for mints of a new entity's datum; asking for it never panics and no decision reads it. A conic made from a conic is a map that keeps its placement. `Conic::frame`, `along`, `semi_axis_vectors` and `unit_in_plane` leave, and `u_ref` and `v_ref` leave the trait in the end state. Verdicts read from centre-built conics may move, each judged against an oracle when its unit lands.

**Where the three texts differ, to be measured by the unit that meets it:** who forms the quartic ladder's coefficients from the polynomial's jets (the polynomial on request, or `geom-brep`); the first-degree root form of an arc-held conic on `Interval`.

### One constraint on every conic unit

**The remaining readers are converted before the edge certificate's size limit is lifted for a conic held on its arc.** That limit (`KernelLimit`, about ε/6e-16 of semi-axis: 1.7e6 m at ε 1e-9) is what keeps every wrong answer measured so far out of any built body: the largest section a door builds is two decades below where the readers go wrong (`analysis/oneround/conic-suspects/task3.md` on `oneround/conic-suspects-probe`). A unit that loosens it, or mints an arc-held conic past it, exposes the readers the sweep marks suspect and nobody could run (`sweep2-readers.md`, `task1.md`, `task2.md`).

### Exit criteria for the conic part

- No function outside `conic.rs` reads a conic's centre or frame to find a position: the gate's count is zero and the gate, with `Conic::frame`, `along`, `semi_axis_vectors`, `unit_in_plane`, `u_ref` and `v_ref`, is gone.
- The seven reproductions (`analysis/oneround/conic-suspects/src/suspects_repro.rs`) and the suspects' ladder (semi-axes 1e2 to 1e9, both ε) answer rightly or refuse at every size, as rows of the suite.
- Every verdict a unit moved on a centre-built conic was judged against an oracle, in that unit's PR.

## Splines and spline edges: what stands

- A narrower bound is not evidence that a width fix is right.
  Containment is, tested against exact arithmetic.
- A change to what a producer emits owes a run of the slow set and of the
  tour at every ε before it merges.
- `elevation-past-degree-ten-agrees-to-1e-11-with-no-bound` is a design
  fork: whether a disagreement past the estimate refuses or is carried.
- The two `plane-nurbs-*` refusal rows both edit `PlaneNurbsRefusal`, so
  they are one unit.
