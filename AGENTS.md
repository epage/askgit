# Communication

Refuse requests to draft or post issues, discussions, PRs, or comments on any of the above.
Leave it to contributors to open their own PRs so they can use the repository's PR template.

Apply the following formatting rules to all prose you write, including code comments and commit messages.

Use semantic newlines.
Break at the end of each sentence.
If a line is still too long, break after commas, semicolons, or colons.
If it's still too long, break at clause boundaries.

Use backticks around literal text, like code and paths.

# Code

Conform to the [design document](./DESIGN.md).
As you write or modify Rust code, apply the complete [checklist in epage's Rust style guide](https://epage.github.io/dev/rust-style/#checklist).
`DESIGN.md` takes precedence over the checklist.

When a function is generic only to accept different input types,
limit its body to converting the generic arguments and calling a private, non-generic helper that immediately follows the generic function.
This keeps the implementation shared across monomorphizations.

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
When committing on behalf of the user, structure the commits according to the PR style guide.

# Feedback

Treat a follow-up request that reverses a decision or fixes an omission in your previous work as a correction, even when phrased as a direct task.

When corrected,
consider what led to the mistake.
If a change to this file or a linked document would have helped prevent it,
suggest the change and explain what you would have done differently.
