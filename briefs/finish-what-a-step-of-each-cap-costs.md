# Finish the measurement: what a step of each cap costs

Branch `scalar/what-a-step-costs` at `08b22be55af`, which never merges. The brief is
`what-a-step-of-each-cap-costs.md`; what was done and what is left is in `stepcost/README.md` on that
branch ("What is left of the brief"). Read PR 11000's comments, Ev's above all.

Ev asks whether a cap can correspond to time, at least to an order of magnitude. The
first numbers say yes within a kind of body, and not across kinds, since a step hides work that
nothing counts and part of each search runs under no cap. Next, in this order:

1. The three searches again on this machine, which is quiet: one run at a time, since a
   second load spoils a timing. Do the first numbers hold?
2. A finer unit, counted at the leaves: does one stay within ten times from the 10th to the 90th
   percentile across all kinds and searches? What does counting it cost?
3. The other caps.
4. The searches that run under no cap (the volume's first reading, `rederive`): confirm each, with its
   `file:symbol`, the body and the seconds. `[failure]` in `docs/DESIGN.md` says that every search is
   bounded or says so. Report them; the orchestrator files them.

Facts and not a design. Send the orchestrator ten lines after 1 and 2, then go on. **Post nothing on
PR 11000**: the orchestrator answers Ev there.
