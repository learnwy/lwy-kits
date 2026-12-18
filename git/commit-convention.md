# Commit convention

Every lwy repository writes commit messages the same way, so history reads as one log across
repositories and the subject tells a reviewer what the commit changes.

## Subject

```
<type>(<scope>): <summary in the imperative, lower case, no trailing period>
```

| Type | Use for |
| --- | --- |
| `feat` | A capability a user or consumer can observe |
| `fix` | A defect correction |
| `refactor` | Structure changes with no behavior change |
| `perf` | A measured performance improvement |
| `test` | Tests only |
| `docs` | Documentation only |
| `style` | Formatter output only (record its hash in `.git-blame-ignore-revs`) |
| `build` | Build scripts, manifests, dependency pins, tool configuration |
| `ci` | Automation that runs the gates |
| `chore` | Maintenance with no product effect: worklogs, pointer bumps, history imports |
| `revert` | Reverting an earlier commit (name it in the body) |

The scope names the owner that changed, using the repository's own vocabulary: a crate, package,
or directory (`web`, `apple`, `cli`, `design`), or `composition` for pointer bumps in the
composition root. Terms: the `composition root` is the top-level repository assembling
submodules/projects; `pointer bumps` are submodule commit-reference updates; `worklog`s are
maintenance/history notes. Keep the subject at or under 72 characters.

## Body

Wrap at 72 to 100 columns. Say why the change exists and what a reviewer should know that the
diff does not show. Do not paste private content, personal data, or work material into a
commit message of a public-capable repository.

## Trailer

A commit an agent authored or co-authored ends, after a blank line, with the agent's own
attribution trailer in Git's co-author form, naming the agent, the model it ran, and the
address:

```
Co-Authored-By: <agent> <model> <email>
```

The convention fixes the shape, not the identity: use the name and address the active agent
attributes itself with, which change with the agent and its model. Claude Code running
Claude Fable 5.1 writes `Co-Authored-By: Claude Fable 5.1 <noreply@anthropic.com>`; another
agent or model writes its own. The model matters because the agent name alone does not identify
what wrote the commit. The address links the credit to a hosting-platform account, so use the
one the agent's vendor publishes rather than inventing one. Git reads the key case-insensitively.

## Check

In an agent session, lwy's `lwy-cmdguard` PreToolUse hook reads an inline `git commit -m`
message in a composition repository (the root, its submodules, and their worktrees) and refuses
a subject with an unknown type or a message that does not end with a trailer of the shape above.
The scope, the 72-character subject, and the missing period remain guidance for the author: the
gate stopped refusing them on 2026-10-13 because they blocked more legitimate commits than they
caught mistakes. A message it cannot read literally (`-F`, an editor, a shell expansion) is not
checked, so the rest of this page still applies by hand.

## Branches

Purpose-based names, `<type>/<short-kebab-slug>` (for example `feat/shared-libs-1`), never an
agent, model, or person name. A feature branch tracks the same-named branch on its remote.
