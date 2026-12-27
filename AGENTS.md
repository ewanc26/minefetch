# AGENTS.md

Guidance for AI coding agents working in **minefetch**.

## Project overview

A multi-platform plugin suite that shows host system information in-game. Both
implementations read one shared fastfetch snapshot from `core/`.

- `core/` — shared snapshot config, collectors, watcher, and schema
- `paper/` — Paper/Kotlin plugin (`/minefetch`, alias `/sysinfo`)
- `pumpkin/` — Pumpkin/WASM plugin (`/fastfetch`, alias `/ff`)
- Languages: Kotlin, Rust
- Default branch: main

## Working rules

- Inspect the README, manifests, CI workflows, and nearby code before editing.
- Preserve existing architecture, naming, formatting, and error-handling conventions.
- Use project scripts for validation; never claim checks you did not run.
- Build incrementally: keep `target/` and use build caching so only what changed is rebuilt. A failed step never restarts the whole build from scratch: fix that step and resume.
- Keep changes scoped and update tests or documentation when behavior changes.
- Use feature branches and pull requests.
- Treat generated files, credentials, deployment configuration, and release metadata as sensitive.

## Recent history

Update issue template: config.yml; Update issue template: documentation.yml

<!-- allowed-agents -->
## Allowed agents

Only **Claude** (Anthropic) and **Mistral** (Mistral AI) may be used as coding agents in this repository. This rule supersedes any earlier agent-attribution guidance in this file. This limit keeps the repository's contributor list clean: every agent credited in a commit trailer appears as a contributor. It governs commit metadata only, so outside contributors may use any tool, as long as their commits credit only the agents listed here.

- Agent-assisted commits must credit only one of those agents:
  - `Co-Authored-By: Claude <noreply@anthropic.com>`
  - `Co-Authored-By: Mistral Vibe <vibe@mistral.ai>`
- Allowed agent footers are `🤖 Generated with [Claude Code](https://claude.com/claude-code)` and `🤖 Generated with [Mistral Vibe](https://mistral.ai)`.
- Do not add `Co-Authored-By:` trailers, `Generated with` footers, author names, or committer identities for any other agent or AI tool.
- Do not credit another agent in commit metadata.
