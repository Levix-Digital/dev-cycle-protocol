---
title: Design, Quality and Release
summary: The architecture style checks, test strategy and manual test runs, branching models, CI policy and releases.
code: [software-design, quality-assurance, devops-release]
---

# Design, Quality and Release

The architecture style checks, test strategy and manual test runs, branching models, CI policy and releases.

## Responsibilities

Owns how code is structured and checked, how it is tested and how it is released: the architecture style, the test strategy and manual test runs, the branching models, the CI policy, versions and release candidates.

## Structure

- `software-design/`: universal principles, style guides and `check_design` on the engine (style, core path, forbidden core imports).
- `quality-assurance/`: `manual_tests` on the engine validates `tests/MANUAL_TESTS.md`, starts release candidate runs and gates them.
- `branching` on the engine: the `integration`, `trunk` and `release-branches` models; `check_ci_policy` on the engine: workflow policy, from the files alone; `check_release_environments` on the engine (`crates/devops-release/src/release_environments.rs`): the required reviewer of the environments that hold publications, asked to GitHub through `gh`; `release_status` on the engine: versions, next candidate tag and release verification; `templates/`: CI, tag-on-merge, promote and release workflows.

## Behavior

The branching model decides where work starts, where pull requests go, which branch a release candidate is tagged on and which action of the user releases. Gate `rc` needs every manual test of the run to pass; gate 8 runs the docs, design, README and CI checks before the release gate. Both need a required reviewer on the environment of every workflow started by hand that publishes; what the platform does not confirm passes only with the user's reason.

## Interfaces

Called by the cycle in Phases 2, 4, 5, 8 to 10 and by gates `rc` and 8.

## Decisions

- [ADR-0001](../adr/0001-skills-in-the-open-skill-md-format-with-python-scripts.md): checkers as Python scripts
- [ADR-0004](../adr/0004-gedo-integration-only-through-its-command-line.md): Gedo checks join the gates only through its command line
- [ADR-0006](../adr/0006-gedo-contract-discovered-by-capability-with-safe-fallback-pe.md): a missing Gedo capability skips that check safely and is recorded as feedback
- [ADR-0011](../adr/0011-cycle-trail-in-the-repository-verified-by-one-ci-job.md): cycle trail in the repository verified by one CI job
- [ADR-0015](../adr/0015-gate-evidence-from-outside-the-session-and-paths-for-small-u.md): the CI job accepts a gate only with a person's approval on the platform or a Hub attestation, and runs the design, documentation and drift checks on every path
- [ADR-0016](../adr/0016-scope-and-order-of-the-first-release-of-the-protocol-as-a-to.md): scope and order of v3.0.0; the short path first, the emergency path, the other platforms and the Hub parts later
- [ADR-0017](../adr/0017-public-launch-without-gedo-free-for-development-and-paid-for.md): public launch with v3.1.0 without Gedo, entry at level 1 on pull requests only, free for development and paid for governance
- [ADR-0018](../adr/0018-launch-with-no-dependency-on-other-products-and-a-declared-o.md): launch with no dependency on other Levix products, outside testers in two rounds, and a declared owner who signs the gates when working alone
