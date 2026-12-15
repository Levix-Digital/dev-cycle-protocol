---
plan_id: dev_cycle_protocol_product_format_tool_with_ci_check
project: dev-cycle-protocol
title: 'Product format: command-line tool used from inside the coding agent, with a required CI check'
version: 3.0.0
status: completed
author: LeviGuilherme
created_at: '2026-12-15T05:20:07'
updated_at: '2026-12-15T05:48:24'
session_id: null
tags: []
supersedes: null
superseded_by: null
parent_plan_id: null
milestones:
- name: M1 Decision records
  done: true
  done_at: '2026-12-15'
  by: LeviGuilherme
- name: M2 Product baseline
  done: true
  done_at: '2026-12-15'
  by: LeviGuilherme
- name: M3 Backlog and roadmap
  done: true
  done_at: '2026-12-15'
  by: LeviGuilherme
- name: M4 Remaining documents and constitution
  done: true
  done_at: '2026-12-15'
  by: LeviGuilherme
- name: M5 Pull request and messages
  done: true
  done_at: '2026-12-15'
  by: LeviGuilherme
status_log:
- at: '2026-12-15T05:20:07'
  by: LeviGuilherme
  status: active
  note: Plan created
- at: '2026-12-15T05:26:33'
  by: LeviGuilherme
  note: 'Approved with open bugs before new work BUG-007: Owner, 2026-12-14: documentation-only plan that records the product format decision; BUG-007 is unrelated and stays open'
- at: '2026-12-15T05:28:27'
  by: LeviGuilherme
  note: Milestone 'M1 Decision records' completed
- at: '2026-12-15T05:28:29'
  by: LeviGuilherme
  note: Milestone 'M2 Product baseline' completed
- at: '2026-12-15T05:30:01'
  by: LeviGuilherme
  note: Milestone 'M3 Backlog and roadmap' completed
- at: '2026-12-15T05:30:14'
  by: LeviGuilherme
  note: Milestone 'M4 Remaining documents and constitution' completed
- at: '2026-12-15T05:48:24'
  by: LeviGuilherme
  note: Milestone 'M5 Pull request and messages' completed
- at: '2026-12-15T05:48:24'
  by: LeviGuilherme
  status: completed
  note: All milestones completed
---

# Product format: a command-line tool used from inside the coding agent, with a required CI check

Plan for recording the owner's decision of 2026-12-14 on the format of the product. It changes documents only (decision records, product baseline, backlog, roadmap, architecture pages); no engine code changes in this plan. Each new backlog item it creates is planned and built in its own cycle.

## 1. Goal and decisions

### The problem

ADR-0008 (2026-11-14) made the `dcp` engine the conductor of the cycle: it starts the coding agent of each role as a subprocess, the developer talks to `dcp` through its terminal client or its own chat screen, and the skills mode is removed with no fallback. Nothing of it is built yet (every release from v2.10.0 on is `planned`). Reviewing it on 2026-12-14, the owner found three problems:

- **The product is hard to explain.** It is neither a set of skills nor a harness, and it sits between the two categories people know.
- **The conducted cycle replaces the coding agent's own interface.** Developers will not give up the interface of the coding agent they already use; they would use the protocol as a tool of that agent.
- **The guarantee a company needs is that every developer follows the protocol.** A team where some use it and others do not ends with incomplete documentation, and the cycles of the ones who use it spend their time adding what the others left out. The conductor does not give that guarantee: a developer who never starts `dcp` is never conducted. ADR-0011 already says so ("nothing stops a push of code that never did").

### Decisions (owner, 2026-12-14)

- **D1 — The product is a tool, in the known pattern "command-line tool plus required CI check".** There are three categories, not two: a skill (text the agent may follow), a harness (the program that runs the model) and a tool (a program with its own state and rules that people and agents use, like `git`, `gh` or `terraform`). The Dev Cycle Protocol is a tool: the `dcp` binary holds the state of the cycle, the phase contracts and the checks, and one required CI job refuses the merge of a change that did not go through the cycle. The closest known shape is Terraform: plan, human approval, apply, a state kept in files, and a pipeline that refuses what skipped the flow.
- **D2 — The developer stays in the coding agent.** The cycle is run from inside Claude Code, Codex or any other coding agent, which calls `dcp` through the shell with `--json`, the same way it calls `git`. `dcp` never replaces the agent's interface and never starts the agent that the developer talks to.
- **D3 — The conducted cycle is withdrawn.** ADR-0008 (engine as conductor, one mode only), ADR-0009 (ACP and command-line adapters, agent catalog) and ADR-0010 (events interface, terminal client as conductor, chat screen as a Tauri application, Leptos chat component for Aurora) are superseded. What is kept from ADR-0008: the deterministic state machine, phase contracts as data, the protocol's own instructions inside the binary, the engine never trusting the agent's claim of being done, and the code boundaries of the role crates.
- **D4 — The phase instructions come from the binary, one phase at a time, in order.** `dcp status` says where the cycle is; `dcp next` returns the current step, what it requires and its exit criteria; a phase out of order is refused. The fourteen protocol skills become one short entry skill (`/dev-cycle`), which is the manual of the tool: run `dcp status`, follow what `dcp next` returns.
- **D5 — The guarantee is at merge.** The cycle trail and the single CI job of ADR-0011 are the wall, and they come first in the roadmap. Because the job is required on the repository, it applies to every developer, whatever agent they use and whether they use one at all. Skipping the tool locally is possible; merging the result is not.
- **D6 — `dcp init` sets up a project in one command.** Install the binary, run `dcp init` at the repository root, and everything is configured. Subcommand, not a flag, following `git init`, `terraform init` and `cargo init`. Details in section 2.
- **D7 — The review runs in a fresh context, at a recorded level.** The reviewer never shares the writer's context. `dcp` cannot prove from inside the agent that a context was fresh, so the trail records how the review ran, at one of three levels: `subagent` (the agent's own general-purpose sub-agent, told by `dcp` to run `dcp review` and follow it), `session` (a new session of the agent, where there is no sub-agent) and `ci` (the review runs in the CI job, outside the developer's machine: the only level with a real guarantee). The team sets the minimum accepted level in `.dev-cycle.json` and the CI job refuses a trail below it.
- **D8 — The protocol's files are governed where the developer does not decide alone.** A lock inside a local binary can be bypassed, so there is none. `.dev-cycle.json` (which pins the `dcp` version) and the CI job change only through a pull request approved by the people the team names (CODEOWNERS on GitHub, the equivalent rule elsewhere, set up by `dcp init` where the platform allows); the CI job judges a pull request by the configuration of the base branch, never by the pull request's own copy; and a repository governed by an Admin Hub takes the version and the minimum levels from a policy signed by the Hub.
- **D9 — No dependency on one instruction file.** `dcp init` writes `AGENTS.md` and the bridge file of each known agent (for example a `CLAUDE.md` that imports `AGENTS.md`). A scheduled conformance test in this repository checks, per verified agent, that a new session reads the instructions and calls `dcp status` on its own, and that it starts a sub-agent when told. An agent that reads nothing still cannot merge: the developer finds out at the CI job.
- **D10 — MCP is a transport, not the product.** A `dcp mcp` server over the same commands may come later for agents with no shell. It changes no guarantee, since an agent also chooses whether to call an MCP tool.

### Alternatives considered

- **Keep ADR-0008 as written (conducted cycle, one mode)**: a phase cannot start early and roles are isolated by construction, but the developer leaves the coding agent's interface, five agent adapters and a desktop application must be maintained against tools that change monthly, agents inside an editor are excluded, and the developer who bypasses `dcp` is still stopped only by the CI job.
- **Tool and CI check first, the conductor on top as the default experience**: one engine, two ways in; rejected by the owner because any conducted mode needs the chat to move out of the coding agent.
- **Keep the skills and add hooks (FEAT-029, FEAT-030 as they were)**: close to this decision, but fourteen skills installed on each machine stay the product, and the phase text stays outside the engine's control.
- **MCP server as the main interface (FEAT-009)**: typed tools, but one more thing to register in every agent, and no stronger than the command line.
- **A harness that calls model APIs**: rejected in ADR-0008 for reasons that still hold.

### Decisions on the points raised after the format was chosen (owner, 2026-12-14)

- **D11 — A user gate is proven by a person's approval outside the session.** Inside a session the agent has the shell and can type an approval. The approval that the CI job accepts is one made by a person on the platform (the approval of the pull request that carries the plan, or of the release environment) or a Hub attestation; the local record is kept as evidence of what was answered, never as proof.
- **D12 — Small and urgent changes have their own paths, and neither one lets the architecture or the documentation drift.** The short path stays, with the exact conditions the CI job checks for it (size, no interface or data change, tests green). An emergency path exists for an urgent production fix: it merges with a recorded reason and an approver and opens a blocking item to regularize afterwards. On every path, the short and the emergency ones included, the CI job runs the design check, the documentation checks and the drift detection against the approved plans and decision records; a change that crosses a layer, contradicts a decision record or leaves a technical document describing something else does not merge on the short path, and on the emergency path it is recorded as a finding that the regularization must close before the next release.
- **D13 — Work done out of order is regularized, never thrown away.** A regularization command takes existing work through the phases it skipped (plan written and approved after the fact, review in a fresh context, tests, documentation) and records in the trail that it was regularized.
- **D14 — Every command works for a person at the terminal.** A developer with no coding agent runs the same commands, with readable output next to `--json`, and the CI job applies to them the same way.
- **D15 — Headless review in the CI job is accepted as a later release.** It is level `ci` of D7 and the one place where `dcp` starts a coding agent, with no interface to compete with. It gets its own decision record when planned and starts with one agent; until then the levels are `subagent` and `session`.

## 2. Design

No code in this plan. The design below is what the decision records and the backlog items state, so the later plans start from it.

### What `dcp init` leaves in the repository

Small and committed: `.dev-cycle.json` (configuration and the pinned `dcp` version), the instruction line in `AGENTS.md` with the bridge files of the known agents, the `/dev-cycle` entry command, the CI job and, where the platform allows, the review rule for the protocol's files. The instructions of each phase, the Spec Kit files and the templates stay in the binary.

- The instruction line says the repository follows the protocol, that `dcp status` runs before any work and `dcp next` is followed, and how to install `dcp` when it is missing, so an agent in a new clone or a cloud session sets it up alone.
- The second developer of a team does not run `init`: cloning is enough, with the binary installed.
- `init` is safe to run again: it repairs what is missing and updates what changed, and is the upgrade path.
- `dcp` warns when the installed version differs from the pinned one; the CI job always downloads the pinned one.

This amends two clauses of the withdrawn design: "the engine writes no instruction block of its own" (ADR-0008) and the footprint list of ADR-0011.

### How a session runs

1. The developer opens the coding agent and says what they want.
2. The agent, from the project instructions, runs `dcp status` (or the developer types `/dev-cycle`); an optional session-start hook does it where the agent has one.
3. `dcp next` returns the current phase package: instructions, input artifacts, artifacts to produce, exit criteria.
4. The agent works; `dcp` checks the exit criteria itself and records the phase in the trail; the next phase is served only then.
5. At a review step `dcp` tells the agent to start its general-purpose sub-agent with one task, "run `dcp review` and follow what it returns"; the review package goes from the binary to the sub-agent, not through the writer.
6. The pull request's CI job verifies the trail against the base branch's configuration.

### Sub-agents today (searched on 2026-12-14, to confirm per agent when planned)

Claude Code, Codex, Copilot CLI, OpenCode, Gemini CLI, Antigravity CLI and Cursor all have sub-agents with their own context. The definition format differs in each (Markdown or TOML, a different folder per agent), which is why D7 uses the general-purpose sub-agent every one of them ships instead of a reviewer definition per agent. Notes for the later plan: Codex starts a sub-agent only when asked explicitly, so the text `dcp` returns must order it; a reported OpenCode defect kept custom sub-agents from being started; an optional read-only reviewer definition per agent can be generated by `dcp init` where the format is stable. Official pages were found for Codex, Copilot CLI, OpenCode, Gemini CLI and Cursor; Claude Code and Antigravity CLI need their official pages checked.

### Instruction files today (searched on 2026-12-14, to confirm per agent when planned)

Codex, Cursor and Copilot are consistently reported to read `AGENTS.md` natively; sources disagree on Gemini CLI; little was found on OpenCode; Claude Code's documentation says it can read `AGENTS.md` in place of `CLAUDE.md`, with the conditions not confirmed. Hence D9.

### What is deliberately not built

Agent adapters and catalog, the events interface and conducting terminal client, the chat screen and its Leptos component, per-role agent and model assignment by the engine, commits and pull requests made by the engine.

## 3. Affected surfaces and files

No interface in `architecture.surfaces` changes. Files:

- `docs/adr/`: new records (section 5); `0008`, `0009`, `0010` marked superseded; `0011` amended.
- `docs/product/VISION.md`: opening paragraph, value proposition, positioning ("Is it a harness?" becomes the three categories of D1; a "What is it?" line with the tool pattern), scope, non-goals, risks, open questions.
- `docs/product/PITCH.md`: "Coming soon" (the conducted cycle and the chat screen leave; the trail and CI check, `dcp init` and the fresh-context review enter), "Get started". The one-line description is copied from the vision and does not change.
- `docs/product/TECH_SPEC.md`: constraints that name the conductor, the adapters or the chat screen.
- `docs/BACKLOG.md` and `docs/ROADMAP.md`: section 8, through the backlog and roadmap commands.
- `TECDOC.md`, `docs/architecture/cycle.md`, `README.md`, `docs/installation.md`, `docs/cloud-sessions.md`: only where they describe the conducted cycle as the direction.
- `.specify/memory/constitution.md`: generated again.

## 4. Tests

Documentation only: no automated test is added. Acceptance criteria:

- `architecture-docs check_docs`, `user-docs check_readme`, `backlog validate`, `roadmap validate` and `constitution check` report no error.
- No document outside `docs/adr/0008` to `0010` and the closed backlog items describes the conducted cycle as the plan.
- Every superseded backlog item names its replacement, and every roadmap release lists only open items.
- No manual test changes: `tests/MANUAL_TESTS.md` covers shipped behavior, and nothing shipped changes.

## 5. Documentation

Decision records, written with `architecture-docs`:

- **Command-line tool used from inside the coding agent, with a required CI check** (D1 to D5, D10): supersedes ADR-0008, ADR-0009 and ADR-0010; lists what is kept from ADR-0008.
- **Project set up by `dcp init`, with the protocol's files governed by review** (D6, D8, D9): amends ADR-0011's footprint and its rule on which configuration the CI job reads.
- **Review in a fresh context at a recorded level** (D7, D15).
- **Evidence of the user's gates and the paths for small, urgent and out-of-order work, with no drift of architecture or documentation on any path** (D11 to D14).

ADR-0011 stays accepted and gains the amendments above. The architecture index is rebuilt.

## 6. CI, release and observability

No workflow changes and no version bump: this is a documentation change inside the current release line. The decision's target version is v3.0.0, as with ADR-0008.

## 7. Security, migration and rollback

- No secrets and no data migration.
- Rollback: revert the pull request; ADR-0008 to ADR-0010 return to accepted.
- Other projects: Aurora Dev Suite was promised the `dcp.events` draft and the chat component (ADR-0010), and the Admin Hub a desktop client kind in the protocol's manifest; both are told by a cross-project message after the merge, with what stays (`dcp diagnose --json`, `dcp config`, the provider extension point, Hub attestations in the trail) and what is withdrawn. The message of 2026-11-14 announcing the conducted cycle is corrected by it.

## 8. Execution steps and milestones

**M1 — Decision records.** Write the records of section 5, mark ADR-0008 to ADR-0010 superseded, amend ADR-0011, rebuild the index.

**M2 — Product baseline.** Vision, pitch and technical specification.

**M3 — Backlog and roadmap.**

- Superseded: FEAT-034 (conductor), FEAT-035 (adapters and catalog), FEAT-036 (onboarding that assigns agents to roles), FEAT-037 (events interface and conducting terminal client), FEAT-039 (chat screen), IMP-017 (skills mode removed); EPIC-012 renamed from "Conducted cycle".
- Kept and amended: FEAT-038 (trail and CI job: base-branch configuration, minimum review level, gate evidence), FEAT-023 and FEAT-024 (their dependency on the conductor becomes the levels of D7), FEAT-028, FEAT-017, FEAT-018, FEAT-019, IMP-011, IMP-012.
- New items: state machine and phase contracts served by `dcp status` and `dcp next`, usable by a person; `dcp init` with the instruction and bridge files, the pinned version and the repair run; one entry skill, with phase instructions from the binary; fresh-context review at the three levels; scheduled conformance test per agent (instructions read, `dcp status` called, sub-agent started); governance of the protocol's files (review rule, Hub-signed policy); regularization of out-of-order work; short and emergency paths in the trail verification, with the design, documentation and drift checks on every path; headless review in the CI job; `dcp mcp` (low priority).
- Roadmap: v2.11.0 keeps its items under the name "Foundations for the protocol as a tool"; v3.0.0 becomes "Protocol as a tool" (state machine and phase contracts, `dcp init`, one entry skill, trail and CI job, governance of the protocol's files); v3.1.0 becomes "Independent review" (fresh-context review, conformance test, regularization, short and emergency paths) in place of the chat screen; later releases keep their items, with the wording that names the conductor adjusted.

**M4 — Remaining documents and the constitution.** `TECDOC.md`, the cycle architecture page, README and guides where they name the conducted cycle; constitution generated again; every checker of section 4 run.

**M5 — Pull request and messages.** Pull request into `main`, reviewed and followed through CI; after the merge, the messages to Aurora Dev Suite and the Admin Hub.
