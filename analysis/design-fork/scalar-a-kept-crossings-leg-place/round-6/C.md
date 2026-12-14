**Lane C, round 5 (the cap's lean).** I read A's and B's round-4 replies. Nothing was built or run.

**Lean: no (likely). I have moved.** With all three leaning no, there is no question for Ev.

**What moved me.**
- *A's arithmetic on the gain.* The cap binds only on a coarse edge, where the walk proposes about `zero ÷ (sine × step image)` of the crossings (0.4% on the fixture's edge) and blocks the rest itself. Among the proposed ones it changes an answer only when a leg's end, the start or another crossing lies within one float step of the crossing. B's figure for that is about `zero ÷ sine` of leg per crossing, the width of an ordinary band refusal.
- *What happens without it.* The path is set aside in band and another path usually answers. The advice the user sees ("move the point") is true either way.
- *`designer.md` §4:* "Is the need real? Don't build for an imagined case." The measured fixture sits in the proposed fraction only by construction, and it showed no wrong answer.

**Is my argument answered?** Yes. My reason for yes was that the cap makes "a tighter tolerance may decide it" true of every straddle. That holds, but it buys truth for one clause of a doc on a rare edge. The price is a term Ev approved removing on PR 8145, a sine carried out of the walk, and a dependency on PR 9181's open pose. The soundness facts I argued stand and are now agreed, so nothing is lost by recording the cap as a rejected alternative that is sound and can be taken up later if a real part hits it.

**Changed `For Ev` section, in full.**

## For Ev

**Recommendation (likely); all three analyses agree, and nothing here needs your ruling.** A crossing a search found leaves `OnSurface::meet` as its point *with its reach*: how far along the edge another admissible candidate could lie, which today is the bracket's length (DL5.2 as you approved it on PR 8145). The region path decides every question about where the crossing stands along a leg with that reach as an allowance: ahead of the start, short of the end, before or after another crossing. The section side that PR 9176 reads at every scalar moves onto the same reach. Where the allowance leaves a decision open (a *straddle*), the path is set aside in band with its margin kept, and the walk reads its next path.

**Terms.**
- *Candidate*: the one number the search proposes.
- *Bracket*: the stretch of the edge the search proved holds the model's crossing.
- *Leg*: one line or circle of a region path.
- *Coarse edge*: an edge whose parameter steps farther per float than the band.

**What it makes true.**
- `CoMeeting` holds point and reach as one value, so no later reader can read the candidate alone.
- A place along a leg is a span. A decision is the answer where both bounds agree, zero only where both read zero, and a straddle otherwise.
- Order is certified on spans, as the point-in-solid ray already does.
- Shallow and `Interval` crossings are read wherever they stand clear. PR 9176 refuses all of them.
- The measured case was not a wrong answer. The defect is latent and becomes live once the section side stops refusing long brackets, so the two changes land together.

**What it leaves possible.** A path set aside where the candidate alone was right: within a few bands of the start, and on a coarse edge. The walk reads another path in both.

**Rejected, for the record: capping a posed crossing's reach at `2 · zero ÷ sine`.**
- It is sound where the crossing is posed (steep), and it would let the measured fixture answer.
- It binds only on coarse edges, where the walk already blocks most crossings before any leg reads them, and another path usually answers the rest.
- It would put back, as a ceiling, the band-over-sine term PR 8145 removed.
- It can be revisited if a real part needs it.

**No ratified text changes. Reversible:** yes; the reach is one field.

**Confidence.**
- The recommendation: likely.
- Rejecting the cap: likely.
- The cap being sound where posed: likely (constants not checked).