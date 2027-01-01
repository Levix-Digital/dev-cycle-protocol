---
id: 18
title: Launch with no dependency on other products and a declared owner for the gates
status: accepted
date: '2027-01-01'
version: v3.0.0
subsystems: [cycle, quality-release]
supersedes: []
superseded_by: []
amends: [15, 16]
amended_by: []
---

# ADR-0018: Launch with no dependency on other products and a declared owner for the gates

## Context

ADR-0017 set the public launch at v3.1.0. Reviewing the roadmap on 2027-01-01 found:

- About 25 items stood between today and the launch. Three of the ten in v2.11.0 serve Aurora Dev Suite only (FEAT-017, FEAT-018, FEAT-019), which the owner places after the protocol, and no item of v3.0.0 or v3.1.0 needs them.
- Nobody outside Levix has used the protocol. v2.10.0 runs as skills, a format v3.0.0 replaces, and has no required CI check.
- ADR-0015 accepts a gate only with a person's approval on the platform or a Hub attestation. A person who works alone has neither: GitHub does not let the author of a pull request approve it, and required reviewers of an environment exist only in public repositories on the Free, Pro and Team plans. The coding agent often holds that person's platform credential, so an approval through the API would not prove a person either.

## Decision

- **The launch depends on no other Levix product.** FEAT-017, FEAT-018 and FEAT-019 move from v2.11.0 to v3.3.0. Integrations join the released protocol as improvements.
- **Spec Kit inside the binary stays before the launch** (IMP-011 and IMP-012, v2.11.0): a new user installs no uv, Python or PowerShell.
- **Formats are ready to grow.** The trail and every JSON reply carry a schema version and accept new kinds of step and optional fields from v3.0.0, so what comes after the launch breaks no project in use.
- **Outside testers in two rounds.** Two or three developers use v3.0.0 on a small project, for installation, stability and the whole cycle. Three to five teams use the release candidate of v3.1.0 on their own repositories, for level 1. The launch follows the second round.
- **Declared owner** (FEAT-056, v3.0.0). `.dev-cycle.json` declares the owners and their public keys. An owner who works alone approves their own gates with `dcp approve`, a signature that asks for a passphrase or a hardware key every time. The CI job verifies it and accepts it as proof, next to the two of ADR-0015, and the trail says self-approved. With more than one person it is off unless the team turns it on. The same signature names the approver of the emergency path (FEAT-052, v3.1.0).

This amends ADR-0015 (a third proof of a gate) and ADR-0016 (v3.0.0 gains FEAT-056).

## Alternatives Considered

- **Keep the items of Aurora Dev Suite before the launch**: Aurora moves sooner, but every user waits for features only Aurora reads.
- **Spec Kit inside the binary after the launch**: a nearer launch, but the first experience asks for uv and Python.
- **Testers on v2.10.0 now**: feedback sooner, on a format about to be replaced.
- **The owner's approval through a comment or a label on the platform**: no key to keep, but an agent with the owner's credential can write it.
- **A privileged mode in the binary that skips the gates**: simple, but it leaves no proof and the agent can call it.
- **No gates for a person who works alone**: nothing to build, and the cycle loses its meaning for the first users.

## Consequences

- v2.11.0 goes from ten items to seven, and v3.0.0 from six to seven.
- Aurora Dev Suite waits for v3.3.0 to read `dcp diagnose`, to change settings and to join the cycle; it is told.
- Self-approval is a weaker guarantee than a second person; the trail and the CI result say so.
- The owner keeps a key and can lose it; recovery is settled in the plan of FEAT-056.
- Verify: no item of v2.11.0, v3.0.0 or v3.1.0 needs a release of another Levix product; and in a project with one person, a gate signed by the owner passes the CI job marked as self-approved, while one approved with the platform credential alone fails.
