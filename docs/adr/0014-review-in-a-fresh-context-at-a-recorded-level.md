---
id: 14
title: Review in a fresh context at a recorded level
status: accepted
date: '2026-12-14'
version: v3.0.0
subsystems: [cycle, pull-requests]
supersedes: []
superseded_by: []
amends: []
amended_by: []
---

# ADR-0014: Review in a fresh context at a recorded level

## Context

A review by the context that wrote the change repeats the writer's blind spots. ADR-0008 gave each role a clean context by construction, with the engine starting one agent per role; ADR-0012 withdrew that. FEAT-023 already requires that an isolated step never falls back to a review in the writer's context. From inside the developer's coding agent, `dcp` cannot prove that a context was fresh: it can only ask for it and record how the review ran.

Checked on 2026-12-14, to confirm per agent when planned: Claude Code, Codex, Copilot CLI, OpenCode, Gemini CLI, Antigravity CLI and Cursor all have sub-agents with their own context. The definition format differs in each (Markdown or TOML, a different folder per agent), and each ships a general-purpose sub-agent. Codex starts a sub-agent only when asked explicitly. A reported OpenCode defect kept custom sub-agents from being started. Official pages were found for Codex, Copilot CLI, OpenCode, Gemini CLI and Cursor; Claude Code and Antigravity CLI rest on secondary sources.

## Decision

- Every review of the cycle (the code review of Phase 7 and the review of the specification and plan of FEAT-024) runs in a context that never saw the writing.
- The trail records the level at which each review ran:
  - `subagent`: `dcp` tells the developer's agent to start its general-purpose sub-agent with one task, "run `dcp review` and follow what it returns". The review package (the artifact under review and the files it references, never the conversation) goes from the binary to the sub-agent, not through the writer. The text `dcp` returns orders the sub-agent explicitly.
  - `session`: where the agent has no sub-agent, `dcp` closes the phase and tells the developer to open a new session, which runs `dcp review`.
  - `ci`: the review runs in the CI job, outside the developer's machine. It is the only level with a real guarantee.
- The general-purpose sub-agent is used instead of a reviewer definition per agent, so the protocol maintains no file format per agent. `dcp init` may generate an optional read-only reviewer definition for the agents whose format is stable; it adds restricted permissions and is not required.
- The team sets the minimum accepted level in `.dev-cycle.json`; the CI job refuses a trail whose review is below it (read from the base branch, ADR-0013). A review that did not run never counts as zero findings.
- A step that requires a fresh context and cannot get one at the minimum level stops and says so. It never falls back to a review in the writer's context.
- Level `ci` is accepted as a later release, with its own decision record when planned. It is the one place where `dcp` starts a coding agent, with no interface to compete with, and it starts with one agent. Until then the levels are `subagent` and `session`.

## Alternatives Considered

- **A reviewer definition file per agent as the mechanism**: gives restricted permissions, but seven formats to keep current, one of them with a reported defect.
- **Trust the instruction alone, with no level recorded**: simplest, but the team cannot tell a fresh review from a review by the writer.
- **Review only in CI**: the strongest guarantee, but slow feedback, a credential in every customer's pipeline from the first day, and no review before the pull request exists.
- **The engine starts the reviewer on the developer's machine (ADR-0008)**: isolation by construction, withdrawn with the conducted cycle.

## Consequences

- The protocol states honestly what it guarantees: `subagent` and `session` are recorded claims of the developer's agent; `ci` is verified.
- A team that needs proof sets the minimum to `ci` once that level exists; until then the strongest available is `session`.
- The conformance test of ADR-0013 covers "starts a sub-agent when told" for each verified agent.
- FEAT-023 and FEAT-024 take these levels in place of their dependency on the conductor and the role runners.
- More tokens per review, since the reviewer starts from a clean context; the trail records the level so the cost is measured.
- Verify: on the sample projects, the review package of a `subagent` review contains only the artifact and its references; a trail with a review below the base branch's minimum fails the CI job; and a review that could not start is reported as not run.
