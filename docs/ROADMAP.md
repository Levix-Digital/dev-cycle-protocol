# Roadmap

The releases of the product in delivery order, from the MVP onwards. Each release has a goal and the backlog items (`docs/BACKLOG.md`) it delivers; the roadmap is the only place that says which item goes into which release. Discovery starts from the open items of the current release (the first one not released), after the bugs that come first.

Each release: `## vX.Y.Z: <name>` with the fields `Status` (planned, in_progress, released), an optional `Target`, `Released` (the date, once released), `Goal` and `Items` (backlog ids separated by commas, `-` when empty). Edit this file with `plan-memory/roadmap.py` or by hand, and check it with `roadmap.py validate`.

## v2.10.0: Native engine
- **Status**: released
- **Released**: 2026-12-21
- **Goal**: Every script runs as a command of one Rust binary with exactly the same behavior, and the protocol needs no Python
- **Items**: IMP-005, BUG-005, BUG-006, BUG-003, IMP-013, BUG-008

## v2.10.1: Release approval enforced
- **Status**: released
- **Released**: 2027-01-02
- **Goal**: No release is published without the user's approval: every publishing environment has a required reviewer, checked at the release gate, and the agent never runs a publishing workflow
- **Items**: IMP-014, BUG-009, BUG-007

## v2.10.2: Security in the cycle
- **Status**: planned
- **Goal**: Security has an owner and runs in every cycle: a security role with its own skill, each risky change carries a threat model checked at gate 3, pull requests are blocked on secrets in content, invented or vulnerable dependencies and insecure code, the release candidate is attacked in a visible phase with its findings coming back as triaged bugs that hold the release gate, and vulnerabilities found after a release have a response path
- **Items**: FEAT-057, FEAT-058, FEAT-059, FEAT-021, FEAT-011, FEAT-012, FEAT-020

## v2.11.0: Foundations for the protocol as a tool
- **Status**: planned
- **Goal**: The engine binary is dcp and its printed texts name its commands, Spec Kit comes inside the dcp binary, offline, with no uv, Python, bash or PowerShell in the project, the developer always sees which phase, step and gate the protocol is on through standard status lines, and release candidates are published automatically after the merge gate
- **Items**: ADJ-001, ADJ-003, ADJ-002, IMP-011, IMP-012, FEAT-028, IMP-015

## v3.0.0: Protocol as a tool
- **Status**: planned
- **Goal**: The protocol is a command-line tool used from inside the coding agent, with a required CI check: one CI job verifies the trail of every pull request, so a change that skipped the cycle cannot be merged by any developer with any agent, on GitHub and GitLab, and a small change takes a short path verified by the same job; the dcp engine keeps the state of the cycle and serves one phase at a time, in order, to a coding agent or to a person; dcp init sets up a project in one command, with the instruction and bridge files, the pinned dcp version and the review rule for the protocol's files; the protocol's skills become one entry skill; an owner who works alone approves their own gates with a signature only they can make; and two or three developers outside Levix use it on a small project before v3.1.0 is closed
- **Items**: FEAT-040, FEAT-038, FEAT-046, IMP-018, FEAT-041, FEAT-044, FEAT-056

## v3.1.0: Public launch: fresh-context review and level 1
- **Status**: planned
- **Goal**: The protocol is launched to the public, without waiting for Gedo: a team with an existing repository starts at level 1, on its pull requests only, with a review in a fresh context, a size limit and protected tests required at merge; every review runs in a fresh context at a level recorded in the trail, a scheduled test checks each verified coding agent against the protocol, work done out of order is regularized instead of thrown away, and urgent fixes take an emergency path that is regularized afterwards, without letting the architecture or the documentation drift; its release candidate is used by three to five teams on their own repositories before the launch
- **Items**: FEAT-042, FEAT-043, FEAT-045, FEAT-052, FEAT-054, IMP-020, ADJ-004, ADJ-005

## v3.2.0: Guardrails for agent-written code
- **Status**: planned
- **Goal**: Pull requests are blocked on weakened tests and changes outside the plan, as checks of the phase contracts, plans declare the dependencies between milestones, onboarding gains levels 2 and 3, and this repository runs on the protocol itself
- **Items**: IMP-006, IMP-007, IMP-002, IMP-004, FEAT-006

## v3.3.0: Cycle feedback
- **Status**: planned
- **Goal**: Other products join the released protocol: Aurora Dev Suite reads each project's cycle state through dcp diagnose --json and its settings through dcp config, and providers join the cycle through a generic extension point; production problems come back as triaged bugs, the user's gates come with a review brief, the cycle measures itself automatically at the end of every phase and offers its metrics and a readiness score to Aurora Dev Suite, performance budgets are enforced, CI failures and new issues come back every night as triaged bugs, and each role keeps the lessons of past cycles in a LanceDB store that can live locally, in remote storage or in the repository, and a change that touches another project's contracts holds the cycle until every involved project has approved it, and every network destination of dcp is declared and opened through the Levix network gateway
- **Items**: FEAT-019, FEAT-017, FEAT-018, FEAT-013, FEAT-014, FEAT-015, FEAT-022, IMP-010, FEAT-031, FEAT-016, FEAT-032, FEAT-033, IMP-016

## v3.4.0: Platforms and infrastructure
- **Status**: planned
- **Goal**: Pull request review and the required CI check work on Bitbucket, Azure DevOps and Gitea, and the project's infrastructure as code is checked in CI and applied through the release gates
- **Items**: FEAT-001, FEAT-010

## v3.5.0: Gedo checks
- **Status**: planned
- **Goal**: With Gedo v0.4.0 enabled, the diagnosis, drift detection, design checks, review and gate 8 use Gedo's checks through its versioned --json contract, and skip them safely when a capability is missing
- **Items**: FEAT-004

## v3.6.0: Parallel work on Gedo
- **Status**: planned
- **Goal**: With Gedo v0.5.0 enabled (agent streams, local intents and gedo scope: FEAT-129, FEAT-130 and FEAT-133 there), independent milestones and specialists run in parallel on Gedo agent streams after gate 3 confirms their scopes do not overlap
- **Items**: FEAT-003, FEAT-008

## v3.7.0: Independent verification
- **Status**: planned
- **Goal**: Every phase declares whether it runs with full or isolated context, the specification and plan are reviewed before gate 3 by reviewers that never saw the conversation, against testable pass rules, a reviewer that did not run never counts as zero findings, and the review can run in the CI job, where the fresh context is verified
- **Items**: FEAT-023, FEAT-024, FEAT-025, IMP-009, FEAT-047

## v3.8.0: Living context
- **Status**: planned
- **Goal**: Documents that reference code are checked against it through Gedo entity identity, and the cycle's context comes from a curated, reviewed map of the project indexed by AnyContext
- **Items**: FEAT-026, FEAT-027
