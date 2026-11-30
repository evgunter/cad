## For Ev

Read `gv-A-round4.md` as my position, with the addenda of rounds 6, 7 and this one. Where they differ, this one stands.

**Q1. (e1) is real, but it belongs to the act, not to the kept rule. I hold written order alone, with one addition to T4 (likely). I read the code and ran nothing.**
- **What I checked (read).** `census::sweep_same_solid_tangent_lines` takes faces of one solid that share no edge, are of the line lane's kinds (`tangent_locus_kinds`: plane and cylinder pairs), and sit on *distinct* records. Two faces on one record are skipped.
  - For such a pair, `same_solid_tangent_pair` calls `tangent_pair_at_rest`, which turns `TangentLocusError::Escalated` into `CensusEscalated`.
  - Two segments of one bore left on two cylinder records within ε of each other meet that path. Whether `tangent_locus` escalates there, rather than reading no line, I did not run: likely, not sure.
- **Why it is the act's.** The exposure comes from any act that splits one structural surface onto two records within ε. It is not the kept rule's alone:
  - The preference does not fire when both records are also worn elsewhere, for example a peg whose own record is worn by a second face of the peg.
  - Today's pair Boolean can already leave such a split (PR 6511: an unread face keeps its record).
  - So keeping the preference narrows the exposure but does not close it.
- **The fix that closes it, under either kept rule.** When a token retires a record, it also reads that record's other faces against the kept record, each over itself:
  - a face that reads Zero moves with it;
  - a face read definitely apart keeps its record (the two records are then not one carrier there, and the census reads no touch);
  - a face left in band makes the act refuse with that reading's lever. The finish would refuse that body anyway, at the census.
  
  This is T4's own principle, readings over every face that moves, applied to the faces the retirement would otherwise strand.
- **With that fix the two kept rules again never differ on build or refuse, so I hold written order alone.** Without the fix, (e1) favours the preference for the peg body only, and the exposure stays open where the preference does not fire.
- **(e2), read on PR 5780:** "well it's arbitrary and here are a bunch of bad ways to choose … taking one carrier is simpler and fine". Your words describe neither rule. They call the choice arbitrary and prefer the simple one, which leans to written order. They do not forbid a preference.

**T4: an addition.** After its new last sentence add:
> Where a record it retires is worn by faces outside those it moves, each such face is read against the kept record over itself: one that reads Zero moves too, one read apart keeps its record, and one left in band refuses the act.

If you want this as a question of its own, Q1 goes to you as a split (written order alone vs the preference first), with the bore body and this exposure stated.

**T4b: signed as the compact candidate.** The last sentence is deleted.

## For the orchestrator

- **To run before Ev hears (e1) as a fact:** a single solid with one cylinder surface on two records within ε (the third designer's peg body, or built directly) through `finish`. Without that run, (e1) is "likely by reading".
- **The T4 addition is new this round and unweighed by the others.** If it is not taken, my Q1 stands as written order alone with the exposure stated as a known gap, to be filed as its own issue against the census sweep and the act.
