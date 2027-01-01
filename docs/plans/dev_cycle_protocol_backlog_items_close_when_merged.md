---
plan_id: dev_cycle_protocol_backlog_items_close_when_merged
project: dev-cycle-protocol
title: Backlog items close when the change is merged
kind: bug
version: 2.10.1
status: completed
author: LeviGuilherme
created_at: '2027-01-01T01:16:27'
updated_at: '2027-01-01T02:20:54'
session_id: null
tags: []
supersedes: null
superseded_by: null
parent_plan_id: null
backlog_items:
- BUG-007
milestones:
- name: Regression tests that fail
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
- name: Items stay open when the plan completes
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
- name: close-merged command and close_on setting
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
- name: Gates and diagnosis
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
- name: Documentation and engine version
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
status_log:
- at: '2027-01-01T01:16:27'
  by: LeviGuilherme
  status: draft
  note: Plan created
- at: '2027-01-01T01:16:27'
  by: LeviGuilherme
  status: draft
  note: Plan updated
- at: '2027-01-01T02:20:46'
  by: LeviGuilherme
  status: active
  note: Approved by the user
- at: '2027-01-01T02:20:47'
  by: LeviGuilherme
  note: Milestone 'Regression tests that fail' completed
- at: '2027-01-01T02:20:49'
  by: LeviGuilherme
  note: Milestone 'Items stay open when the plan completes' completed
- at: '2027-01-01T02:20:51'
  by: LeviGuilherme
  note: Milestone 'close-merged command and close_on setting' completed
- at: '2027-01-01T02:20:52'
  by: LeviGuilherme
  note: Milestone 'Gates and diagnosis' completed
- at: '2027-01-01T02:20:54'
  by: LeviGuilherme
  note: Milestone 'Documentation and engine version' completed
- at: '2027-01-01T02:20:54'
  by: LeviGuilherme
  status: completed
  note: All milestones completed
---

# Backlog items close when the change is merged

Bug plan for BUG-007.

## Backlog items

### BUG-007: Backlog items closed as done before the pull request merges
- **Severity**: medium
- **Epic**: EPIC-001
- **Status**: open
- **Found**: 2026-11-14, levix-website delivery, cross-project message of 2026-11-14
- **Plan**: -
- **Description**: check_milestone marks a plan completed as soon as every milestone is checked (update_plan_status does the same when the plan is set to completed), and sync_plan_items then closes the plan's backlog items as done. Milestones are checked during implementation, before the pull request merges and before the release or deploy is verified, so docs/BACKLOG.md says an item is done while its change is still in review; projects restore the backlog by hand and close the item in a follow-up pull request. The item should close only when its change is merged (the merge gate) or, where the cycle verifies a deploy, when that verification passes; until then it stays in_progress with the plan. Seen by levix-website on 2026-11-14.

## 1. Triage

- **Expected**: an item is done when its change is merged, or when its deploy is verified in projects that verify one. **Actual**: it is done when the last milestone is checked, on the work branch. Reported by levix-website.
- **Verdict**: bug, severity `medium` confirmed: the backlog says something untrue while the pull request is in review, and projects repair it by hand.
- **Code paths**: `sync_plan_items` in `crates/plan-memory/src/backlog.rs`, called by `check_milestone`, `update_plan_status` and `save_plan`.

## 2. Reproduction

With engine 0.46.4, on branch `fix/x`, never merged: promote BUG-002, save the plan as active with two milestones and check both. Output: `Backlog: BUG-002 closed as done (plan completed).`

## 3. Evidence and root cause

`sync_plan_items` maps the plan status `completed` directly to closing the items. It never looks at Git, and nothing else in the engine closes items after a merge.

## 4. Fix design

- A completed plan leaves its items `in_progress`, and the message says they close after the merge.
- New command `backlog close-merged`: it closes the items whose plan is `completed` on the work base (the plan file is read from the remote branch of the work base with plain Git, falling back to the local branch). It works with squash merges and on any Git host. `--ref "PR #N"` adds the pull request to the closing note.
- Deploys: the protocol has no deploy check of its own today. A project that verifies deploys sets `backlog.close_on` to `deploy` (default `merge`); `close-merged` then closes only with `--deployed "<evidence>"`.
- The closing edit goes in the next commit that reaches the work base (the next change or the release preparation), so no pull request is needed only for it.
- Items merged and not closed yet do not count as open blocking bugs in gates 3 and 8 or in the diagnosis, with `close_on: merge`; they are listed with the command that closes them.

**Alternatives not taken**: closing in `pr_sync gate-merge`, which runs before the merge, so a refused merge would leave the same untrue state; asking the platform for the pull request state, which ties the backlog to a Git host.

## 5. Affected surfaces and files

Command line (`backlog close-merged`, new), configuration (`backlog.close_on`, new). Behaviour change: completing a plan no longer closes its items. `backlog.rs`, `backlog_cli.rs`, `project_config.rs`, `verify_gate.rs`, `onboard.rs`, `inspect_project.rs`.

## 6. Tests

Regression: checking the last milestone on a branch leaves the item `in_progress`. `close-merged` closes nothing before the merge, closes after a merge commit and after a squash merge, and with `deploy` requires the evidence. Gate 3 is not blocked by a merged bug. Parity golden files that show the closing recorded again.

## 7. Documentation

`plan-memory/SKILL.md` (linked items, Phase 10), `dev-cycle-protocol/SKILL.md` (Phase 7 and Closing), `docs/configuration.md`.

## 8. Release, migration and rollback

v2.10.1, with a new engine version. Items already closed stay closed. Rollback: revert the pull request.

## 9. Execution steps and milestones

1. Regression tests that fail
2. Items stay open when the plan completes
3. close-merged command and close_on setting
4. Gates and diagnosis
5. Documentation and engine version
