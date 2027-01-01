---
id: 15
title: Gate evidence from outside the session and paths for small, urgent and out-of-order work
status: accepted
date: '2026-12-14'
version: v3.0.0
subsystems: [cycle, quality-release]
supersedes: []
superseded_by: []
amends: [11]
amended_by: [16, 18]
---

# ADR-0015: Gate evidence from outside the session and paths for small, urgent and out-of-order work

## Context

With ADR-0012 the cycle runs inside the developer's coding agent and the guarantee is the CI job of ADR-0011. Four cases were left open, and the owner decided them on 2026-12-14:

- Inside a session the agent has the shell, so it can type the approval of a user gate itself.
- A required check that costs the whole cycle for a typo, or that holds an urgent production fix, makes a team resent the protocol.
- An agent that ignores the tool can produce an hour of work out of order; the pull request is refused, and the work must not be lost.
- A developer who writes code with no coding agent is under the same required check.

The owner added one condition: none of these paths may let the architecture or the documentation drift.

## Decision

- **Gate evidence.** A user gate is proven by a person's approval outside the session. The CI job accepts as proof an approval made by a person on the platform (the approval of the pull request that carries the plan, the approval of the release environment) or an Admin Hub attestation. The local record of the answer is kept in the trail as evidence of what was said, never as proof. This amends ADR-0011.
- **Short path.** It stays for small fixes, documentation-only, test-only and typo changes. The CI job checks its conditions exactly: the size of the change, no change of interface or data, tests green.
- **Emergency path.** An urgent production fix merges with a recorded reason and a named approver, and opens a blocking item to regularize it afterwards.
- **No drift on any path.** On every path, the short and the emergency ones included, the CI job runs the design check, the documentation checks and the drift detection against the approved plans and the decision records. On the short path a change that crosses a layer, contradicts a decision record or leaves a technical document describing something else does not merge. On the emergency path it merges recorded as a finding, and the regularization must close it before the next release.
- **Regularization.** Work done out of order is never thrown away. A regularization command takes the existing work through the phases it skipped (a plan written and approved after the fact, the review in a fresh context of ADR-0014, tests, documentation) and records in the trail that it was regularized.
- **People at the terminal.** Every command works for a person with no coding agent, with readable output next to `--json`. The CI job applies to them the same way.

## Alternatives Considered

- **The approval recorded locally as proof**: no dependency on the platform, but the agent in the session can produce it.
- **No short path, one cycle for every change**: one rule to explain, but the cost on small changes turns the team against the protocol.
- **An emergency bypass with no record**: fastest, but it becomes the normal path and leaves no evidence.
- **Lighter checks on the short path (no design or documentation check)**: faster, but it is exactly where small changes erode the architecture and leave the documents behind.
- **Refuse out-of-order work and ask for it to be redone**: strict, but it wastes real work and teaches developers to avoid the tool.

## Consequences

- A gate needs the platform or a Hub to be proven; a project with neither has recorded approvals only, and the diagnosis says so.
- Small changes stay cheap, and the checks that protect the architecture and the documentation run on all of them.
- Emergency merges and regularized work are visible in the trail, so a team sees how often the cycle is bypassed.
- The regularization command and the conditions of the short and emergency paths are new backlog items, planned with the trail (FEAT-038).
- Verify: a trail whose gate has only a local record fails the CI job in a repository that requires platform approval; a short-path change that crosses a layer fails; an emergency merge leaves an open blocking item; and regularized work passes the CI job with its trail marked.
