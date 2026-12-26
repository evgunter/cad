# Finish PR 11332 (P0): a seam closes where its two rows are one curve

Branch `scalar/a-seam-closes-as-a-curve`, head `3783159db84`. Row
`work/scalar/a-wall-torn-at-its-seam-by-its-weights-alone-finishes.md`.
A review of that head runs beside you; its fixes will come to this session.

1. Merge main. One conflict, in `topo`'s `test_support_closed_wall.rs`: main made
   `exchanged` `pub(crate)`.
2. **The question that decides the merge**: does a builder of ours store two seam
   rows whose weights differ by a rounding, so that a sound wall now reads open?
   Take the count over `sweep`, `editor-core` and `topo`'s unit rows
   (`notes/closure-count.patch` and `r15.sh` on
   `scalar/what-is-left-of-the-bounds-fixes`), fast sets and the slow rows that
   build a closed spline wall. Read each net that is newly open one by one.
   Main has a new kind, a spheroid, and an approximating screw wall: do either
   reach `spline_net_closes`? If a builder is found, stop and report before
   you choose a mend.
3. Then what the body lists as not run: the proportional wall at ε 1.37e-12,
   `slow_side_joint_rows` at the other two ε, `sweep` and `editor-core` fast, the slow
   rows of the files touched, workspace clippy, the gates, the doc gate.
