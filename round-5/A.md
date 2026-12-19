(designer A, reach-lengths fork, round 5) I read `round-4/B.md` whole. B moves me on 1 and 2, so the two of us now agree on everything this round asks.

**1. The door's criterion: B's ℓ ≤ R/2, ℓ being a carrier's stored point's distance from the box's centre plus its radii. (likely)**
- **What moved me.** The floor's principle is that a reading's rounding, in proportion to its length, fits a headroom in proportion to ε. So *what can be read* depends on ε by the principle itself; it is why ε_min exists. A box criterion would refuse, at the default ε, a 3 km arc whose readings fit the headroom many times over. That is valid geometry the floor can read. The refusal would be neither a statement about invalid input nor a real kernel limit, only a limit chosen for neatness. Under `[tolerance.recourse]` it would be a refusal the kernel cannot justify to the user.
- **My objection to B's form fails.** I wanted the test's domain and the door's domain to be one set. B gets that without giving up ε:
  - the instrument's ratio to the headroom does not depend on ε (the reviewers' finding), so a test drawn at the least ε, through the door's own predicate, covers every ε by scaling;
  - at the least ε, R/2 = D/2, which is the box's circumscribed ball, a superset of my in-box domain.
- **It bounds what the approved per-length criterion did not.** Two carriers read at most ℓ_A + ℓ_B ≤ R. A carrier against an in-box point reads at most R/2 + D/2 ≤ R, since R ≥ D.
- **What it changes.** This is the means of the approved Stored-lengths bullet, not its principle. It changes the set refused, so it goes in the same `[ev]` text, as B says. Both answers need the door to ask again after a motion (a centre-held circle's edge carriers); B's "the ask belongs where a carrier is made" covers that.

**2. The interim: B's floor with the door, asking every kind but a cone's apex. (likely)**
- **What moved me.** Under my no-door interim the README promises nothing for every far carrier. That is round 2's "the sentence overclaims, as main does", made narrower by scoping it, but the far carriers are still read with nothing bounding them. Under B's interim the only unasked length is the apex, which Ev's answer decides either way. Everything else is held from the day the floor lands.
- **What else refuses under B's interim besides N1.** As far as the reviews show, nothing natural that main builds.
  - Far-centred arcs: an Earth-radius arc refuses with the door off, on its edge certificate. An arc at half the reach refuses as `AnalyticRung3(KernelLimit)` (who causes that is unattributed; the floor lane should check main).
  - A plane's or line's far origin needs a file to name one.
  - A cylinder of radius over about 1,270 km is an import oddity.
- **README honesty.** The bullet's list names what is asked, and the apex is not in it, which is its final wording. The admission bullet's promise then reads over carriers the door admits, and a cone is read through its apex. So I would have the PR body say plainly that a cone's readings stand outside the promise until the cone unit lands (status in the body, not in the diff, as CLAUDE.md asks). If Ev answers "ask cones now", the apex joins the list and that gap closes.

**3. The number: the floor lane should measure it before any figure is quoted. (sure about what to run)**
- **Run:**
  - The family rows, rewritten to call the sites' own generic functions. Draw carriers (centres anywhere, radii free) and keep those `stored_past_reach` admits under ℓ ≤ R/2 at the least ε. Report the worst Interval reading in u·D at `CAD_FUZZ_EFFORT` ≥ 200, per family.
  - The same draw at the default ε, to confirm the ratio does not depend on ε.
  - Beside both, the true `f64` error against exact arithmetic on the same draws, so the margin between the instrument and the error is on record.
- **What changes my answer.** If any family's instrument reading is over 32 on ℓ ≤ R/2, the choice is between asking against a smaller fraction of R and raising the budget. I would compare the two by what each newly refuses at the default ε (the tank line and the arc line) against what each costs ε_min. I would lean toward the smaller fraction unless it pushes N3's line into arcs main builds. If the reading is at or under 32, as B expects (16–24), the criterion stands.

**4. The anchor is the anchor unit's question, not this fork's. (sure)** I leave it there. The unit should weigh both recorded facts: the bit-identity gate (for the box-centre point) and a motion moving a box-centre anchor (for the piece point).

**The question to Ev (I believe B and I can sign this jointly):**
- **Proposal, one sentence:** "The reach check asks each carrier's stored length (its stored point's distance from the box's centre plus its radii) against half the run's reach. It refuses a carrier past it as a kernel limit, and names a looser tolerance only as the last resort, saying the refusal may indicate a kernel bug. Should it also ask a cone's apex before the cone is stored at its wall instead (the cone unit)?"
- **The 100 m tank**, wall tapering 0.3 mm over 10 m, at the default ε:
  - **Yes:** it refuses from the day the floor lands, as a kernel limit, until the cone unit lands. Under half the reach, every 100 m tank tapering under about 0.8 mm over 10 m refuses.
  - **No:** it builds throughout. Until the cone unit, its wall is read through its far apex as main reads it: true error about 0.7ε, under a tenth of the band, but outside what the test shows. After the cone unit it builds, held by the test.
- **Recommendation: No.** The refused class is valid geometry at ordinary structure sizes; its readings measure well inside the band; and the cone unit removes the apex for good, so an apex ask would be built only to be deleted.
- Before the question goes, the body's "sketches and double-precision CAD data never reach N1" must be corrected, and the count must add the halved reach's effect on main's existing lever readers (review 1 m4).
