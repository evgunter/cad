# Designer B's probe: a well-posed f64 form of the torus gap

A throwaway probe for the rounding-selection design fork, not kernel
code. It is Python on IEEE doubles (the same arithmetic as `f64`; libm's
sine and cosine may differ from Rust's by an ulp). Needs `mpmath`.

- `gapform.py`: the form. `sweep(pose)` returns `('T'|'Z'|'U', info)`:
  transverse, tangent, undecided. `sweep(pose, MA)` runs the same sweep
  at 60 digits. `minimize(pose)` is a branch and bound on the banded
  reading, used only for diagnosis. `load(paths)` reads pose lines.
- `ref.py`: the reference. Critical points are located in `f64` on a
  4,096-point grid with refinements (kinks, close pairs, the seam at
  angle 0), and their values are taken at 60 digits. `reference(pose)`
  returns `gap`, the least distance of a critical value from a level.
  It still misses three roots closer than the grid.
- `breakers.py`, `folds.py`: poses made to break the form. `folds.py`
  solves `G' = G'' = 0` for a real fold. The family `merging critical
  points` in `breakers.py` is mis-built (a noisy root count) and is
  skipped by `summary.py` and `fam.py`.
- `run.py <tag> <pose files>`, `runb.py <eps>`, `folds.py <eps>`: run a
  set, judge it against the reference, pickle the rows. `regap.py`
  re-judges pickles after a change to `ref.py`. `summary.py`, `fam.py`:
  the tables in the report. `cond.py`: rounding of each decided length,
  `f64` against 60 digits. `mpcheck.py`: `f64` verdicts against 60-digit
  verdicts. `exhibit.py`: an early fold exhibit, superseded by `folds.py`.
- `poses/*.txt.gz`: the poses today's sweep was asked, with today's
  verdict, one `GAPDUMP` line each. `e12_def` and its like come from
  `torus_gap` and `cone_torus_pose` in `geom-brep`'s tests at the named
  eps and seed (`_A` are Designer A's two seeds); `sq_*` come from
  `the_square_wall_arm_agrees_with_the_traced_section` in `topo`.

A pose line's fields: core frame `c`, `a`, `u` and radius `R`; the
spine kind with its axis line `o`, `d` and `r2` (circle) or `cos`, `sin`
(cone); the radii `ra`, `rb`; the band `zero`, `esc`; today's verdict
(`T`, `Z`, `U:<row>`).

Example: `python3 run.py fz12 poses/e12_def.txt.gz poses/sq_1e-12_2.txt.gz`

The lines were printed by this wrapper around `critical_gap` in
`crates/geom-brep/src/pair_section/gap.rs` (not committed anywhere):

```rust
let res = critical_gap_inner(core, spine, [ra, rb], rows, band);
if std::env::var_os("GAP_DUMP").is_some() && std::any::type_name::<T>() == "f64" {
    let f = core.circle.frame();
    let sp = match spine {
        Spine::Line(l) => format!("LINE o={:?} d={:?}", l.origin, l.dir.get()),
        Spine::Circle { axis, radius } => format!("CIRCLE o={:?} d={:?} r2={:?}", axis.origin, axis.dir.get(), radius),
        Spine::Cone { axis, cos, sin } => format!("CONE o={:?} d={:?} cos={:?} sin={:?}", axis.origin, axis.dir.get(), cos, sin),
    };
    let v = match &res { Ok(Gap::Transverse) => "T".to_string(), Ok(Gap::Tangent { .. }) => "Z".to_string(), Err(e) => format!("U:{:?}", e.predicate) };
    eprintln!("GAPDUMP c={:?} a={:?} u={:?} R={:?} {} ra={:?} rb={:?} zero={:?} esc={:?} verdict={}", f.origin(), f.axis(), f.u_ref(), core.circle.radius(), sp, ra, rb, band.zero(), band.escalate(), v);
}
res
```

## Round 4: Form A on these poses

`round4/` holds what ran Designer A's form (`analysis/design-fork/selection-form-A`,
b74507d13) on this probe's poses. Copy the two `.rs` files into
`crates/geom-brep/tests/` of that checkout and add a `[[test]]` entry
for each to `crates/geom-brep/Cargo.toml`.

- `exportA.py <rows.pkl>...`: one line per pose (eps, kind 0/1/2, c, a,
  u, R, o, d, size, ra, rb) from a pickle `run.py`, `runb.py` or
  `folds.py` wrote.
- `zz_b.rs`: `POSES=<file>` runs Form A's gap (`MODE`, default 3) on each
  line and prints `V <verdict> <microseconds> <cells>`.
- `judgeA.py <name>...`: tabulates `<name>.pkl` against `<name>.A`
  (the `V` lines), by this probe's reference.
- `sigma.py <eps> <fold|brk> <n>`: for line partners, the least
  translation of the partner that makes the pair tangent, at 40 digits,
  derived here and not taken from Form A.
- `afam.py <POSE files>`: this probe's form and reference on the `POSE`
  lines Form A's `zz_probe` prints.
- `zz_c.rs`: each pose through `geom_brep::pair_section` and its
  `carry` with the march, under today's gap and under Form A's.
- `repose-on-form-A.diff`: Form A's `gap.rs` (b74507d13) with this
  probe's re-posing behind `GAP_REPOSE=1`, as run on
  `sectarms/graze-row-reference` (1cb56be2a) with `GAP_MODE=wp`.
- `move.py <name> <n> <KIND>`: for all three partner kinds, the least
  move (a shift, and a turn levered at the core radius) that makes the
  pair tangent, derived here; f64, so for eps 1e-9 and up. It can miss
  a minimum, so read it capped by the critical gap.
- `nearpar.py <eps>`: near-parallel double roots (the core running
  almost along a line or a circle partner, off it along the core's
  axis, two critical points merging).

## Round 5: the finished Form A (7a8871ebb)

Run with `round4/zz_b.rs` over that commit's `gap_probe.rs.txt` as
`gap.rs` and main's `rows.rs`, mode 3.

- `round5/conefam.py <eps>`: a cone with the core 1e-13 to 1e-2 R off
  its axis, a level 0 to 100 eps off each critical value.
- `round5/movecand.py`: `round4/move.py` over the refusals whose
  critical gap is past 25 eps (`cand.pkl`, a list of (name, row)).
- `round5/tangent-outside-the-band.poses`: three line poses at eps
  1e-12 that read tangent with the nearest critical value 2.21, 4.93
  and 5.02 eps from a level (rows 4179, 4253, 4254 of `brk_1e-12`), in
  `exportA.py`'s format.
