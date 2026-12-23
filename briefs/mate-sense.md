**Branch:** `ux/mate-sense`. **Rows**, one PR, in this order. All are under `work/ux/`; if one is not on main yet, it is on `origin/ux/orchestrator`.

1. `a-new-mates-default-sense-contradicts-the-mate-before-it` (P1)
2. `the-placement-editors-fields-take-no-bare-number-and-do-not-select-on-a-click` (P2)
3. `closing-the-placement-editor-leaves-what-was-picked-last-selected` (P2)
4. `the-offer-to-move-an-added-part-into-the-world-raises-an-alarm` (P2)
5. `the-spaces-of-two-added-parts-are-both-called-space` (P2)
6. `no-menu-or-hover-says-where-a-mate-is-made` (P2)

**Row 1**
- The first mates of an assembly have fixed which way the copy looks. A new row whose kind has a sense opens in the sense that agrees with that, whatever kind the rows before it are, and whichever of the two sides was picked first. Where nothing fixes the direction yet, it opens as it does now.
- Work out what "fixed" means from the solve and not from a table of kinds. Look first at what the bundle's solve or `one_mate.rs` already knows of the directions.
- A sense that the person chose is never changed for them. A row that the person has not touched since it opened may follow the pick.
- Then the words: two mates that contradict each other are told apart from two that repeat each other, and the way out is a button where one click does it. `work/msolve/an-overconstrained-refusal-says-what-each-mate-fixes-and-names-the-one-mate.md` has the kernel's half, and is another program's. Do not build that. If the viewer cannot say it without it, say it for the case it can tell (a sense that is the only thing wrong) and tell me what is left.

**Row 2.** One kind of number field, not a second that behaves alike: find what the slot fields and this one can share. A refused text stays in the field and the refusal stands under it, as elsewhere. `ux/small-ends` is working on what Enter and Tab do in these same fields, so read its branch, and leave that to it. Fields in the bundle's other editors, and in Variables, are the sweep.

**Row 3.** Closing selects the placement that was edited. README, "Closing a tool leaves the selection alone, and a commit selects what it made", is ratified (PR 9782), and this editor is a tool by that page. So what selects the placement is either that a landing selects what it wrote, as a commit does, or a change to that sentence. Take the first if it reads right in use: the copy is selected once its first mate lands, and a pick for a further row answers the row and not the selection. If it does not, stop and send me the problem.

**Row 4.** What an insert wrote and no person moved is not work, so nothing is lost when it goes. Where a person did move it, the line stays, and names what goes.

**Row 5.** Read the row's own two ways, and PR 9791's and 9989's rules in README on how a space is said. One of them probably decides it.

**Row 6.** The words on the hovers of what is there. A new menu entry only if the hovers cannot do it: say why in the PR.

`ux/part-version` has what a clicked face of an added part is called, and what is said of a part whose file changed. Leave those.
