# Fix pass: the blend's reach reads its cells on the value channel (PR 10894)

The review of `6e67de5c895`: APPROVE-WITH-FIXES. **No verdict, margin or built body moved in 116 cases at each of five scalars**, and the reach is three to five times faster at a dual. Whole: `briefs/reports/review-pr-10894.md`. Rows and a gate change: `scalar/review-reach-on-values` @ `315c9281858`.

1. **The red gate** (`escalation-question-marks`): your patch.
2. **`read_cells` is the blend's seam, spelled another way, and carries its marker** (finding 2). It decides at `T` and brackets at `T::Value` in one function, which is what the `Bounds` scope rule asks a marker of. Take the review's marker and its five lines in `bounds-allowlist.sh`, and plant the shape in the gate's self-test. The sentence on `Bounds::on_value` that such a clause "is no seam of its own and carries no marker" goes: it exempts later code from a rule that is not ours to loosen. What stays is what the door is for and that whoever calls it holds `Bounds`. The second shape (the impl's header holds `Decide`, the method's clause the bracket) is either read by the gate as cheaply, or named in its comment as a place it cannot see. So nothing here goes to Ev, and the body says so: the readings are those of the M5 PR 12 seam. If the ledger's entry counts files, `reach.rs` joins the count.
3. **The P2 row** (finding 3): the "Parallel axes" bullet describes no case that exists. In its place, what may be real: the closed form divides by `|a × b|²`, so say what it does near parallel, or that nobody has measured it.
4. **The rows** (finding 4): take the review's two (seven endings; the tangent of a fillet that consumed a slot) into `sweep`'s suite, beside yours or in place of it. Their doc says that they pin the guarantee and were green before, and that what holds the change is the type of `Cell::new` and the `from-computed-sites` gate.
5. **`Consumed`'s `depth`** (finding 6): if nobody reads it after the verdict, it does not leave: then what comes back is the selection that DL5.3 asks for, by its type. A few lines, or say on the type why it stays.
6. **Docs** (findings 5 and 7; style): `box_corner`'s doc knows of `leads_to_floor`'s cells, which cover nothing and pick only the refusal's name; `CellAt` says why it is a parameter, or goes; the module's header names the split.
7. **The memory at `Sym`** (finding 9; not yours): a wholly inside void peaks at 8 GB in one refusal, on main too. Look whether a row has it (`git grep -il gigabyte work/`); if none does, file one (`--program sym`, P2, with the review's two cases).

**Left:** the two `UnderTheTier` wrappers (Q1), the hand-written projections, `sheets`. The P1 row that waits on the P2 one (finding 8): both are one lane's now, in that order; say so in a line on the P1.

Main is to be merged in before the last push. PR 10875 lands first if its fix pass is done; the gates' step list then keeps both sides' lines.
