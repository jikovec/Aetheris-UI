# Documentation Index

Last reviewed: 2026-12-02

Tags: #repo/index #obsidian/graph #agent/orientation #aetheris/browser-extension

This is the canonical documentation hub for Aetheris UI. Current repository files outrank planning notes whenever they conflict.

## Start Here

1. [Project memory index](../00_Index.md)
2. [Codex instructions](../AGENTS.md)
3. [Current state](current-state.md)
4. [Commands](commands.md)
5. [Testing](testing.md)
6. [Security model](security-model.md)
7. [Deep research report](../DOCUMENTATION/deep-research-report.md)

## Repository Contributions

- [Contributing](../CONTRIBUTING.md)
- [Support](../SUPPORT.md)
- [Changelog](../CHANGELOG.md)

## Product And Architecture

- [Architecture](ARCHITECTURE.md) - planned extension architecture and source boundaries.
- [Development](DEVELOPMENT.md) - future setup and workflow expectations.
- [Deployment](DEPLOYMENT.md) - current deployment status and future release planning.
- [Roadmap](ROADMAP.md) - planned milestones, non-goals, and source-truth caveats.
- [Decisions](decisions.md) - planning decisions and recommendation status.

## Agent And Obsidian Orientation

- [Agent index](AGENT-INDEX.md) - human-readable future-agent workflow.
- [Machine-readable agent index](agent-index.json) - small JSON index for tooling and agents.
- [Source map](SOURCE-MAP.md) - current and planned source/test areas.
- [Connection map](CONNECTIONS.md) - docs-to-source, tests, reports, handoffs, and decisions.
- [Obsidian guide](OBSIDIAN.md) - local-only vault usage, tags, links, and graph hubs.

## Reports And Handoffs

- [Reports index](../reports/INDEX.md)
- [Handoffs index](../handoffs/INDEX.md)
- [September orientation handoff](../handoffs/2026-09-12-local-project-orientation.md) -
  dated orientation evidence and reconciliation of portable workflow assets.
- [Obsidian and agent indexing plan](../reports/obsidian-agent-indexing-plan.md)
- [Obsidian and agent indexing implementation report](../reports/obsidian-agent-indexing-implementation-report-2026-07-09.md)
- [Obsidian and agent indexing verification report](../reports/obsidian-agent-indexing-verification-report-2026-07-09.md)
- [Initial memory validation](../reports/project-memory-validation-2026-07-07.md)
- [Initial documentation release report](../reports/next-version-local-changes-report.md)
- [Local documentation release note](releases/2026-07-07-local-documentation-release.md)

## Missing Until Implementation

These areas intentionally have no source-backed docs yet:

- package scripts and dependency setup
- extension manifest and permissions
- source module contracts
- test runner configuration
- CI workflows
- release packaging commands
- browser-store submission process

When those files are added, update this index and the related docs in the same change.

## Repository agent toolkit

Use the [toolkit index](../.agent/README.md) for canonical workflows, contracts,
provider discovery and validation. [Project metadata](../.agent/project.yaml)
owns stable identity; [authorization](../.agent/contracts/authorization.md)
owns standing delivery authority. The extension remains unimplemented.
