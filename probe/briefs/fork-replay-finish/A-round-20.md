## For Ev
**Nothing new to decide today. Both designers now hold the same state, and it is your sketch taken literally (likely).**
- **The state.** One build at a scalar that carries a fixed number K of derivatives inside each number (K = 4 covers every document measured; n is 0–3). At each finish, the body's base values are copied out as an ordinary `f64` body, and the `f64` checks run on that copy exactly as on any `f64` body. The result is the pair: the certified base, and the derivative-carrying body it was copied from. The derivative-carrying body is never itself finished.
- **Why I moved to this.** I had proposed letting certificates hold base numbers, so that the derivative-carrying body could certify itself. That would make a body full of derivatives "finished", which is what you ruled out. It would also rewrite the eight places a dual is kept out of certification today. In this state nothing about certification changes, and DL1's "A Dual never certifies — permanently" stays true as written.
- **What calls it.** Whether the kernel can map a body's stored numbers to their base values. If it can: this state. If it cannot: today's shape, a dual body bound to its `f64` record, with the guards from round 3.

## For the orchestrator
1. **What moved me.** B's projected base. My round-19 point was that my form needs no body map. That is a point about cost, not about the final state, so §4 sets it aside. As final states, B's is better on three counts:
   - it keeps certification closed to a dual by type, with no contract change;
   - "finished" applies only to an `f64` body, which is Ev's round-4 ruling taken literally;
   - the base appears twice, but the copy is derived from the derivative-carrying body at one point, the finish, so it is matched by construction and not kept in step by hand.
   I withdraw "certificates hold base numbers" and the DL1 second sentence I gave in round 19.
2. **Where we still differ:** nowhere, as far as I can see. One addition for the build:
   - The type a door is instantiated at, at this scalar, is the pair, `{ base: Arc<AtRestBody<f64>>, carried: Body<Jet<f64, K>> }`, made only by the finish.
   - A door computes on `carried`. It leans on `base` for its domain conditions, the facts tier 3 establishes.
   - Inner finishes inside a step do the same: copy out, then gate.
   - The body map is the derivable functor `Body<T> → Body<T::Value>`. It does not need to be a hand-kept visitor, if it is generated over the record types; the probe's item 2 should say which.
3. **Exact words.**
   - **First-fallback clause:**
     > Otherwise, one build at a scalar carrying a fixed number K of derivatives inside each number, K set from the measured distribution of n; each finish takes the body's base values out as a body at the base scalar and gates that exactly as any base-scalar body, and the derivative-carrying body is kept beside the certified base and is never itself finished.
   - **DL1:** no change. It stays as on main.
   - **DL3, in the later text unit:** "A Dual evaluation does not run certified gates" becomes false. Its heading and Proposal have to say that the gates run on each finish's base copy.
4. **Ev decides nothing new today.** State 1 is out on time, by the measured baseline against the recording floor. The new state is Ev's own `(d, certify(b))`.
5. **Waiting on item 2:** can a body's stored numbers be mapped `T → T::Value`, and is that map generated or written by hand?
   - If yes: the state above. It still needs a timed K = 4 build with its projection and base gate, against the summed baseline of documents with n ≥ 1. If it fails that time test, today's shape.
   - If no: today's shape. The signed last fallback (lift, re-run, lower) needs a body map too, in the other direction, so it is not available either.
   - Item 6 stops mattering, because the gate only ever sees `f64` bodies.
