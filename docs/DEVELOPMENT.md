# Development

Last reviewed: 2026-12-02

Tags: #repo/development #aetheris/wxt #aetheris/local-only

## Current Development Mode

The repository currently contains documentation, research, contributor tooling and work-management configuration. No runnable application scaffold exists.

Git is sufficient for repository inspection. Use Rust and Cargo for the [toolkit checks](commands.md#toolkit-validation).

## Orientation

Before editing:

1. Read `../AGENTS.md`.
2. Read `current-state.md`, `decisions.md`, `commands.md`, and `testing.md`.
3. Check the current `main` branch and relevant GitHub work object.
4. In a local checkout, run `git status --short --branch` and preserve unrelated changes.

## Workflow

For material changes, use:

~~~text
Issue / work object
→ focused branch
→ implementation or documentation change
→ proportional verification
→ pull request
~~~

Follow the [authorization contract](../.agent/contracts/authorization.md) for source delivery, deployment, publication and release.

## Current Commands

There are no application install/build/test commands. See [commands](commands.md) for safe inspection and documentation-validation commands.

## Future Scaffold Requirements

When implementation begins, the first scaffold change must source its commands and dependencies from committed manifests/configuration and update:

- `current-state.md`
- `decisions.md` if recommendations are accepted or superseded
- `commands.md`
- `testing.md`
- `SOURCE-MAP.md`
- `CONNECTIONS.md`
- `agent-index.json`

The research recommendation of WXT, TypeScript, npm, Node 24 LTS, Vitest, and GitHub Actions must be re-verified at implementation time.

## Generated And Local Files

Do not commit dependency folders, build/test output, temporary/backup files, browser-profile data, `.obsidian/` state, private prompts, or secrets. `.gitignore` records the current recurrence-prevention rules.

## Environment Variables

No application environment variables are currently declared.

## Debugging

There is no runtime to debug yet. Documentation defects should be reproduced against the current repository files and reported through the normal Issue/PR workflow.
