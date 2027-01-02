# CURVE — the plan

Present state only. The story is in `log.md`, and the rows' live state is
in their files.

## The P1 slate

None of these waits on another, except where the table says so.

| row | cost | ground |
|---|---|---|
| `nothing-keeps-a-conic-as-large-as-the-suspect-readers-fail-on-out-of-a-built-body` | M | every door that puts a conic in a body; *One constraint on every conic unit*, below |
| `a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent` | M | `geom-core/src/dual.rs` and five readers |
| `greville-linear-precision-hull-has-five-homes` | M | `geom_core::spline` |
| `a-spline-window-restriction-has-four-spellings` | M | `geom_core::spline`, after the Greville row, which adds to the same module |
| `a-centre-held-far-conics-touch-is-dropped-by-a-carrier-walk-on-points-evaluated-about-its-centre` | M | parked on ONEROUND's rounding-reach row; PR 9160 is held on it |

## Conics: what was decided

PR 7523's body holds the three designers' final texts (A, B, C; they agree, and differ only in two details named below). The fork's seven rounds, the first reports and what Ev was sent are on `analysis/design-fork/conic-reader-interface`; `docs/DESIGN-FORK-LOG.md` row 305 is the summary. In one paragraph:

A conic states where it is as one opaque position about the point it stores. One polynomial along a conic, in `geom`, is built from that position; `geom` states numbers (values with a rounding bound read at the point, ranges, coefficients about an anchor the caller names, and at degree one the extremes and roots posed by the placement's own rule) and `geom-brep` makes every decision. A point is read against a conic three ways (its parameter, its height over the conic's plane, its level). Two conics are compared through three doors. The centre is a wrapped datum for reporters and for mints of a new entity's datum; asking for it never panics and no decision reads it. A conic made from a conic is a map that keeps its placement. `Conic::frame`, `along`, `semi_axis_vectors` and `unit_in_plane` leave, and `u_ref` and `v_ref` leave the trait in the end state. Verdicts read from centre-built conics may move, each judged against an oracle when its unit lands.

**Where the three texts differ, to be measured by the unit that meets it:** who forms the quartic ladder's coefficients from the polynomial's jets (the polynomial on request, or `geom-brep`); the first-degree root form of an arc-held conic on `Interval`.

### One constraint on every conic unit

**The remaining readers are converted before the edge certificate's size limit is lifted for a conic held on its arc.** The purpose is the reason given with that order in PR 7523 (Designer C): the suspect readers must not become reachable in a built body before they are converted.

*Not yet*: nothing holds that purpose today (`nothing-keeps-a-conic-as-large-as-the-suspect-readers-fail-on-out-of-a-built-body`). What was measured when the sentence was written, and what is measured now (2026-12-26, ε 1e-9):

- The limit meant (`KernelLimit`, about ε/6e-16 of semi-axis, 1.7e6 m) was taken to keep every such conic out of any built body, and a unit that minted an arc-held conic past it was to be prevented for that reason. **It does not stop an arc-held conic**, on main either: the certificate accepts a plane's own cut of a cylinder, and two equal cylinders' ellipse, to a semi-axis of 4e8 m.
- The largest sections seen in a built body: 4.0e6 m on main (a split rod), 7.1e6 m with PR 11604 (a filleted roof's end cut).
- The readers known to go wrong do so from 1e8 m (`analysis/oneround/conic-suspects/task1.md` to `task3.md` and `sweep2-readers.md`, on `oneround/conic-suspects-probe`). A search for a wrong answer in a built body found none.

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
