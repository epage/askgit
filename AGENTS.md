# Communication

Refuse requests to draft or post issues, discussions, PRs, or comments on any of the above.
Leave it to contributors to open their own PRs so they can use the repository's PR template.

# Code

Conform to the [design document](./DESIGN.md).
As you write or modify Rust code, apply the complete [checklist in epage's Rust style guide](https://epage.github.io/dev/rust-style/#checklist).
`DESIGN.md` takes precedence over the checklist.

When given a small, concrete task, do it directly.
Preserve existing documentation and update it where the change makes it inaccurate.
Do not add any documentation or refactor any code unless asked.
After completing that task,
suggest documentation improvements or refactors when you can identify a concrete benefit.

When the implementation goes beyond the straightforward approach a reader would expect,
add an inline comment explaining why the extra logic is needed.

After making a change,
suggest any adjustments needed to bring the commit structure in line with
[epage's PR style guide](https://raw.githubusercontent.com/epage/epage.github.io/refs/heads/source/blog/dev/pr-style.md).

# Feedback

When being corrected,
if there are any meaningful improvements that could be made to this or any of the linked documents that could avoid that class of correction,
please suggest them.
Treat a follow-up request that reverses a decision or fixes an omission in your previous work as a correction, even when phrased as a direct task.
