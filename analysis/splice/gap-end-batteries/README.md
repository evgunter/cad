# The gap-end unit's batteries and probes (PR 9793)

The register for the counts PR 9793 (`splice/gap-end-escalates`, C5: an
end the band reads in its gap owns no meeting) states. None of these is
built by the workspace: each `.rs` here is a `#[cfg(test)]` module of
`geom_brep::curve_face`, copied in to run.

| File | What it is |
|---|---|
| `zz_probe.rs` | PR 9591's second review's rows (`rows()`): conics against tori, spheres and cylinders at ε 1e-8, 1e-9, 1e-12 |
| `zz_ends_gen.rs` | the 182,160-arc end battery's list from those rows: every fifth row, the first two crossings, both ends, 1e-10 to 1 m either side (`REVIEW_ENDS_GEN=<list>`) |
| `zz_gapend.rs` | the reader: each listed arc through `cross`, one line each (`GAPEND_IN=<list> GAPEND_OUT=<read>`); `rows864()` and `zz_gapend_gen864` are the 864-arc battery (`cdw_edge_pos.rs`'s near Villarceau circles) |
| `zz_gapjudge.rs` | the judge: each read line against the exact oracle (`conic_oracle::exact`), PR 9591's rules and C5's gap-end rule (`GAPJUDGE_IN=<read> GAPJUDGE_OUT=<judged>`) |
| `tally_b2.py` | tallies judged files line for line (`python3 tally_b2.py <new> <old>...`); `analyze_final.py` and `tables_final.py` made the PR's first tables from judge output with two more columns |
| `zz_review_probe.rs` | the first review's probe: 256,830 gap arcs (`zz_gap_ends_probe`) and 717,444 graze arcs (`zz_graze_probe`), lines and circles against a plane, a sphere, cylinders and ring tori, ε 1e-12, 1e-9, 1e-6, judged by the analytic distance and by `conic_oracle::settled_meetings` |
| `zz_uncovered_end_probe.rs` | the second review's probes; `zz_gap_end_outside_every_window` counts refusals with an end in the gap that no window covers and no meeting holds or rings (81,912 arcs) |
| `instrument.py` | scratch switches for the measurements below, never landed: `ZZ_GATE=whole` (the end pass skipped where any window lies on the span), `ZZ_QUOTE=first` (`Span::place_root` quotes the first uncertain run), `ZZ_OTHER=drop` (`owed_ends` asks a meeting held at the other end for its run there); it also adds the modules above |

To run: `python3 analysis/splice/gap-end-batteries/instrument.py .` from the
repository root (or copy the `.rs` files into
`crates/geom-brep/src/curve_face/` and declare them), build
`cargo test -p geom-brep --lib --no-run`, and run each test by its exact
name with its environment, e.g.
`GAPEND_IN=all.list GAPEND_OUT=all.read <test binary> --exact curve_face::zz_gapend::zz_gapend_read`.
Debug builds take minutes for every one of them. The list the batteries
read is `zz_ends_gen`'s (tagged by row) followed by `zz_gapend_gen864`'s
(tagged `E`).

## At the fix pass's head (`7910145602`, main `75be5251f1f` merged)

- **End battery and 864-arc battery** (183,024 arcs; 21 rows lying on
  the surface, 1,680 arcs, set aside): 151,751 right, 29,587 refused,
  6 wrong by the judge. The 6 are PR 9591's review's `a = 9000` poses
  at ε 1e-12, outside the 1 km session box (rows 17210 and 18035), wrong
  on main alike. The same line for line as at `2bdaff10b95`, the head the
  PR's first tables were read at, and the same with `ZZ_GATE=whole`.
  Main (`3c1e9da0c27`, read then): 153,226 right, 21,808 refused, 6,310
  wrong by the gap-end rule's judge.
- **The first review's probe**: 70,358 of 256,830 gap arcs and 308,818 of
  717,444 graze arcs answered, as at every earlier head; 0 ends in the
  gap unheld, 0 ends on the surface unheld, 0 end meetings at an end
  decided off, 0 inside meetings off the surface. The graze probe's 281
  silent tangent lines on the torus are
  `work/germ/the-line-torus-door-misses-silently-within-the-band.md`.
  `settled_meetings` fails 2,075 answers, none on an end rule: 2,063
  touch meetings standing for two true roots within the zero band of
  each other, which the standard counts one per inside meeting, and 12
  held at a start 1.0002ε off, on the band's edge. Unchanged by
  `ZZ_GATE=whole`.
- **The uncovered-end probe**: 55,923 of 81,912 arcs refused; 0 with a gap
  end no window covers and no meeting holds or rings. With
  `ZZ_GATE=whole`: the same 55,923 refused, 5,706 with such an end.

## At the merged head (main `c060071bba` merged)

Main's run reader (one walk of a run's pieces, `walk_pieces`, and a
line's run on a plane, a cylinder or a sphere in closed form,
`ConvexLine`) is merged under this unit's gap-end rule.

- **End battery and 864-arc battery**: line for line the same as at
  `7910145602` (151,751 right, 29,587 refused, 6 wrong; 1,680 arcs set
  aside).
- **The uncovered-end probe**: the same 55,923 of 81,912 refused, 0 with
  a gap end no window covers and no meeting holds or rings.
- **The first review's probe**: 70,337 of 256,830 gap arcs answered (21
  fewer: 23 fewer on the sphere at ε 1e-12, one more on the round
  cylinder at ε 1e-6 and at 1e-9) and 308,857 of 717,444 graze arcs (39
  more). Its failures are the same line for line: the 2,075
  `settled_meetings` failures and the 281 silent tangent lines on the
  torus. Which arcs moved was not traced; main's closed-form line runs
  and its walk are what changed under them.
