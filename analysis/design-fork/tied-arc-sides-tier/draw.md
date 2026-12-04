# Design fork: which tier reads tied arcs' sides (PR 8189)

- Dispatched 2026-12-04 ~17:00Z. Protocol: ddd201f411 (the last commit on main touching `docs/DESIGN-FORK-PROTOCOL.md`).
- Bytes: 212, 235.
  - First byte 212 ≥ 86: two designers.
  - Second byte 235 is odd: by the rule, Fable is A.
- **Deviation (Ev, 2026-12-04: "fable usage is out, so run everything on opus"):** both designers are Opus 5.5. A = Opus 5.5 (in Fable's slot), B = Opus 5.5.
- Brief: `briefs/design-tied-arc-sides-tier.md` on `embedcorner/briefs`.

## First reports

**A** (`embedcorner/design-tied-arc-sides-tier-a` @ cccfd7b008, about 17:07Z).
- **Answer.** C: neither tier. Tier 3 reads no sides. A coincident tie, lines and arcs alike, is handed to the finish gate as a found meeting. The gate refuses it if it is unrecorded, and reads the sides of every confirmed edge–edge overlap.
- **Argument.** The gate (`confirm_only` → `confirm_edge_edge`) never reads sides. A probe shows `finish` returning `Ok(Tier3Prime)` on a recorded wrong-side line pair at 5 poses. "Which tier reads tied arcs" is a symptom of D1 having no home at the gate.
- **Confidence.** Likely.
- **Rejected the framing:** yes, partly. It says the doors that stop at tier 3 mostly finish through the gate, and that the gate has a band.
- **Proposed changing ratified text:** no. The 4795 sentence stays, and the code catches up with it.
- **Cost named.** The keel refuses `UnrecordedContact` until `split` records its lips.
- **Commit trailer.** The first commit, 20ce097deb, carries a trailer naming the model. The branch is never merged.
