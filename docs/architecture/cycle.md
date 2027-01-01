---
title: Cycle Orchestration
summary: The /dev-cycle entry command, the phases and roles, the onboarding diagnosis and the gates.
code: [dev-cycle, dev-cycle-protocol/SKILL.md, crates/dev-cycle-protocol]
---

# Cycle Orchestration

The /dev-cycle entry command, the phases and roles, the onboarding diagnosis and the gates.

## Responsibilities

Owns the cycle itself: the single entry command, the phases 0 to 10 with the role that acts in each one, the full and short paths, the user's gates and the checks behind them. It does not own the content each role produces (plans, reviews, tests, docs); it calls the role skills for that.

## Structure

- `dev-cycle/SKILL.md`: the `/dev-cycle` command: diagnose, propose the options in order, do what the user chose, diagnose again.
- `dev-cycle-protocol/SKILL.md`: phases, roles, principles, gates and the rules of each path.
- `onboard` (engine, `crates/dev-cycle-protocol/src/onboard.rs`): reads the repository (configuration, branching model, branches, product baseline, plans, release candidate, bugs, roadmap, Spec Kit, pull requests, protocol files the ignore rules hide) and writes only after the user confirms (`write-config`, `create-branch`, `set-attribution`).
- `crates/dev-cycle-protocol/src/onboard_rules.rs`: pure rules that turn that state into the ordered options and the recommendation.
- `verify_gate` (engine, `crates/dev-cycle-protocol/src/verify_gate.rs`): gates `0`, `3`, `rc` and `8`, each running the role skills' checkers (on the engine).
- `inspect_project` (engine, `crates/dev-cycle-protocol`): detects stack, build tools, test runners and surfaces.

## Behavior

The diagnosis never writes. Competing work comes first, in this order: a plan in progress, a pull request with pending items, a pending release candidate, open blocking bugs and bugs not triaged, then setup items, then the request. When a session starts outside a repository, the only repository below is used; with several, the user chooses. Spec Kit and the branching model are asked about once and recorded in `.dev-cycle.json`.

## Interfaces

- Called by the user through the agent (`/dev-cycle`) and by the protocol's phases.
- Calls `plan-memory` (backlog, roadmap, plans), `pr_sync` (engine), `quality-assurance`, `devops-release`, `architecture-docs`, `user-docs`, `product-inception` and Spec Kit setup.

## Decisions

- [ADR-0001](../adr/0001-skills-in-the-open-skill-md-format-with-python-scripts.md): skills in the open format with Python scripts
- [ADR-0002](../adr/0002-modular-monolith-of-skills-by-role.md): modular monolith of skills by role
- [ADR-0004](../adr/0004-gedo-integration-only-through-its-command-line.md): Gedo only through its command line
- [ADR-0005](../adr/0005-parallel-agents-only-with-gedo.md): parallel agents only with Gedo
- [ADR-0006](../adr/0006-gedo-contract-discovered-by-capability-with-safe-fallback-pe.md): Gedo commands discovered by capability, safe fallback per check, `dc.*` labels
- [ADR-0012](../adr/0012-command-line-tool-used-from-inside-the-coding-agent-with-a-r.md): from v3.0.0 the protocol is a command-line tool used from inside the coding agent, with a required CI check; the engine serves one phase at a time and the skills become one entry skill
- [ADR-0013](../adr/0013-project-set-up-by-dcp-init-with-the-protocol-s-files-governe.md): project set up by `dcp init`, with the protocol's files governed by review
- [ADR-0014](../adr/0014-review-in-a-fresh-context-at-a-recorded-level.md): review in a fresh context at a recorded level
- [ADR-0015](../adr/0015-gate-evidence-from-outside-the-session-and-paths-for-small-u.md): gate evidence from outside the session and paths for small, urgent and out-of-order work
- [ADR-0016](../adr/0016-scope-and-order-of-the-first-release-of-the-protocol-as-a-to.md): scope and order of v3.0.0; the short path first, the emergency path, the other platforms and the Hub parts later
- [ADR-0017](../adr/0017-public-launch-without-gedo-free-for-development-and-paid-for.md): public launch with v3.1.0 without Gedo, entry at level 1 on pull requests only, free for development and paid for governance
- [ADR-0018](../adr/0018-launch-with-no-dependency-on-other-products-and-a-declared-o.md): launch with no dependency on other Levix products, outside testers in two rounds, and a declared owner who signs the gates when working alone
- [ADR-0011](../adr/0011-cycle-trail-in-the-repository-verified-by-one-ci-job.md): cycle trail in the repository verified by one CI job
