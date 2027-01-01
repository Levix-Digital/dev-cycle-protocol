---
id: 13
title: Project set up by dcp init, with the protocol's files governed by review
status: accepted
date: '2026-12-14'
version: v3.0.0
subsystems: [cycle, configuration]
supersedes: []
superseded_by: []
amends: [11]
amended_by: [16]
---

# ADR-0013: Project set up by dcp init, with the protocol's files governed by review

## Context

ADR-0012 makes the protocol a tool that the coding agent calls. The agent must learn, with no step from the developer, that the repository follows the protocol; every developer and the CI job must run the same version; and a company that adopts the protocol must be able to stop a developer from changing or loosening it alone. ADR-0008 had ruled that the engine writes no instruction block in the user's repository, and ADR-0011 listed the footprint as `.dev-cycle.json`, the project artifacts, the trail and one CI job. Today the skills are installed on each developer's machine by an installer, and nothing in a project's repository tells an agent to use them.

Checked on 2026-12-14, to confirm per agent when planned: Codex, Cursor and Copilot are consistently reported to read `AGENTS.md` natively; sources disagree on Gemini CLI; little was found on OpenCode; Claude Code's documentation says it can read `AGENTS.md` in place of `CLAUDE.md`, under conditions not confirmed.

## Decision

- A project is set up with one command at the repository root, after installing the binary: `dcp init`. It is a subcommand, like `git init`, `terraform init` and `cargo init`.
- `dcp init` leaves a small, committed footprint: `.dev-cycle.json`, the instruction line, the `/dev-cycle` entry command, the CI job (ADR-0011) and, where the platform allows, the review rule for the protocol's files. The instructions of each phase, the Spec Kit files and the templates stay in the binary. This amends the footprint of ADR-0011.
- The instruction line is written in `AGENTS.md`, between markers and without touching the rest of the file, and in the bridge file of each known agent that needs one (for example a `CLAUDE.md` that imports `AGENTS.md`). It says the repository follows the protocol, that `dcp status` runs before any work and `dcp next` is followed, and how to install `dcp` when it is missing, so an agent in a new clone or a cloud session sets it up alone.
- An optional session-start hook, for the agents that have one, runs `dcp status` and puts the current phase in the agent's context. It is a convenience and never the guarantee.
- The second developer of a team does not run `init`: cloning is enough, with the binary installed.
- `dcp init` is safe to run again: it repairs what is missing and updates what changed, and it is the upgrade path.
- `.dev-cycle.json` pins the `dcp` version. `dcp` warns when the installed version differs; the CI job always downloads the pinned one.
- There is no privileged mode inside the binary, because a lock in a local program can be bypassed. The protocol's files are governed where one developer does not decide alone:
  - `.dev-cycle.json` and the CI job change only through a pull request approved by the people the team names: CODEOWNERS on GitHub and the equivalent rule on the other platforms, set up by `dcp init` where the developer has permission, otherwise shown to the administrator as the exact step.
  - The CI job judges a pull request by the configuration of the base branch, never by the pull request's own copy, so a change cannot lower the bar it is judged by. This amends ADR-0011.
  - In a repository governed by an Admin Hub, the pinned version and the minimum levels come from a policy signed by the Hub, and the CI job verifies the signature against the key fingerprint pinned in `.dev-cycle.json`.
- The protocol does not depend on one instruction file being read. A scheduled conformance test in this repository checks, for each verified agent at its newest version, that a new session reads the instructions and calls `dcp status` on its own, and that it starts a sub-agent when told (ADR-0014). A failure becomes a bug.
- The diagnosis reports a missing or outdated instruction line, bridge file, CI job or review rule as a pending item.

## Alternatives Considered

- **No file written in the repository (ADR-0008)**: the smallest footprint, but then only the developer's memory starts the protocol in a session.
- **A privileged `init` protected by a password or a key in the binary**: looks like control, but the binary runs on the developer's machine and the check can be removed or skipped.
- **Skills installed per machine, as today**: every developer and every cloud container needs an install step, and versions drift between machines.
- **The CI job reading the pull request's own configuration**: simpler, but the author of a change could loosen the rules in the same change.

## Consequences

- Adoption is one command, and a new team member or a cloud session needs only the binary.
- An agent that reads no instruction file still cannot merge work that skipped the cycle; the developer finds out at the CI job, later than they should.
- The conformance test needs a credential for each verified agent in this repository's CI; it is far smaller than the conformance of the withdrawn adapters, since it checks only what a session does on its own.
- Changing the pinned version needs an approved pull request, so an upgrade of the protocol is a visible team decision.
- Where the platform has no rule for required reviewers of a path, the governance rests on branch protection and the Hub policy; the diagnosis says which one is active.
- Verify: after `dcp init` in an empty repository, a new session of each verified agent calls `dcp status` with no instruction from the developer; a pull request that edits `.dev-cycle.json` to lower a minimum level is judged by the base branch's value.
