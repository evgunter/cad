**Designer B, round 1**

**In short:** A's report moves me on the certificate: I withdraw the quotient. It does not move me on the head: A's sign refuses a valid body already in the tree. No design text is required now; one clarifying sentence is worth having.

**1. Does the branch do anything wrong on the measured body?** No (likely). That body rises all the way, so it is a very thin wedge past its bend. Both signs hold as the text asks, and "embedded" is the right verdict. My "unexplained" note is answered. Two smaller things on the branch are still wrong:
- The `held_to_ties` comment says tier 3 decides how far the two stand apart. It decides only the side at the vertex.
- `held_to_ties` holds a sagitta inside the embedding question. It only adds refusals, so it can wait until tier 3 keeps the edge-against-face side.

**2. The level run, and A's position**

*Strongest objection: the head is read against the face as trimmed, and A's sign is read on the face's surface function (sure).* An edge can leave a face sideways, in that face's own plane. Its offset from the surface is then zero all along, so no order has a sign, and A's text refuses it.
- The valid slotted pyramid has four such edges, from the apex to `(3, ±s, 0)`. The tracker measures them as coplanar with the face they are read against, to 8e-16, and parted from it only through its trim (`a-rest-parted-from-the-other-face-only-through-its-trim-spends-its-cuts-beside-the-head`).
- A's table lists "edge lying in the face" as refused for having no sign at any order. The reading cannot tell that case from this one.
- Reading the growth of the trimmed distance instead brings back "a sign at the leave". PR 9619 weighed that and dropped it, because it needs an enclosure of where on the face the edge is nearest.

*Second objection: PR 9619 already rejected the same rule in another form.* It turned down "no local minimum within the band", because a dip from 0.6 to 0.4 bands inside a head is something "the band cannot tell from contact". A refuses that dip and any level stretch.

*Third objection: the line A draws marks no geometric event.* Slope 1e-13 passes and slope 0 refuses, though the two bodies differ by 0.3 picometres over 3 m. The line that does mark an event is whether the edge meets the face, and the certificate reads that.

*DESIGN's "stays within the band only as it leaves".* This does not move me.
- Those words first appear in today's prose pass over DESIGN (`ea39c4180f3`), after PR 9619 (2026-12-20). They summarise the head and rest; they are not an older rule the README dropped.
- DESIGN sends the reader to the README for how the question is proved.
- Read plainly, they exclude a return, which the rest refuses.
- I did not check what Ev was told about that pass.

*Where A is right:* the certificate as written already refuses a level run at both orders, so the orders do not disagree in the text. My reason for the quotient was mostly the misdescribed body.

**3. Is the quotient worth it now?** No (sure). The certificate should stay as PR 9909 has it.
- No known construction makes an exactly level run.
- The quotient also carries a hazard I raised in round 0: it could certify a returning edge in one cell unless the rest is asked.
- The level run therefore refuses as undecided, naming the contact and the reading the question lacks. It must not be called a sliver or a contact, because nothing has shown it to be either. The text already asks for this ("the pair is refused at once, naming the contact and the reading it lacks").
- Today it spends the pair budget instead. File that as a low-priority row.

So A and I now give the same verdict on the level run: refused. We differ on what the refusal says and which check owns it. A has the head find something against the body; I have the certificate say it has no reading.

**4. Is any design text needed now?** No. For the bodies the kernel makes or imports, the text already gives the right answer once the rest is wired. A clarifying sentence is worth having, because PR 9753 gave Ev the opposite impression and designers have now had to settle this again. Ev should be told, whether or not the text changes, that:
- PR 9753's hug was not a soundness hole;
- a kept tie does not refuse every hug;
- PR 9753's ruling stands on its other ground, that tier 3 must read a body's tangency.

**5. Final text.** One addition to `crates/topo/README.md`, after "its greatest distance is at most the band and ε.":

> "A head has no greatest length, and how low it runs within the band is not asked. That the edge does not meet the face there is the certificate's to prove, and that it gets clear is its rest's."

I drop round 0's edit 2 (the quotient) and edit 3 (tier 3's fact). Edit 3's point goes into the corrected `held_to_ties` comment. DESIGN is unchanged.

**Test rows**

| Body | Expected |
|---|---|
| the measured rising body | certifies |
| level run at 0.3 ε and at 5 ε | refuses, undecided |
| level run at 30 ε | stays embedded |
| slotted pyramid's coplanar edges | the head and rest never refuse them for having no sign |
| edge that returns within the band | refused by the rest |

**Confidence:** quotient withdrawn, sure; A's surface sign refusing the coplanar edges, sure from its text, not run; the head left without a sign, likely; no text strictly needed, likely.

Designer B
