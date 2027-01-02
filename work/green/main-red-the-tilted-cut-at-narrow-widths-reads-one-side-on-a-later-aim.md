---
id: main-red-the-tilted-cut-at-narrow-widths-reads-one-side-on-a-later-aim
kind: issue
title: Main red (the slow set): a_tilted_cut_at_narrow_widths_certifies_whole reads one side of eight on a later aim, where its row pins none
status: open
opened: 2026-12-29
priority: P2
cost: E
---


`editor-core::all a_tilted_cut_read_on_a_later_aim_certifies_whole::a_tilted_cut_at_narrow_widths_certifies_whole`,
in the slow set, is red on main `18f1e90f9b` at the default ε, alone and with its
neighbours:

    crates/editor-core/tests/a_tilted_cut_read_on_a_later_aim_certifies_whole.rs:192
    door false, ±0.025: 1 of 8 side reads on a later aim
      left: 1, right: 0

Not bisected. Its neighbour in the file is green. Found by PR 12166's slow set, which has no
part in it: red on the commit that it starts from.

**What would close it:** what turned the read is found, and the pin says why, or the read is on
its first aim again.
