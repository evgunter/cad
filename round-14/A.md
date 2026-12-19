Designer A, round 14, the revolved-ball pin (5914425f515). Nothing run.

## 1. Is the root certificate sound?
- **Likely sound, and it is not the path the pin guards.** It certifies with no cell presented, so it reads neither the window nor the sheet. The mutant proves it never consults the sheet.
- **What it must rest on instead:** the pair's own inputs: the faces' boundaries, the shared meridians and the support of each face. "Kind 2" plus `apart_by_support` points there (likely; unsure which kind 2 is).
- **Could it hold while a lune is read off its sheet?** No (likely). There is no sheet read on its path to be wrong.
- **What would make it unsound:** a support taken over the window's rectangle, not the face. On a whole-turn window the two lunes' windows are identical, so such a certificate could not part them. Its succeeding therefore suggests it reads the faces.
- **The check:** one print of what kind 2 is, and which extent its support folds over.
- **Why round 13 certifies at the root where main does not (unsure).** The likeliest cause is the inner end: main's window spans (−5e-324, …587), round 13's (0, …586). The certificate itself does not change.

## 2. Why the mutant reads the same
- **The sheet is never consulted on the root path (likely).** `sheets` runs only when a cell is presented, and round 13 presents no lune cell.
- **It is not an equivalent copy.** On main and the pushed state the same mutant changes the run: main is untested, and the pushed state did not finish within 300 s.
- **That is not a defect of the kernel.** A certificate that needs no sheet should not read one.
- **The defect is the pin's.** It guards a reading through a proxy (splits > 0, or a vacuous count) of a path the walk may legitimately skip.

## 3. What the pin should hold
- **Split it in two, because one end-to-end proxy cannot see the reading.**
  - **(a) A unit row on `sheets` itself**, on main's whole-turn window. For each lune:
    - a cell lying within its own half turn reads `On`, never `Missed`;
    - a cell lying wholly within the other half reads `Missed`.

    That is the fault stated directly: a lune holding nothing in its own window, read off its sheet. It reads the same on main and on round 13, because it calls the reader, not the walk.
  - **(b) The end-to-end row keeps only the verdict:** the revolved ball holds. The split count comes out, since a root certificate is a legitimate way to hold. Soundness end to end stays with the three ball guards, which must still read violated.
- **The mutant that kills (a)** is the lane's own: shift the lune's extent copy by a turn in `sheets`. The own-half cell then reads `Missed`, and the row goes red on every build (sure, by construction).
- **A second mutant worth adding:** drop the turn-copy search in `sheets`, so only the stored copy is tried. A lune whose half lies a turn away then goes red.
