## For Ev

Read `gv-C-round5.md` as my position, with this addendum and the round-6 and round-7 addenda. Where they differ, this one wins.

**Q1: (e1) is real, but neither side's rule is the answer to it. The answer is a third thing, and it belongs to this question (likely).**
- **Checked by reading, not run.**
  - `census::sweep_same_solid_tangent_lines` skips two faces of one solid when they wear one record (`x.surface == y.surface`).
  - It reads them when they are on two records, share no edge, have padded boxes that overlap, and are plane or cylinder kinds (`tangent_locus_kinds`).
  - An in-band reading escalates (`CensusEscalated`).
  - So a bore whose two segments are left on two records within ε is read there and can fail its own finish. DESIGN `[coincidence.booleans]` already forbids that result: "Its result holds no in-band pair".
- **This is a defect of the act, not of either kept rule.** Any act that retires a record for some of its faces leaves the rest in band of the kept record.
  - The preference avoids that only where one record is worn alone outside the set.
  - Where both records are worn elsewhere, the preference falls to written order and splits too. The same happens today, since PR 6511.
  - Planes are spared only because the sweep skips them.
- **The fix: when a record is retired, read every face that wears it against the candidate record, over that face.**
  - Faces that read Zero move with it.
  - Faces that read definite apart stay; they are then an honest second surface, not an in-band pair.
  - An undecided face rules the candidate out.
  - This keeps PR 6511's "moves only the faces it was read over", because every moved face is read.
- **On the bodies that separated the sides:**
  - The far-feet block still builds: the far foot reads apart and stays.
  - The peg before the split bore keeps the bore whole, with both segments moved onto the peg's record, in every order.
- **The preference then has nothing left to do, so: written order alone, plus this clause.**
  - In `[topo.one-record.token]`, the moved set becomes "each face of a retired record that reads Zero against the kept record", beside the edge closure.
  - In `[topo.one-record.kept]`, a candidate is "ruled out by an undecided reading of any face of a record it retires".
- **If you would rather take this as its own question,** the preference is the better interim guard, and I sign its variants for that case.
- **(e2) does not decide between the rules.** Your words on PR 5780 ("well it's arbitrary and here are a bunch of bad ways to choose … taking one carrier is simpler and fine") mandate neither rule. They favour the simpler one.

**T4b:** I sign the compact candidate, with the last sentence deleted.

## For the orchestrator

- **Not run.** I did not confirm that two near-coincident cylinder records escalate in `tangent_locus`; the proposed run (peg first, bore of two angular segments) is the check. The whole-record clause is my proposal this round. The other two have not weighed it, so it goes to Ev as a third option or as its own row.
