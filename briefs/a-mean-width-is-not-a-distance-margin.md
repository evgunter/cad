# Unit: a sign metered as a mean width or thickness

Row: `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md` (P1, H). Common brief: `briefs/implementer-common.md`. Branch `scalar/a-mean-width-is-not-a-distance-margin` from `origin/main` as you find it.

**What is wrong.** DESIGN `[tolerance.margins]` and `[intrinsic.epsilon]`: what is held against ε is a distance at which a point is, or is not, within ε. A mean width `2·A/P` or a mean thickness `V/A` is no such distance, and Ev said so on 2026-10-16 (the row quotes it). The code still decides signs that way. DESIGN carries a *Not yet* for it, which goes when you are done.

**What decides each site.** The row states the two ways out: read the sign at a lever where the quotient is a point's displacement, or decide it by its certified sign alone. Which one fits depends on what the sign is *for* at that site: a loop's orientation, a region's side of its boundary, whether a face is there at all.

## In this order

1. **A census first.** The row's line numbers are from October. Find every sign that is decided on such a quotient, in every crate: `props/curved.rs` (`mean_width_side` and its callers), `props/quad/`, `topo`'s `chart_region.rs` and `splitting/join.rs`, `profile`'s `validate.rs`. `Margin::over_lever`'s docs name `2A/P` and `V/A` as its cases; most of its callers divide by a true lever, and stay. For each site write: the question it answers, who acts on the answer, what a wrong sign and a refusal each cost, and which way out fits.
2. **Stop and report the census before you build**, as a dated section on the row, pushed. I answer the same hour. If a site fits neither way out, that is a design question: say what makes it one.
3. **Then build it**, one rule for each kind of question, and the same rule at every site of that kind.

## Watch for

- **A thin face is a real face.** A region whose mean width is in the band may have a certain orientation. A site that refuses it today may owe an answer, and a site that answers may be relying on the band to refuse a sliver. Say which guard, if any, then refuses the sliver: it has to be one that asks about a distance.
- **An enclosure's sign** is certain only where it excludes zero. At `f64` a computed area's rounding is the README's "Float rounding" (`crates/geom-core/README.md`), not a pad that you invent.
- **Coupled ground.** SECTARMS' PR 9889 (the trimmed lane of `props/quad`) and QUAD's rows are beside you. Read PR 9889's body and comments first, and say in yours where you meet it.
- FLUSH's check 10 and the boolean's volume backstop are done. Do not reopen them.

Review: letter H, dual. A wrong sign here is a silently wrong region.
