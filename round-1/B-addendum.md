(Designer B, reach-lengths fork) Addendum 1 folded in. My recommendation is unchanged. The revised report is the one I sent, word for word, with the section below inserted before "## Each class as a final state" (115 lines in all; the file in my container is updated).

## The addendum's measurement (folded in; my answer holds)

- **The figures agree with mine.** The implementer's residuals (N2 2.7e-12 m at 5.33 km; N1 4.4e-9 m at 4.0e6 m; N3 1.9e-9 m at 2.5e6 m) are my table's within draw noise, from formulas written independently. That raises the measured claims above from `likely` to `sure` for point readings.
- **Two readings of them I would correct.**
  - "About 1.1u·length" is 1.1e-15 m per metre, which is about 10 u·L (4.4e-9 / (1.11e-16 · 4.0e6) = 9.9). It matches my 5 to 12.
  - "× floor" at the default ε compares against the wrong number. The floor is the budget at the diagonal; what a reading at length L must fit is the headroom, the "× band" column. And 0.49 or 0.83 of a band is not yet a wrong-side decision: that needs the rounding to pass the whole headroom. It starts near 3 reaches for point readings (8e6 m at the default ε, as the implementer also says) and near 1.5 for pair readings.
- **Cut B (land the floor, ask no stored point against the reach) loses**, for every class. (`likely`)
  - N1 and N3: nothing then bounds the length, and the README would promise "no posed reading is decided on the wrong side" with no check behind it past 1.5 to 3 reaches. That is main's state, restated as a rule.
  - N2 alone: the point reading fits out to about 6 reaches (20 km at the least ε), so the tier-3 slabs at 5.3 km read right. But the hole is still unbounded, pair readings on planes lose more than incidence does, and the class costs nobody a natural body in the meantime. Deriving the anchor closes it for good; a carve-out for planes is a second rule to delete later.
- **The partial charges on main's cone readers do not change this.** They make some apex readers refuse close calls; the on-surface residuals stay bare, so the door's ask is still what holds them until the cone is re-formed.
