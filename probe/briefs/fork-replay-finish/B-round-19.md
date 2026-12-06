## For Ev

**The facts rule out the table beside the body, and they show one of our conditions asked the wrong question. Asked rightly, your own sketch is the state: build once with derivatives inside each number, take the base values out as an ordinary `f64` body, and gate that.** (likely; it waits on one fact)

- *Ruled out: the table.* Today a sensitivity request costs one `f64` build plus n derivative runs, and a derivative run costs half an `f64` build, because it skips the gates (measured). Documents ask for at most 3 parameters (measured). That baseline is about 1.5× an `f64` build over the corpus. Writing down every operation costs at least 2.9× before anything is written (measured). It fails.
- *The wrong question:* "can a number that carries derivatives be certified?" By the kernel's types, a certifying number is one with nothing to strip from it. A number with derivatives inside could be declared so only by putting the derivatives inside what the gate certifies. That is the thing you ruled out.
- *The right question:* "can a body's base values be taken out as a body at the base scalar?" Then nothing certifies but `f64`: the build makes `(d, b)`, the finish copies `b` out and gates it exactly as any `f64` body, and the result is `(d, certify(b))`. No second run, nothing compared, and the base is the same numbers by copying, not by determinism.
- *What it needs:* one thing the kernel lacks today, a way to map every stored number of a body from one scalar to another. The probe found the same gap blocking every other state too.
- **DL1 then needs no change.** "A Dual never certifies — permanently" stays true as written.
- *What you decide now:* nothing new. The probe's remaining answer (can a body's numbers be mapped, and what building that takes) calls it.

## For the orchestrator

**1. Which state the facts call.**
- State 1 fails its time condition (computed from measured figures): baseline Σ(f64 + dual runs) = 2.47 + 1.16 = 3.63 s ≈ 1.47× `f64`; a taped build is ≥ 2.86× `f64` on the counter alone. Fill-as-you-go at n ≤ 3 still pays the wrapper (1.43×) plus a table write per operation; I do not expect it under 1.47× (assumed).
- By the letter of the signed rule, "no payload-carrying scalar can certify" sends it to the last fallback. I do not think that is the right reading: see 2.
- The last fallback as signed (lift, re-run, lower) is itself not buildable today: the probe did not build the lift for want of the same body map.

**2. What moved me: the condition was asked the wrong way.** I checked the probe's reading in the tree: `CertifiedEnclosure: Real<Value = Self>` and `Certifies: Decide<Value = Self>` (`real.rs`), with `Value` documented as "this scalar with its tangent removed" and `T: Real<Value = T>` as "a scalar that carries no tangent, which no dual meets". So:
- An *identity* beside the value may honestly have `Value = Self` (the doc says the same of `Sym`'s symbols: "an identity … not a tangent"). State 1's scalar could certify; it fails on time, not on type.
- *Derivatives* beside the value cannot. So the first fallback as we worded it ("a fixed count inside each number, that no gate reads", with the number itself certifying) is not expressible without the lie the probe names.
- The form that is expressible: the finish at such a scalar projects the body to its `Value` scalar and runs the base scalar's gate on that. Finished type: the certified base body together with the derivative-carrying body it was copied from. All eight places a dual is denied rights today stay as they are. This is the "Z" I raised in round 4. My objections to it are answered by the probe: Q5 says the gate re-derives every certificate from the `f64` bits, so a projected base gates like any `f64` body; the gate runs once per finish, as in an `f64` build; with K = 4 one build covers every document measured.
- Its time, estimated from measured parts: gate (55% of `f64`) + construction at one derivative (1.05× the other 45%) ≈ 1.0× `f64` at K = 1; more at K = 4, unmeasured. Against a baseline of 1.47× to 2.4×. It should pass.
- Inner finishes inside a step do the same (project, gate), so intermediates are gated as in an `f64` build; today's dual gates none of them.

**3. The time condition** still means what I meant, and it is harsher than I assumed: I had guessed a dual run at 1.5 to 2× `f64`; it is 0.47×. Anything that records per operation loses at the n the tree asks for. If every free variable were seeded (median 12.5, max 165), the picture changes; nothing on main does that.

**4. What my answer waits on:** item 2 of the list (can a value's numbers be mapped scalar to scalar; here only in the direction `T → T::Value`, which `without_tangent` and the existing value views already do for five families), and item 6 (certificate fields), which stops mattering if the gate runs on the projected base. Items 3 and 7 no longer decide anything.

- If the body map cannot be had: what stands is today's shape (a dual body between steps, bound to its record, with the guards from round 3), since every other state needs the map.
- The signed text's first-fallback wording would change to: "the finish takes the base values out as a body at the base scalar and gates that; the derivative-carrying body is kept beside the certified base and is never itself finished." I would put that to the other designer before Ev.
