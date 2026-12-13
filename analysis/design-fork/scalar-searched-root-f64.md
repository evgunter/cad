# Design fork: where a searched crossing's root stands at f64 when the root is ill-conditioned

- Raised by PR 9147's review pair (one review's F1 MAJOR against the other's claim 2). The fork is the orchestrator's call to weigh: two readings of ratified text, and work on another program's ground (ONEROUND, open `[ev]` 9001).
- Protocol: `5b24fb5b1`.
- Drawn 2026-12-13T10:19:22Z, two `/dev/urandom` bytes: **56, 54**.
  - First byte 56 (below 86) → three designers.
  - Second byte 54, mod 3 = 0 → Fable is **A**; the two Opus designers are **B** and **C**.
- Brief: `briefs/designer-a-searched-roots-place-at-f64.md` @ `1c830134f` on `scalar/briefs`, the same for all three, the problem only.
- Dispatched as local subagents of the orchestrator, concurrently; served models are read from each agent's result when it reports.

## First reports (recorded before any reconciliation)

- **A**, delivered about 10:24Z (about 3 min after dispatch), `round-1/A.md`. Served model: Fable 5.2 by its definition (a local subagent). 132,894 tokens, 16 tool uses, 175 s.
  - Answer: a crossing too shallow to place is the tangent pose, decided before the search closes. Its band reaches to the run's rounding reach on the lever `L / sine`, with `L` the size of the numbers the residual is formed from. Past that decision the adjacent-float bracket is the root, read as a real number, and readers and the door stay as 9147 has them. The composite should be an instance of 9001's root step, not a second design. Defensible alternative: the f64 search proves its bracket at Interval (DL5.2 literally). Rejected: 9147 as is with DL5.2 re-worded; restoring a band ÷ sine reach.
  - One line of argument: bisecting to a sign change divides by the sine, and `[simple.conditioned]`'s "treated as real numbers" is conditional on the pose being decided first. The measured rows separate exactly at the rounding reach.
  - Confidence: likely. Rejected the framing: yes (the fault is one level down, in a pose never decided, not in what the crossing states). Ratified text: yes, add a sentence to "Float rounding" (a search divides by the slope at its root), and DL5.2's wording at f64.
  - On sequencing: hold 9147 until the pose decision precedes `walk::closed`; put the class question on 9001 rather than a parallel fork; share the plumbing with ONEROUND's parked row.
- **B**, delivered about 10:41Z (about 20 min after dispatch), `round-1/B.md`. Served model: Opus 5.5 by its definition (a local subagent). 269,410 tokens, 50 tool uses, 957 s.
  - Answer: the rounding-reach pose decides every crossing's root, searched or closed form, generically. Steep: PR 9147 as it stands. Shallow: lean (narrowly) towards placing the root with an honest bracket whose ends are residual signs decided at the band (past Kε), about 2Kε/sin long, as its reach, with nothing charged. The alternative is to refuse as a near-tangency (its window over that bracket). Rejected: a rounding/sin reach (a charge); 9147 plus the P3 wording.
  - One line of argument: the residual is well-conditioned but its zero is not; every measured miss is 0.46–0.89 × u·L/sin, and R separates the two reviews' figures.
  - Confidence: likely (A over B: narrowly). Rejected the framing: yes ("searched" is not the class; closed-form roots carry the same error). Ratified text: yes, "Float rounding" (name a root over its sine as a case of "well-conditioned"), and DL5.2's clarification at f64. The P3 row is replaced.
  - On sequencing: not only sequencing; 9147 lands together with the pose. Build one root step with ONEROUND.
- **C**, delivered about 10:41Z (about 20 min after dispatch), `round-1/C.md`. Served model: Opus 5.5 by its definition (a local subagent). 288,293 tokens, 58 tool uses, 975 s.
  - Answer: decide the pose; within R, the PR's bracket. Past R, prove the bracket's ends at `Interval` (widened from the f64 bracket until opposite sides are proved) and store the f64 candidate with that bracket as its reach; a closed form past R likewise. The alternative is to refuse past R. Rejected: the PR plus P3 wording; `Interval` for every crossing with no pose.
  - One line of argument: `[simple.conditioned]` is "pose, then real numbers"; the miss is about 0.3 × lever/R bands; readers already carry a reach, so refusing throws answers away.
  - Confidence: likely. Rejected the framing: partly (the class is every crossing that places a root). Ratified text: yes, one sentence in "Float rounding" (the shallow side proves its enclosure at `Interval` where readers carry a reach), and a DL5.2 clause.
  - On sequencing: the pose is ratified and needs no question; 9147 may merge with the pose added; the shallow interim (main's reach or refuse) is sequencing. Flags PR 9160 (CONIC) computing R off a band against ONEROUND's ruling.
- **Agreement on the final state: partial.**
  - All three hold that the rounding-reach pose decides a crossing's root before its bracket is read as real numbers, by ratified "Float rounding". The steep side is PR 9147's bracket as built.
  - All three hold that PR 9147 must not merge without the pose (not only sequencing), that the plumbing is ONEROUND's ruled hand-down of R from where a `Tol` is held, shared with its parked row, and that the P3 wording row is replaced.
  - They split three ways on the shallow side: A refuses as the tangent pose (B's and C's alternative); B places with a bracket decided at the band; C places with a bracket proved at `Interval` (A's defensible alternative). B and C each propose a new "Float rounding" sentence; A proposes a clarifying one.

## Round 2

- Dispatched about 10:48Z to all three, the same message but for which file is "yours": `briefs/fork-f64-root/round-2.md` @ `fb3e28dfb` on `scalar/briefs`, with the three first reports beside it (labels only). Each agent is resumed with its own context (SendMessage). Asked:
  - what moved, on the shallow side: B's band-decided signs on a long residual chain; C's `Interval` inside an f64 run; and what A's refusal refuses that main answers;
  - one lever `L`, from where the residual's numbers are formed;
  - what 9147 lands with in the meantime, and whether that is sequencing;
  - the plumbing, and CONIC 9160's band-derived R;
  - what is Ev's to rule.
- About 10:52Z, one identical fact to all three (`briefs/fork-f64-root/round-2-fact.md` @ `21bf9b0a1`). ONEROUND's ruled threading of the run's `Tol` into `curve_face::cross` is half-built on `oneround/conic-distance-walk-wip` (last commit 2026-12-12T01:28Z, topo not building), behind Ev's unanswered `[ev]` 9001. It also lists ONEROUND's other open `[ev]` PRs on "Float rounding" (8299, 9022, 8315) and U5 (9005). Each designer is asked what that does to the interim for 9147 and to whether SCALAR builds the threading.
- **A** replied first, about 10:55Z, `round-2/A.md`, with the fact folded in. **Moved**: from refusing to placing the shallow root with a bracket whose ends read past the band on opposite sides (B's), with two conditions. First, a chain-count factor: the residual's chain is not short, so the test reads (chain units ÷ 16) × L. Second, a third tier: L itself past R refuses as a kernel limit. Adopted C's lever: control-point hull norm plus the surface datum's norm plus the radii, read from above. On sequencing: 9147 lands with the pose read against the **session box** in place of R (a constant, a lower bound on R for every admitted run, and no threading), with the band bracket on the shallow side. SCALAR does not build the threading; ONEROUND is asked to cut it out of its WIP. Ev's part: one "Float rounding" sentence (pose plus band bracket), optionally "or proved at `Interval`" (shared with 9001), and a DL5.2 clause. It expects agreement except on whether `Interval` may be read there.
