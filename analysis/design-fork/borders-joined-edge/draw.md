# Draw, 2026-12-24, protocol d2e2d2ea1

Bytes 47, 111. 47 < 86: three designers. 111 mod 3 = 0: Fable is A; B and C are Opus.

The protocol hash above was read in a shallow clone, and is wrong: the protocol in force is `e4f7f90fbd`.

First reports: A.md (Fable 5.2, 176,697 tokens), B.md and C.md (Opus 5.6, 263,135 and 312,256 tokens). C-probe holds C's patch and its readouts.

## Rounds

- **Round 1** (tokens so far: A 196,397; B 286,290; C 339,000). Each was shown the other two first reports; C also ran B's counterexample, on main and with the fold unjoined: two tables, 40 orders against 80, either way (`C-probe/b4.log`, `u4.log`). What moved: A and C, from "join once, at the end" to "the kernel reads dividers from regions" (B's first report). B, from that to a mixture: join once, carry each lost region's cells, and read regions only at a contact that a third member covered.
- **Round 2**: each shown the other two round-1 answers.
  Tokens as the harness reported them after it: A 218,532; B 342,797; C 152,734 (lower than after round 1: its context had been compacted). Nobody moved. A and C hold regions everywhere; B holds the mixture, and says that two probes would settle it for B. All three say that regions everywhere changes no ratified clause and that the mixture would.
- **Probe**: C builds regions everywhere on plane carriers only, against the pinned shapes, the counterexample and B's two poses. What counts as a pass was fixed before the build.
  It fails: one right table in every order on shapes 1 to 4, and in shape 5 (tops 0.3ε apart, a wall at 1° or 0.3°) a divider dropped in silence in 30 or 50 of 120 orders. Report, patch and scripts in `probe-r/`; its full logs are not kept. C then dropped R, for borders by the fold's cells and links by region. C's tokens after it: 324,850.
- **Probe of that combination**, with and without the late join: C, on the same shapes and by the same rule.
  Report and patch in `probe-m/`. The reading of dividers is right in every order on every shape. The late join is not: the finished body keeps a vertex count that depends on member order at a pinch, and 24 rows go red. Without it one row fails (`beside`, 2 orders of 6). C's tokens after it, its context compacted again: 207,226.
- **Round 3**: A and B shown both probes and the other round-2 answers. C, beside them, measures a repair of `beside` on the joined fold ("N").
  Answers in `round3/`. A withdraws R and B withdraws the late join; both recommend N, as C does. Tokens: A 244,009, B 109,130.
  Open between them: whether the joined edge's extent is recorded as a point (A) or left as a mark that the split sorts (B), and which sentence needs Ev (A: NS1; B: N2's "It never reads the fold"). C's measurement of N is running, with a shape meant to break the links (shape 6).
- **C's probe of N**: report and patch in `probe-n/`. Shapes 1 to 5 are right in every order, and the extent holds where it was attacked (in band it was never exercised). A sixth shape breaks N as it breaks main, on upright walls and level tops: a member that arrives after the region was lost never shares a step with it, and the border is missing in 40 of 120 orders. "N+" (extent confirmed at every ancestor) also cures the silhouette's fourth order.
- **Round 4**: A and B on what to build first, and on a border whose piece arrives after the loss.
  Answers in `round4/`. Both: N+ is unit 1, with every boundary stretch of a discard recorded, dead ones included; a border whose piece arrives late is read through member edges that lie along one another (the "rim rule"), as unit 2; the page's sentence goes to Ev now. B counts shape 6 as wrong in 220 of 320 orders and not 130, since the commonest table is the wrong one. Tokens: A 257,900, B 195,957; C after its N probe 325,851. Rounds end: all three agree.
- **C's probe of the rim rule** on shape 6 is running; it recounts first.
  Report and patch in `probe-rim/`. B's counts are right (N+ wrong in 220 of 320 upright orders; `probe-n/report-n.md` corrected). The rule as worded cures nothing, since the edges at the border are section edges with no record of the rim they were laid along. Widened to any member's rim, it is right in every upright order, and refuses in some orders where an offset is in band. C recommends a kernel record in its place: which operand edge a section edge was laid along.
- **Ev approved the N2 sentence** on PR 10768, 2026-12-24.
