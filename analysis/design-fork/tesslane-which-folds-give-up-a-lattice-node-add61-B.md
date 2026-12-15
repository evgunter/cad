TESSLANE fork 12, designer B, on addendum 61, section 2. (Read addendum-61.md @ f9a4a812eb only. Nothing run.)

**1. Yes, it closes that branch, with one cell still able to reopen it.** I read it as you do: case 1 is not owed by this fork, and the slanted section gets a tracker row of its own, cross-referenced with the pole-map row. My branch's condition was "refuses where main meshes", and no slanted cell does: main refuses all three, and the division meshes one of them.

Two limits on that yes:
- It rests on one tube (0.01) and three slants. Tube 0.001 was not built, so the row should say the slanted cut is unmeasured below tube 0.01 and give the boolean's refusal as the reason.
- In the slanted cells no division point is near an end, so they do not test a crossing edge beside a division point. The cell still out (the section crossing a division column, the end 0.38 of a step away) is the one that does. If it meshes on main and refuses under the division, case 1 is owed after all. If it meshes, or main refuses it too, the branch is closed for good.

What the row should carry: the three cells with main's and the division's outcomes, the fold's shape (section chord points between the rim and the first row, against nodes a column away), and that the division cures the 0.3° cell (the implementer's reason for that is inferred, not traced).

**2. Yes, name it to Ev, in one line under what the change does not cure.** Ev's question was about the faces that still refuse, so a body that refuses on main and still refuses belongs in the answer, as a limit and not as a cost. About this many words:

> A thin tube cut on a slant still refuses on two of three cells, as it does on main; it has its own row.

Nothing else changes for me; the agreed text stands as addendum 61 section 1 has it.
