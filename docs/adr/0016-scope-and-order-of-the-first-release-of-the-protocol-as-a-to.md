---
id: 16
title: Scope and order of the first release of the protocol as a tool
status: accepted
date: '2026-12-31'
version: v3.0.0
subsystems: [cycle, quality-release]
supersedes: []
superseded_by: []
amends: [11, 12, 13, 15]
amended_by: [18]
---

# ADR-0016: Scope and order of the first release of the protocol as a tool

## Context

ADR-0011, ADR-0012, ADR-0013 and ADR-0015 describe the protocol as a tool without saying how much of it the first release carries. Planning v3.0.0 on 2026-12-31 found four points:

- The required CI check was in v3.0.0 and the verified short path in v3.1.0. In between, a typo would need the whole cycle, the risk ADR-0015 names.
- An emergency merge opens a blocking item that only the regularization command closes, and that command is in v3.1.0.
- `dcp ci install` and the review rule were planned for five platforms; the protocol works with pull requests on two, GitHub and GitLab.
- The Admin Hub plans signed approval attestations for its v0.4.0 and is building its v0.1.0.

ADR-0012 also puts the trail and the CI job before anything else, but the job cannot know what to require before the phase contracts exist.

## Decision

- v3.0.0 is built in this order, each item with its own plan and pull request: state machine and phase contracts (FEAT-040), trail verified by the CI job (FEAT-038), short path (FEAT-046), one entry skill (IMP-018), `dcp init` (FEAT-041), governance of the protocol's files (FEAT-044). This amends the order of ADR-0012; all of them still ship together.
- The short path is verified from v3.0.0. The emergency path (FEAT-052) ships with the regularization command in v3.1.0.
- The CI job and the review rule start on GitHub and GitLab. Bitbucket, Azure DevOps and Gitea follow with the pull request adapters (FEAT-001).
- The Hub attestation and the Hub-signed policy become an item of their own (FEAT-053), planned when the Hub offers them. The trail format reserves the fields from the start.
- In v3.0.0 the trail records the level of each review; the minimum level is enforced from v3.1.0 (FEAT-042).

## Alternatives Considered

- **The five items as they were**: no change to the roadmap, but small changes would pay for the whole cycle until v3.1.0 and the release would wait for the Hub and for three platforms not supported yet.
- **The emergency path in v3.0.0 without the regularization command**: covers urgent fixes earlier, but leaves blocking items that nothing can close.
- **The trail verification first, as ADR-0012 says**: the check arrives earlier in development, but it is written against phase contracts that do not exist yet.

## Consequences

- From v3.0.0 to v3.1.0 an urgent fix that cannot wait for the cycle is merged by an administrator of the platform, outside the trail.
- Teams on Bitbucket, Azure DevOps or Gitea have no merge-time guarantee until FEAT-001 ships; the diagnosis says so.
- Until FEAT-053, a repository governed by a Hub gets the same verification as any other.
- Adding the Hub later does not change the trail format.
- Verify: in v3.0.0, a documentation-only pull request passes the CI job on the short path, and one that crosses a layer fails.
