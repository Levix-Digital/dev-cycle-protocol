---
id: 17
title: Public launch without Gedo, free for development and paid for governance
status: accepted
date: '2027-01-01'
version: v3.1.0
subsystems: [cycle, quality-release]
supersedes: []
superseded_by: []
amends: [11]
amended_by: []
---

# ADR-0017: Public launch without Gedo, free for development and paid for governance

## Context

The owner reviewed the product strategy on 2027-01-01, starting from an outside critique of the vision. It found:

- The public launch was planned with Gedo v0.5.0 or v0.6.0, although the protocol needs nothing from Gedo before v3.5.0 and every Gedo release up to those is still planned in its roadmap.
- The vision described a paid platform hosted by Levix. Aurora Dev Suite decided on 2026-11-14 that nothing is hosted by Levix and that its Community edition carries the protocol's free tier, whose terms this project defines. They were never defined.
- The protocol has no known users outside Levix. Traction is the first need; paying customers are companies.
- The full cycle asks a team to move its backlog and roadmap into the repository. The pains felt first, in repositories that already exist, are pull requests too large to review and tests weakened to pass. The checks for both were planned for v3.2.0, after the release that would attract those teams.

## Decision

- **Launch.** The public launch comes with v3.1.0 and waits for no version of Gedo. Gedo stays the way to parallel agents and joins later, as an expansion.
- **Entry at level 1.** v3.1.0 gains a level for the pull requests of an existing repository: the review in a fresh context, a size limit and protected tests, required at merge, with no backlog, roadmap or plan (FEAT-054, IMP-020). Levels 2 and 3 stay in v3.2.0 (FEAT-006).
- **The CI job verifies the contract of the repository's level**, read from the base branch, and says which level that is. This amends ADR-0011, where the job always verifies the trail of the whole cycle.
- **Free for development, commercial use included**: the whole cycle, the review and the required CI check, with no limit of repositories, people or usage.
- **Paid for the organization**: what only makes sense above one repository or one team, such as the audit report (FEAT-055), common policies, signed approvals, contracts between repositories and support. A license per seat, never per usage.
- **Pilots before the paid edition.** From v3.0.0 one or two fixed-scope paid pilots run next to the free product, and what they ask for is built first.
- **The license is decided apart.** The protocol stays proprietary with a private repository until the owner approves another text (ADJ-005).

## Alternatives Considered

- **Launch with Gedo v0.5.0 or v0.6.0, as planned**: a stronger story with parallel agents, but it ties a product that works alone to one that is not released.
- **Launch with v3.0.0**: one release earlier, but the entry would be the whole cycle, with no level for existing repositories.
- **Charge companies for any use**: simpler to explain, but a developer inside a company would need a purchase to try the protocol, which closes the way it gets in.
- **Charge for the required CI check**: the part with the clearest value, and also the reason to adopt the protocol.
- **Build the paid edition first and then launch**: revenue sooner on paper, with no evidence of what companies pay for.

## Consequences

- v3.1.0 grows: level 1, the pull request limits, the trademark (ADJ-004) and the final license (ADJ-005) come before the launch.
- Level 1 gives a weaker guarantee than the whole cycle, and its review is a claim of the developer's agent until the review runs in the CI job (FEAT-047, v3.7.0). The CI result and the public texts say so.
- The free product brings no revenue by itself; the pilots carry that risk until a paid feature exists.
- Aurora Dev Suite is told the terms of the free tier, which its Community edition uses.
- Verify: in an existing repository set at level 1, a pull request with no review, one above the size limit and one that deletes a test with no reason are stopped, and no backlog, roadmap or plan is asked for.
