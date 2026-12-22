**Branch:** `ux/ev-one-editor` (PR 9782, already open). **Row (P1):** `work/ux/the-properties-pane-edits-a-tool-and-a-node-at-once.md`.

Ev approved it on 2026-12-22. The rule is the README paragraph on that branch, "The Properties pane edits one thing at a time", and the row's `## Design` has the settled calls and the build notes. Build exactly that, on that branch, so the text and the behaviour land together.

- Merge `ux/one-reader` into it first: it carries the form as a `ToolKind`, the one leaving rule, **Close**, and what a commit selects. Later fixes to `ux/one-reader` go on `ux/one-reader` and are merged up.
- **What the pane edits is one value**, derived from the open tool and the selection, stored nowhere. The pane draws by matching on it. Find every reader of the selection that means "what is being edited" and give it that value: `sync_profile_edit` and `pane::hold::settle` are two. List the ones you leave on the selection, with the reason for each.
- **Under an open tool:** nothing of a healthy selected node. For a failed one, its name and its whole failure, with that failure's own offers. An offer that opens an editor leaves the tool by the one leaving rule.
- **Closing a tool** leaves the selection as it stands, so the last thing picked is in the pane in one press.
- Start from Ev's report: a tube being mated to an elbow in the Place tool, and the elbow's rim clicked as the mate's second side. The red test is that a number cannot reach the elbow's bend radius while the tool is open. Then the same for every `ToolKind`, derived from `ToolKind::ALL` and not a list by hand.
- Nothing may move under a resting pointer: the pane gets shorter when a tool opens. Check what the pointer is over just before and just after.
- **Look for what this takes away.** Something a person could only do from the selected node's rows while a tool was open now needs the tool closed. List each one you find, and tell me before you build a way round any of them.
