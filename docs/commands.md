# Commands

Last validated: 2026-12-02

## Application commands

None. No application package/extension manifest, lockfile, WXT config, test configuration
or CI workflow exists. Do not run `npm ci`, `npm run dev`, `npm run build`, `npm test`,
`npm run lint` or `npm run typecheck` until source declares them or product scaffolding
is requested. Do not start a dev server for documentation/toolkit work.

## Toolkit validation

The Rust validator requires Rust 1.95 or newer with Cargo. Cargo uses the committed
lockfile and may fetch dependencies on the first run.

```bash
cargo run --locked --quiet --manifest-path .agent/hooks/toolkit/Cargo.toml
```

The [manual hook contract](../.agent/hooks/README.md) defines inputs, effects and exit
codes. `-- --root <path>` permits validation of an isolated fixture. Use current Git metadata
to verify the configured remote/owner/default branch in addition to static validation.

```bash
git status --short --branch
git diff --check
git diff --cached --check
git ls-files
```

Diff checks cover tracked/staged changes; the toolkit validator also checks newly added
files. Review the final explicit path list before staging or delivery.

## Manual Codex actions

The tracked [environment configuration](../.codex/environments/environment.toml)
provides two manual Linux actions: `git status --short --branch` and `git diff --check`.
Setup and cleanup scripts are empty. The actions inspect Git state and tracked patch
whitespace; they do not run the toolkit validator or an application command.

## Discovery checks

See [provider discovery](../.agent/workflows/provider-discovery.md) for model-free native
checks. Claude import syntax, native skill discovery and agent routing are separate from
application tests. [Routing cases](../.agent/evals/skill-routing.md) need semantic review.
