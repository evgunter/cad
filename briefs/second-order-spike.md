# EMBEDCORNER — the second-order spike (measurement lane brief)

Branch `embedcorner/second-order-spike` (never merged). You change no
production code that lands. Read first: `docs/prompts/implementer-discipline.md`
(its verification, local-run and foreground rules bind you),
`CLAUDE.md`, `work/embedcorner/program.md`, and the unit
`work/embedcorner/the-second-order-parting-encloses-its-curvatures-tightly-enough-to-certify.md`
(the spec). Read PR 8059 (merged), its `[topology.tiers]` second-order
sentence and its comments: the conceded ball is √(2·K·ε/κ_rel), and the
parting reads ½·κ_rel·run² against K·ε with the curvatures decided
apart through per-cell enclosures.

**The question.** Is enclosing κ_rel over the walk's cells tight enough
that ½·κ_rel·run² passes K·ε at a depth the walk reaches, on real
bodies? Both designers asked for this before the arm is built.

**The witnesses.**
- The plane-tangent-to-a-hole body on
  `work/embedcorner/a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local.md`.
- The horn and lens on
  `work/embedcorner/a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth.md`.
- EMBEDSMOOTH's census bodies refused `Uncertified { arm: SecondOrder }`
  at an `EdgeClass::End` edge (`work/embedsmooth/the-second-order-arm-certifies-a-declared-wedge-0-edge.md`
  and its census; `wedge_end_doors`): a sample of at least ten, named.

**What to measure, per witness and per contact**, at `f64` and
`Interval`: for the cells the walk makes around the contact (depth 0
up), the enclosure of κ_rel (lo, hi) and whether it is decided off
zero; the run the reading would lever at (tier 3's kept run where one
exists, else the cell's); ½·κ_rel.lo·run² against K·ε; the first depth
at which it passes, or that none does to 40. Then the same with κ_rel
enclosed by the mean-value form about the contact, and with κ_rel taken
as a single enclosure at the vertex (what a tier-3 fact would carry).
Compare each depth against the radius of the conceded ball.

Write a throwaway harness (a `MEASUREMENT ONLY:` commit) wherever is
quickest — a test in `topo` reading the cells, or the census door on
`origin/embedcorner/converging-walls-measure` adapted.

**Report** (≤150 lines), results also committed as
`measure/second-order-spike.md` on your branch: per witness, the table;
then one recommendation among (i) the per-cell enclosure as is, (ii) a
tighter enclosure (which), (iii) κ_rel from tier 3's fact, with the
evidence; and anything that would make the arm refuse valid bodies at
any of the three.
