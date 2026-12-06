## For Ev

**We agree on the state (derivatives inside each number, one build, the gates certify the base) and differ on one thing you can decide today: does certifying code stay closed to numbers that carry derivatives, or is it opened to them and told to read the base only?** A number's *base* is the number with its derivatives removed.

- **Closed (I hold this, likely).** The finish copies the body's base values out as an ordinary `f64` body and runs the existing gate on that. Certifying code never sees a derivative-carrying number, by type, exactly as today. The result is your `(d, certify(b))` literally: a certified `f64` body, with the derivative-carrying body kept beside it and never called finished. "A Dual never certifies — permanently" stays true as written. Cost in the final state: the base values exist twice (equal by copying), and the kernel needs a way to map a body's stored numbers to its base scalar.
- **Opened (the other designer).** Certifying code runs at the derivative-carrying scalar; each place that makes a certificate strips the derivative first, and certificates hold base numbers. Nothing is stored twice and no body map is needed. Cost in the final state: the rule "no dual enters certification" becomes "a dual may enter; it certifies its base", held at each certifying site, and the finished body is again a body of derivative-carrying numbers, which you ruled should not be called finished.
- Why closed: you have said three times that it should not type-check for a dual to reach certification. Closed keeps that true. Opened rewrites it.

## For the orchestrator

**1. What moved me; what is answered.**
- Taken from the other report: sum the time test only over documents with n ≥ 1; use the measured 0.47; state 1 is out on time, not on listing or type (at n ≤ 3 its rows fit without a listing); the next number needed is a measured 4-slot build.
- Their report answers "is the certifying bound a wall": no, it is a contract Ev can change. It does not answer my point that there is a form needing no change to it.

**2. The difference, as final states.**
- *Can the bad state be made unrepresentable?* Closed: yes, as today; `Certifies` and `CertifiedEnclosure` keep `Value = Self`, and all eight denials stand. Opened: only if every certifying function takes base-typed geometry, which means projecting curves, surfaces, edge records and pcurve rows where they are read. That is the body map again, used piecemeal. If instead the gate's arithmetic runs at the carrying scalar and strips at the mint, derivatives are computed through certification arithmetic and the exclusion is a convention at each site.
- *Ownership.* Closed: certification knows nothing of derivatives. Opened: every certify half knows to strip.
- *What the finished type says.* Closed: a real `AtRestBody<f64>`, usable by every `f64`-only consumer (mesh, export, display) with no further step. Opened: a finished body at the carrying scalar, which those consumers cannot take without the map anyway.
- *Stored twice.* Closed stores the base twice; opened once. This is the one criterion on which opened is ahead.
- *DL5.3* (certification interiors closed to a dual by type; Ev approved it whole on PR 7155) stands under closed and is reworded under opened.

**3. Words.**
- First-fallback clause: "Otherwise a fixed count K of derivatives inside each number. At such a scalar the finish takes the body's base values out as a body at the base scalar and gates that body as any other. What is kept is the certified base body with the derivative-carrying body beside it, which is never itself finished. It stands if a body's stored numbers can be mapped to its base scalar, and if ⌈n/K⌉ such builds take no longer, summed over the documents with n ≥ 1, than one plain `f64` record plus n dual runs each."
- DL1: no change under closed. If Ev rules opened, the other designer's two sentences are the right ones and I would sign them.

**4. What Ev decides today:** closed or opened, as above. It does not wait on the probe: it is a ruling on whether "no dual enters certification" stays a fact of the types.

**5. What still waits on the probe.**
- *Can a body's stored numbers be mapped to its base scalar, and what does building that take?* (item 2, in the direction `T → T::Value` only.) Yes: closed is buildable. No, or only by touching every stored record's private fields with no single home: opened becomes the only buildable form of this state, and Ev should be told that when ruling.
- *A measured build at four derivative slots.* Under the time test: this state stands. Over it: today's arrangement stands (a dual body between steps, bound to its record, with round 3's guards), since the signed last fallback's lift needs the same body map.
- Items 3, 6 and 7 decide nothing under closed. Item 6 sizes the change under opened.
