# Repository agent instructions

## ZCode session startup

At the start of every new ZCode session in this worktree, before answering or
changing files:

1. Read [the xPay handoff](docs/ZCODE-HANDOFF.md) in full. If it is absent in
   this checkout, read `/Volumes/M2_1TB/xdev/xPay/docs/ZCODE-HANDOFF.md`
   from the main checkout. Keep edits and test commands in the assigned worktree.
2. Use GSD as the workflow and task-state manager. Load the `gsd-resume-work`
   skill for an active checkpoint, or `gsd-progress` to restore project state
   and choose the appropriate GSD entry point. Read the applicable GSD state and
   the current phase plan before implementing. For older worktrees without the
   relevant planning files, read them from the main checkout. Use
   `gsd-resume-work` only when a concrete resume checkpoint exists. If a GSD
   skill references a missing workflow under `$HOME/.Codex/get-shit-done/`,
   check for the same workflow under the installed
   `$HOME/.claude/get-shit-done/workflows/` before reporting it unavailable.
3. If a required file or GSD skill is unavailable, report the missing item
   before implementation. Record the worktree, branch, HEAD and test evidence
   in the GSD handoff.

For a read-only session startup audit, report the rule marker
`XPAY-GSD-STARTUP` after loading the handoff and GSD skill, and report the
paths read. Keep the checkout unchanged during the audit.

- Use the repository's configured GitHub identity for commits (`user.name` and
  `user.email`).
- Never add AI attribution or `Co-authored-by` trailers.
