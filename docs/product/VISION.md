# Dev Cycle Protocol

A development cycle for coding agents, delivered as a command-line tool with a required CI check: the `dcp` tool says which phase the work is in and checks each step deterministically, taking a request from idea to verified release with the user deciding at every gate, and one CI job refuses the merge of a change that skipped the cycle. The developer stays in the coding agent they already use, on a local machine or in a cloud session, and the cycle grows into coordinated parallel agents when the project uses Gedo. Until v3.0.0 the cycle runs as `SKILL.md` skills that the agent follows; from v3.0.0 the agent calls `dcp`, which serves one phase at a time (ADR-0012).

## Problem

Coding agents made writing code several times faster, and the bottleneck moved to everything around the code:

- **Collisions**: several agents and developers editing the same repository break each other's signatures and fight over the same files and lockfiles.
- **Architectural drift**: agents without deterministic governance cross layers, duplicate abstractions and leave the technical docs and decisions outdated within weeks.
- **Review fatigue**: agent pull requests mix refactoring, formatting and new logic in diffs too large to review safely.
- **No traceability**: nobody can show which changes went through a specification, a design check and an acceptance test.

Today each developer copes with prompts, personal checklists and manual review. Every agent works differently, nothing is checked deterministically, and the process lives in the chat instead of the repository.

## Target Users

- **Levix Digital developers (primary, now)**: build Levix products (Gedo first) with agents in several environments; want one cycle that guides them from idea to release and keeps decisions in the repository.
- **Developers and small teams using coding agents (after the public launch)**: work with Claude Code, Codex, Gemini, Copilot or similar; want structure, gates and review without adopting a platform or paying. They start at level 1, on the pull requests of a repository that already exists.
- **Companies (paid)**: need governance over many repositories: audit evidence, common policies, signed approvals and support, on top of the same engine, with the Levix Admin Hub and Aurora Dev Suite, which are separate products.

## Value Proposition

- One entry point (`/dev-cycle`, which from v3.0.0 runs `dcp status` and `dcp next`) that diagnoses the repository and says where to start; the user decides, the protocol guides and checks.
- One command to adopt it: install the binary and run `dcp init` at the repository root (ADR-0013).
- Deterministic gates (`0`, `3`, `rc`, `8`) and a merge gate instead of trusting the agent's word; from v3.0.0 the engine serves the phases in order and one required CI job verifies the trail of every pull request, so a change that skipped a phase cannot be merged, whoever wrote it and with whatever agent.
- Roles (product, planner, architect, reviewer, QA, DevOps, writers), with every review from v3.1.0 run in a fresh context at a recorded level, so the one who reviews is not the one who wrote (ADR-0014).
- Decisions, plans, backlog and roadmap as files in the repository, shared by every agent and developer.
- No lock-in to an agent or a model: plain Markdown, one portable binary, the coding agents the developer already has, any environment, GitHub and GitLab today.
- With Gedo, parallel agents per milestone over entity-level streams; without Gedo, the same cycle runs in sequence.

## Positioning

The approved customer-facing words; the pitch in `docs/product/PITCH.md` copies the one-line description from here verbatim.

- **Tagline**: The engineering process for your coding agents.
- **One-line description**: The agent writes the code. Dev Cycle Protocol makes sure it was done the right way: specification, plan, tests, review and release, with no steps skipped.
- **Is it an agent?** No. The coding agent reasons and writes the code; Dev Cycle Protocol says which phase the agent is in, what it may do next, and checks each step.
- **What is it?** A tool, in the pattern of a command-line tool with a required CI check, like Terraform or a linter. A skill is text the agent may follow; a harness is the program that runs the model; a tool is a program with its own state and rules that people and agents use. Dev Cycle Protocol is the third (ADR-0012).
- **Is it a harness?** No. It does not run the model, manage its context, call its tools or replace the coding agent's interface. The coding agent calls `dcp` the way it calls `git`.
- **For a technical audience**: a development cycle protocol for coding agents, as a command-line tool that serves the phases in order and a CI check that verifies the cycle at merge; model- and agent-agnostic.

## Business Model

Free for whoever develops, paid for the organization that governs (ADR-0017). Users come first: the protocol needs people using it before it needs revenue.

- **Free, commercial use included**: the whole cycle, the review and the required CI check, with no limit of repositories, people or usage. A developer inside a company uses it with no purchase.
- **Paid, for organizations**: what only makes sense above one repository or one team: the audit report (FEAT-055, the candidate for the first paid feature), policies common to every repository, signed approvals, contracts between repositories and support. A license per seat, as in the editions of Aurora Dev Suite, never per usage.
- **Pilots**: from v3.0.0, one or two fixed-scope paid pilots with companies run next to the free launch and decide which paid feature is built first.
- **Outside testers before the launch**: two or three developers use v3.0.0 on a small project, then three to five teams use the release candidate of v3.1.0 on their own repositories (ADR-0018).
- **Nothing hosted by Levix**: every edition runs at the customer.

The Dev Cycle Protocol and Gedo are two engines in separate repositories. Since 2026-11-14 (owner's decision) the protocol is proprietary: the source code is visible to customers only for audit, the repository is private, and binaries are published in the releases repository (ADJ-005). Versions published under MIT OR Apache-2.0 between 2026-11-07 and engine 0.46.1 stay under those licenses. The name's trademark is registered before the public launch (ADJ-004). Prices are a hypothesis until the first pilots.

## Success Metrics

- **Lead time**: median time from an approved plan (gate 3) to the merge goes down release after release; baseline measured in v2.9.0.
- **Rework after gates**: fewer than 1 in 5 pull requests needs a second review round for a blocking finding.
- **Escaped bugs**: no critical or high bug found after a release that its release candidate should have caught.
- **Zero-friction install**: every skill runs without Python or `pip install` (since v2.10.0).
- **Adoption (after the public launch)**: number of repositories with a `.dev-cycle.json`, counted only where they are public, since the protocol sends no telemetry.
- **Demand**: at least one paid pilot before the first paid feature is built.

## Scope

- **Cycle and gates**: the entry command, phases 0 to 10, gates and the merge gate, configuration in `.dev-cycle.json`; from v3.0.0 the engine's state machine and phase contracts served one phase at a time, `dcp init`, the cycle trail and one CI job that verifies it, with a path for small changes and, from v3.1.0, paths for urgent and out-of-order work, none of which let the architecture or the documentation drift (ADR-0015, ADR-0016).
- **Product and planning**: product inception, backlog with epics, roadmap of releases, versioned plans with milestones and their dependencies.
- **Pull requests and review**: the pull request as the channel, the protocol's code review, on GitHub and GitLab; Bitbucket, Azure DevOps and Gitea come later (FEAT-001).
- **Multi-agent orchestration**: every review in a fresh context (the agent's own sub-agent, a new session or the CI job); with Gedo, parallel milestones over streams and deep integration of Gedo's checks into the gates.
- **Agents and environments**: any coding agent with a shell, on a local machine, in an editor and in cloud sessions, with the instruction and bridge files `dcp init` writes for the main ones and a scheduled conformance test per verified agent; every command also works for a person at the terminal.
- **Zero-friction adoption**: execution without manual installs, onboarding in three levels, the first one on pull requests only (FEAT-054), and the public launch with v3.1.0.
- **Quality, release and documentation**: test strategy and manual test runs, branching models, CI policy, releases, living technical docs and user READMEs.
- **Memory**: plans shared by the team and each developer's session memory.

## Non-Goals

- No paid service required to use the protocol, and no gate or CI check held back for a paid edition.
- No code specific to one environment: what depends on a provider covers the main three or four.
- No AI attribution in commits, pull requests, reviews or docs (principle 9).
- No dependency on a single coding agent, and no model runtime of its own: the protocol never calls model APIs or stores model credentials.
- No parallel agents without Gedo: without it, everything runs in sequence.
- No dependency on another Levix product at the launch: Aurora Dev Suite, the Admin Hub, Gedo and AnyContext join the released protocol as improvements (ADR-0018).
- No merge with the Gedo repository: integration only through Gedo's command line with `--json`.
- Not the console or the governance hub: Aurora Dev Suite and the Levix Admin Hub are separate products. The protocol has no screen of its own.
- Not a replacement for the coding agent's interface: `dcp` never starts the agent the developer talks to (ADR-0012).

## Risks and Assumptions

- **Gedo timing**: parallel work needs Gedo v0.5.0 (local streams and agent checkouts; v0.4.0 brings only the command line) and Gedo support for the project's language (Python in v0.6.0). Mitigation: the review in a fresh context ships first, in sequence; nothing in a release depends on an unreleased Gedo version.
- **Agent and platform drift**: which instruction file each agent reads, how each one starts a sub-agent and the platform APIs change (GraphQL refused in some environments, for example). Mitigation: REST first, provider adapters behind one model, tests with recorded responses, and from v3.1.0 a scheduled conformance test against the newest version of each verified agent (ADR-0013).
- **An agent that ignores the tool**: nothing stops it locally, and the developer finds out at the pull request. Mitigation: the instruction line and bridge files, the optional session-start hook, and regularization of the work instead of redoing it (ADR-0015).
- **Process weight**: the full cycle may feel heavy for small changes. Mitigation: the short path, and onboarding in three levels (FEAT-054, FEAT-006).
- **Self-approval by a single owner**: a weaker guarantee than a second person, and a coding agent may hold the owner's platform credential. Mitigation: a signature that asks the owner every time, and a trail that says self-approved (FEAT-056).
- **Trust in a closed binary**: teams hesitate to run a closed binary from a small vendor in the pipeline that blocks their merges. Mitigation: the CI job is designed to need only read access and runs a pinned version with a verified checksum, and a source-available license is planned for the launch (ADJ-005).
- **Free use may not turn into revenue**: Mitigation: paid pilots next to the free launch, before a paid edition is built.
- **Engine distribution**: the launcher needs the engine binary of its version, downloaded from the release (network access to GitHub on first use) or built with `cargo`. Mitigation: a checksum-verified cache per version, `DEV_CYCLE_BIN` for a binary built elsewhere, and the Python environment friction it replaced is gone (IMP-005, ADR-0007).
- **Assumption**: teams will keep decisions and plans in the repository as files rather than in an external tool.

## Open Questions

- The license at the public launch: proprietary with source visible for customer audit today; the direction is a source-available license, whose text waits for counsel's review and the owner's approval (ADJ-005).
- Which paid feature comes first, and the prices; decided with the first pilots.
- Whether the native verifiers move to Rust next to Gedo; decided in an ADR once Gedo v0.4.0 exists.
