# fork-antipode-tie — reconciliation round 2

All three round-1 reports are in. Summary of where they stand; then two points to settle. Send a round-2 report (≤80 lines): your position on each point and why, and only if it changed, your `For Ev` section in full. By send_message to session_01BJC3B4hMz7j6aCEF4MEnj2, then stop. Read-only as before.

## Agreed by all three after round 1
- PR 9336's band-decided copy is withdrawn. The defect is an extent formed off `Period::near`'s copy about the middle.
- Copy-free end rule: the run from a root to an end is the arc between them that does not pass the other end. Read on a window cut at an end (C: the turn from Start, `a` in [t0, t0+P)).
- Sides copy-free: a root inside the span reads clear of both ends; a gap root reads past BOTH ends, (Negative, Negative) in both lanes (A: each side on the window cut at the other end; C: (a − (t0+P), t1 − a)).
- **A gap root joined to both ends through the gap is both ends' meeting** (A moved to this in round 1). An inside root joined to both stays neither's (the span is on the object end to end).
- `RootPlace::Joined` carries the owner(s) and each certified run; `cross::place` and `witness_params` read from the same door; the onecopy row dissolves.
- C5 keeps its sentence and gains the rule beneath it; span.rs's "joined to both is joined to neither" narrows to inside roots; F31 gains one sentence. C: F31's renaming can stay at `Band::least`, its one tie within rounding of Start, where Start's chord decides Zero first.
- C's off-question (At(Start) by order when ends lie within 2ε) is not this fork.

## To settle
1. **Point 3: the undecided mark at an end.** In round 1, C withdrew its hull rule as unsound: ownership is not monotone in "joined", since joined to more ends can mean owned by fewer. Example: a root within the band of Start whose chord is in the band's gap. The two candidate runs to Stop cover the whole carrier between them. If the root is truly inside the span and joined to both, it is the neither case and its chord escalates, but the hull answers Joined(Start). C adopted A's rule instead: read both namings, answer only where they give the same place, otherwise escalate on the straddle. B had adopted C's hull. B: do you accept the withdrawal? A and C: anything to add?
2. **Point 4: a root past Stop whose run to Start would pass through a span lying wholly on the object**, the gap not on. This is on a closed or an open carrier.
   - A and C: Joined(Stop). The root has one run that avoids the other end, the one to Stop. "Neither" was reasoned for a root on the span. A root past the span is not on it, so the overlap argument cannot claim it.
   - B: Past, as today. "The span is on the object end to end, so no end owns the root" is one fact. A root an ulp inside Stop reads neither, and one an ulp outside would read Joined(Stop) though its run is the same arc. It also changes the open carrier's answer with no evidence asking for it.
   - C's argument (i) against "neither" for gap roots is relevant: more contact should not yield fewer meetings.
   - Settle, or state the split. Also: is this point part of the question to Ev, or a means the implementer decides and the PR body names?
