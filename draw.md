# Design fork: what the admission floor owes a stored length past the rounding reach (PR 9580)

- protocol: `e4f7f90fbdb` (`git log -1 --format=%h origin/main -- docs/DESIGN-FORK-PROTOCOL.md`)
- `[ev]` PR: 9580 (the admission floor; the question goes on that PR)
- drawn 2026-12-19T12:17:26Z, two `/dev/urandom` bytes: **226** (≥ 86 → two designers), **124** (even → Opus is A, Fable is B)
- A: Opus 5.5. B: Fable 5.2.

## Round 1 (first reports)

- Dispatched concurrently 2026-12-19T12:18:31Z (A, `session_01EdpJs8Mh5Ps8UQnXKv1suj`) and 12:18:34Z (B, `session_01EdpJs8jjtbSjdJdQ7YipZY`). Briefs `briefs/reach-lengths-to-{A,B}.md` @ `c142aac9ec0`, identical but for the label; addendum 1 (the implementer's bare-residual measurement) to both at about 12:21Z, `briefs/reach-lengths-addendum-1.md` @ `89d842c3d55`.
- A's first report arrived 12:24:58Z, recorded verbatim in `round-1/A.md`. Not shown to B until B's report is in.
- B's first report arrived 12:26:13Z, recorded verbatim in `round-1/B.md`.
- **First reports, recorded before reconciliation:**
  - **A:** the final state re-mints every carrier whose far length is derived (plane or line origin, cone apex, circle/sphere/cylinder/torus centre) about a point of its piece; the door refusal is a backstop, and a reading that needs a far point as a point refuses at the reading under Re-posing's clause. The floor lands now with the refusal; holds follow class by class (planes and lines M, cones L–XL, the circle family XL). N1 and N3 at default ε are plausibly natural, so they go to Ev with this order. Likely. Framing rejected: y (one level down: stored values that should be derived; the brief's "every site bare" is false). Ratified text: y (Stored lengths turned principle-first; Re-posing's held-arc sentence widened to every derived far datum).
  - **B:** the floor lands with the approved bullet unchanged; N2 (plane, line and cylinder axis point) is re-anchored at the mint to the carrier's point nearest the box's centre; N1's cone is stored in STEP's form with the apex derived; N3 stays a refusal for good, typed, naming the ε that admits it. Nothing natural refuses at the default ε, so nothing needs Ev before landing. Likely. Framing rejected: y (in two classes the length is the anchor's, not the carrier's; "every site bare" is not the tree; the brief's default-ε N3 example lies inside the reach). Ratified text: n to land (a clarification of the exception's anchor proposed).
  - **Agreed:** the floor lands now with the refusal; N2 and N1 are re-formed (the anchor derived), not refused, in units after it; the charges still stand on the branch.
  - **Differ:** N3's final state (held about the arc, against refused for good); the anchor (a point of the piece, against the carrier's point nearest the box's centre); whether N1 and N3 at the default ε are natural (so whether Ev must be asked before landing); the ratified-text changes.
- Round 2 dispatched at about 12:29Z by message to both sessions: brief `briefs/reach-lengths-r2.md` @ `28d62597784`, each shown the other's first report whole (the branch's `round-1/`). Asked: N3's final state, the anchor, naturalness at the default ε and the landing order, and the ratified text.
- Both designers then folded addendum 1 into their first reports, sent before they read round 2: A's revised report at 12:26:46Z (`round-1/A-revised.md`; recommendation unchanged; premise 1 corrected, since the cone on-surface residuals are bare on main too), and B's inserted section at 12:27:03Z (`round-1/B-addendum.md`; unchanged). Both read "× floor" as the wrong yardstick (a reading at L is budgeted 32u·L; the band is what matters). Both reject landing the floor without asking stored points (cut B): A leans no, B says it loses for every class.
- A's round-2 report arrived 12:28:17Z, recorded verbatim in `round-2/A.md`. Moved: to B's anchor (the carrier's point nearest the box's centre); withdrew its principle-first rewrite; on naturalness to unsure, leaning not natural (its float32 case arises only for a computed or transformed profile); agreed the order (floor with the refusal naming the admitting ε, then N2, then the cone unit, then N3). Held, more weakly: N3 held about the arc, as a choice for Ev, landed last.
- A's note on B's addendum, 12:28:43Z (`round-2/A-note.md`): no answer changes; quote B's conservative 1.5 and 3 reaches to Ev.
- B's round-2 report arrived 12:29:33Z, recorded verbatim in `round-2/B.md`. Moved:
  - to A's N3 (held about the arc; a closed form through the centre refuses at that reading). Now agreed.
  - to A's round-1 anchor (a point of the piece, by `extent::anchored_at`, after reading `[geom-brep.face-anchored.datum]`);
  - to "natural at the default ε" (data precision: float32, 7–8 digits or an inch conversion puts walls 20–100 nm off, inside the window), so Ev must hear it before the door;
  - to A's round-1 principle-first bullet (a decision for Ev).
  - Order (unsure): the constant, ε_min and the family tests now with no door; the re-forms; then the door and the Stored-lengths bullet as the backstop.
- **After round 2:** agreed on N3 (held about the arc), on the re-forms of N2 and N1, and against cut B. The anchor, naturalness and the ratified text CROSSED (each took the other's round-1 position). The order differs: A lands the door now, B after the re-forms.
- Round 3 dispatched at about 12:33Z: brief `briefs/reach-lengths-r3.md` @ `15835a13e3c`, each shown the other's round-2 report. Asked to decide the crossed points on the final state: the anchor (with a decisive measurement), naturalness at the default ε, the order (door now or last), and whether 'holding is the rule' changes what Ev approved.
