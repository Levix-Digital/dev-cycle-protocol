---
plan_id: dev_cycle_protocol_release_gate_verifies_the_publishing_environments_have_a_required_reviewer
project: dev-cycle-protocol
title: Release gate verifies the publishing environments have a required reviewer
kind: feature
version: 2.10.1
status: completed
author: LeviGuilherme
created_at: '2026-11-13T21:18:21'
updated_at: '2027-01-01T22:24:01'
session_id: null
tags: []
supersedes: null
superseded_by: null
parent_plan_id: null
backlog_items:
- IMP-014
milestones:
- name: Check and command
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
- name: Gates rc and 8
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
- name: Rules and documentation
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
- name: Versions and pull request
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
status_log:
- at: '2026-11-13T21:18:21'
  by: LeviGuilherme
  status: draft
  note: Plan created
- at: '2027-01-01T22:01:40'
  by: LeviGuilherme
  status: draft
  note: Plan updated
- at: '2027-01-01T22:03:54'
  by: LeviGuilherme
  status: active
  note: Approved by the user
- at: '2027-01-01T22:18:03'
  by: LeviGuilherme
  note: Milestone 'Check and command' completed
- at: '2027-01-01T22:18:05'
  by: LeviGuilherme
  note: Milestone 'Gates rc and 8' completed
- at: '2027-01-01T22:18:08'
  by: LeviGuilherme
  note: Milestone 'Rules and documentation' completed
- at: '2027-01-01T22:24:01'
  by: LeviGuilherme
  note: Milestone 'Versions and pull request' completed
- at: '2027-01-01T22:24:01'
  by: LeviGuilherme
  status: completed
  note: All milestones completed
---

# Release gate verifies the publishing environments have a required reviewer

Plan for the backlog items below (`dev-cycle-protocol` Phases 1 and 2).

## Backlog items

### IMP-014: Release gate verifies the publishing environments have a required reviewer
- **Priority**: high
- **Found**: 2026-11-13, Mirror releases run (PR #104)
- **Description**: devops-release asks for the release environment with the user as required reviewer and says the agent never runs promote.yml, but nothing verifies it: check_ci_policy only sees 'environment:' in the workflow file, and on 2026-11-13 the release environment of this repository had no reviewer, so Mirror releases (and a promotion) ran with no approval, started by the agent. (1) A check through the GitHub API (repos/{repo}/environments/{name}) that every environment used by a workflow that publishes a release or creates a release tag has at least one required reviewer; missing or empty is an error at the rc gate and in check_ci_policy when a token is available, a warning otherwise. (2) The rule that the agent never runs promote.yml covers every workflow that publishes a release, including mirror-releases.yml: the agent hands the user the command.

## 1. Goal and decisions

A final release is published only after a person approves it. The protocol asks for it in prose (`devops-release`: the `release` environment with the user as required reviewer; the agent never runs `promote.yml`), but nothing checks it. On 2026-11-13 this repository's `release` environment had no reviewer and the agent started Mirror releases. This plan turns the rule into a check at the two release gates and widens it to every publishing workflow.

State on 2027-01-01: the promotion of v2.10.0 waited for an approval by the owner, so the `release` environment of this repository held that run. The check keeps it that way.

- **D1: The check reads the environment on the platform.** `check_ci_policy` only sees `environment:` in the file. The new check asks the GitHub API (`repos/{repo}/environments/{name}`) for a protection rule of type `required_reviewers` with at least one reviewer. Anyone who can read the repository can read it.
- **D2: It runs at gate `rc` and at gate `8`.** Gate 8 is the last step before the promotion, so a check at `rc` alone could be stale by then. A missing environment or reviewer is an error in both. `check_ci_policy` stays a check of files only, with no network, and its golden files do not change. This differs from the backlog item, which also asked for the error there; gate 8 already runs both, so the protection is the same.
- **D3: What cannot be verified does not pass by itself.** With no `gh`, no sign-in, a refused call or an environment name that is an expression, the gate fails, says why and shows the settings page to look at. It passes only with `--accept-unverified-approval "<the user's reason>"`, given by the user, as `--accept-open-bugs` works at gate 3. The gate prints the reason as a warning and the agent copies it into the notes of the candidate's run. This differs from the backlog item, which asked for a warning only. Two cases need it: cloud sessions, where the proxy refuses the environments API, and private repositories on the GitHub Free, Pro and Team plans, where required reviewers do not exist.
- **D4: What needs an approver.** Publishing workflows are divided by what starts them:
  - **By hand** (`promote.yml`, `mirror-releases.yml`): `workflow_dispatch` in a workflow that creates a release tag, or that publishes a release and has no `push` trigger. Each job that tags or publishes must name an environment, or need a job that does. No environment is an error.
  - **Automatic** (`engine.yml` on a merge, `release.yml` on a candidate tag, `tag-on-merge.yml`): the merge or the candidate is their gate (IMP-015), so no environment is asked for. They are listed in the output. If one names an environment, that environment is checked too.

  The draft failed every publishing workflow with no environment, which would have blocked this repository because of `engine.yml` and `release.yml`.
- **D5: The agent never starts nor approves a publication.** The rule changes from "never runs the promote workflow" to: never starts a workflow that publishes a release or creates a release tag (promote, mirror, engine or release by dispatch), and never approves a run waiting in an environment. It hands the user the command or the link.
- **Known limit**: when the agent works with the owner's own GitHub credentials, the platform cannot tell them apart. The reviewer stops a publication that nobody approved; D5 is what forbids the agent from approving it. An approval only the owner can make is FEAT-044 and the signature of v3.0.0, not this patch.
- **Without Spec Kit**: one command and one gate check, so the detail stays in this plan (gate 3 shows its usual warning).

## 2. Design (`software-design`)

- `crates/devops-release/src/release_environments.rs` (new): classifies the workflows (D4), reads each job's `environment:` (a string or `name:`) and `needs:`, queries each environment once and returns the findings. The platform call sits behind a small trait, so tests feed canned answers.
- `check_ci_policy.rs`: `load_workflows`, the publishing patterns and the parsed jobs become visible inside the crate and are reused, not copied. Its output does not change.
- `parse_remote` moves from `pr_providers` to `kernel`, because `devops-release` cannot depend on `dev-cycle-protocol`. The repository comes from `origin`; a GitHub Enterprise host is passed with `--hostname`.
- Command `devops-release check_release_environments [--dir D]`, exit code 1 on errors:
  - `✅ release: approved by LeviGuilherme (promote.yml, mirror-releases.yml)`
  - `❌ release: no required reviewer (promote.yml); add one in Settings > Environments > release`
  - `❌ mirror-releases.yml: job 'mirror' publishes with no environment`
  - `❌ release: could not be verified (HTTP 403)`
  - `ℹ️ engine.yml, release.yml: start on a merge or a candidate tag; no approver asked for`
- `verify_gate` calls it for `rc` and `8` when the project has `.github/workflows`. With no publishing workflow, or on GitLab, it prints one line and does not block.

## 3. Affected surfaces and files

New command, new option `--accept-unverified-approval` of `verify_gate`, new lines in the output of gates `rc` and `8`. Files: `crates/devops-release/src/{release_environments,check_ci_policy,lib}.rs`, `crates/dev-cycle-protocol/src/{verify_gate,pr_providers}.rs`, `crates/kernel/src`, `crates/dev-cycle/src/main.rs`, the skills and documents of section 5, `Cargo.toml` and `engine-version` (0.47.0), `.claude-plugin/plugin.json` (2.10.1). `mirror-releases.yml` and `promote.yml` already name the environment and do not change.

## 4. Tests (`quality-assurance`)

- **Unit**, with canned answers: a user or a team as reviewer passes; no rules, only a wait timer, an empty reviewer list and a missing environment (404) fail; a refused call, no `gh` and an expression as name are "not verified"; an environment shared by two workflows is queried once.
- **Classification**, on this repository's five workflows and the templates: promote and mirror by hand, engine, release and tag-on-merge automatic; a job covered through `needs`; a publishing job outside the environment fails.
- **Gates**: `rc` and `8` fail on each error, and pass with `--accept-unverified-approval` showing the reason; an empty reason is refused.
- **Parity**: new cases for the command with a stubbed `gh`; golden files of gates `rc` and `8` change only for fixtures that have workflows, and the diff is reviewed in the pull request. `check_ci_policy` golden files stay equal.
- **Manual**: MT-RC-004 gains a step: remove the reviewer in the sample repository, expect gates `rc` and `8` to fail, put it back and expect them to pass.

## 5. Documentation (`architecture-docs`, `user-docs`)

`devops-release/SKILL.md` and `dev-cycle-protocol/SKILL.md` (D5, the command, the gate tables and the option), `README.md` (gates), `docs/maintaining.md` (the reviewer is a prerequisite the gates verify; the same rule for Mirror releases), `docs/cloud-sessions.md` (what to do where the API is refused), `docs/architecture/quality-release.md`, and the header of `templates/promote.yml`.

## 6. CI, release and observability (`devops-release`)

No workflow change. The check runs at the gates, not in CI. Patch release v2.10.1 with engine 0.47.0, and the last item of that release: BUG-007 and BUG-009 are merged.

After the merge: the Engine workflow publishes 0.47.0; the owner pushes the tag `v2.10.1-rc.1`; the candidate's manual tests run; gates `rc` and `8`; the owner promotes and approves. Once v2.10.1 is published, a message through `dcp-integrations` tells every project in the registry that uses the protocol to update to it, as the owner asked on 2027-01-01.

## 7. Security, migration and rollback

A read-only call with the user's own `gh` session; no new secret. Projects whose environment has no reviewer start failing gates `rc` and `8`: that is the intended change, and the message names the setting to fix. Rollback: revert the pull request.

## 8. Execution steps and milestones

1. Check and command: classification, API query, `check_release_environments`, unit and parity tests.
2. Gates: `rc` and `8` call it, with `--accept-unverified-approval`; golden files recorded.
3. Rules and documentation: D5 in both skills, the documents of section 5, the manual test step.
4. Versions and pull request: engine 0.47.0, product 2.10.1, full checks.
