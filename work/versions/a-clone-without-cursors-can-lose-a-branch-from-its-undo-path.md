---
id: a-clone-without-cursors-can-lose-a-branch-from-its-undo-path
kind: issue
title: A clone has no cursors, so after returning to an old version and saving it can attach off the branch the save was on
status: open
opened: 2026-12-04
priority: P3
cost: E
---


From the review of PR 8197 (unit `undo-persists-every-action-into-the-folders-history`). A reopen attaches at the node the folder's cursor names (`crates/pncad/src/workspace/history.rs`, `HistoryArea::attach`). The store's `.gitignore` keeps `cursors/` out of git (AQ1, `crates/pncad/src/workspace/store.rs` `STORE_IGNORE`), so a git clone has none. Where two nodes pin the head's version, for example after "return to an old version, then save", the clone attaches by the fallback rule (the node with the smallest name). That can be the other node, and the undo path then leaves out the branch the save was on. The branch is still in the store, and only a branch picker reaches it, so this goes against GUI-6's branch picker. Shown on one copy by `a_reopen_attaches_at_the_node_the_save_left_the_cursor_on` (`crates/viewer/tests/undo_tree.rs`), with the cursor present.
