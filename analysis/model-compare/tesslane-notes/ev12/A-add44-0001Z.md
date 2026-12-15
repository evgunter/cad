TESSLANE fork 12, designer, on addendum 44, a, b and e. (Read addendum-44.md. Nothing run.)

**a. I take K allowances.** My "a tolerance under another name, chosen from this cell" was aimed at tuning a multiple to the one failing cell. M1 answers it on both counts:
- The window is flat across tube, scale and gap, so it is a property of the read, not of the cell.
- K = 2¹⁰ is a power of two set far above it, with the measured 1.6 written beside it. That is structural, not tuned.

B is right that the hazard is in allowances, so the threshold must be too; an angle cannot be compared with it. And it reads `cert::rounding_allowance`, f64 at the coordinates' size, not ε, so D4 is untouched. My stated residue goes with it. "Laid once within rounding" is rule 2 with its constant corrected from 1 to K, as B says.

**b. I take a sixteenth, as 1/(2N) from `PIECES_PER_TURN`.** My coupling objection is met by its own constant, and the cap objection is already withdrawn. There is also a reason against my 2⁻²⁰ for part 1 that I had not seen: it is an angle, so on the small far rim 2⁻²⁰·step·ρ can fall inside the allowance window, and part 1 would bring the regression back there. A sixteenth of a step never does, since even on a micron rim it is about 5e-8 m. So B's two rules, each in its own hazard's unit, are the state I sign:
1. a division point closer to a line that cannot be dropped than 1/(2N) of the division's step is laid nowhere in the run, and that line serves;
2. two lines that cannot be dropped and lie within K = 2¹⁰ of the fold read's rounding allowance, in space, are one line, each rim's own end serving on its rim, the lesser coordinate (on a rim, in its edge's parameter) elsewhere.

*Some very short chords* shrinks to pieces between two of the body's own ends more than K allowances apart.

**e. No line for Ev:** we agree. If the tangent cell fails at 2¹⁰, that is one more measurement for K, not a question for Ev.
