# Trace, then fix: a chart image's speed spelled beside its rate in geom_brep (P1, cost M)

Row: `work/embedchart/a-chart-images-rate-and-enclosure-are-each-spelled-twice-in-geom-brep-and-in-the-injectivity-certificate.md`. Read it whole. Item 3, `chord_join.rs`'s `v_var`, is HONEJOIN's row: leave it alone, apart from a log line for HONEJOIN if your change affects it.
Discipline: `briefs/trace-then-fix-common.md`. Report Step 1 before anything else.

## Step 1: trace on main

1. **Confirm the two spellings** against the code as it stands, with `file:line`:
   - `Pcurve::speed_bound` (`pcurve_cache/speed.rs`) next to `Pcurve::rate_box` (`pcurve_cache/rate.rs`);
   - `iso_arc_rate_box` next to `speed::iso_arc_rate`;
   - `general_speeds` refusing `RationalGeneral` where `net2_rate_box` reads it.
   List every caller of `speed_bound`, by crate, and which of them size mesh chord counts.
2. **Prototype `speed_bound` as `rate_box`'s magnitude over the span** and measure what moves:
   - the speed rows;
   - the mesh budget, through the `mesh budget meter + certificate falsifier` CI job and its local equivalent;
   - chord counts on the tour bodies.
   Is the new bound ever looser than today's, and by how much? Is it ever tighter? A tighter bound must still be sound: say why, form by form.
3. **Check what admitting `RationalGeneral`** (today `NoSpeedBound`) does downstream: which callers now get a bound where they refused before?
4. **Ownership:** check `git log` for which programs have touched `pcurve_cache/speed.rs` and `rate.rs` recently, and name them. If another program owns `speed_bound`'s semantics, say so before Step 2.

If the budget moves by more than noise, report the numbers and stop; I'll decide whether a budget change is acceptable. Otherwise propose Step 2: one spelling, `iso_arc_rate` deleted, rows pinned. Run a mutant that restores a separate spelling, to show the rows cannot tell.

Branch `embedchart/speed-rate-one-spelling`. Report Step 1 via send_message to "@parent" and wait for a go before Step 2. Do not merge.
