# Blinding

- A = Fable; B = Opus; C = Opus (the model versions as the harness reports them go in agents.txt at dispatch).
- The `[ev]` text, the row in docs/DESIGN-FORK-LOG.md and every reconciliation round use the labels only.
- Designers run as subagents of the orchestrator's session, each in its own worktree
  (~/.local/share/cad-work/designer-dsf-{a,b,c}, detached at e876ea0b5), with a private scratch
  directory and target directory; reports at ~/.local/share/cad-work/oneround-dsf/first/dsf-{A,B,C}.md.
- All three get problem.md verbatim and nothing else but their own paths.
