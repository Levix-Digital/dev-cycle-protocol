---
plan_id: dev_cycle_protocol_gate_8_accepts_a_low_bug_moved_on
project: dev-cycle-protocol
title: Gate 8 accepts a low bug the user moved to a later release
kind: bug
version: 2.10.1
status: completed
author: LeviGuilherme
created_at: '2027-01-01T01:16:26'
updated_at: '2027-01-01T02:20:44'
session_id: null
tags: []
supersedes: null
superseded_by: null
parent_plan_id: null
backlog_items:
- BUG-009
milestones:
- name: Regression tests that fail
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
- name: Deferred record and triage
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
- name: Gates and messages
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
- name: Documentation and engine version
  done: true
  done_at: '2027-01-01'
  by: LeviGuilherme
status_log:
- at: '2027-01-01T01:16:26'
  by: LeviGuilherme
  status: draft
  note: Plan created
- at: '2027-01-01T01:16:27'
  by: LeviGuilherme
  status: draft
  note: Plan updated
- at: '2027-01-01T01:27:14'
  by: LeviGuilherme
  status: active
  note: Approved by the user
- at: '2027-01-01T01:27:16'
  by: LeviGuilherme
  note: Milestone 'Regression tests that fail' completed
- at: '2027-01-01T01:27:17'
  by: LeviGuilherme
  note: Milestone 'Deferred record and triage' completed
- at: '2027-01-01T01:27:19'
  by: LeviGuilherme
  note: Milestone 'Gates and messages' completed
- at: '2027-01-01T02:20:44'
  by: LeviGuilherme
  note: Milestone 'Documentation and engine version' completed
- at: '2027-01-01T02:20:44'
  by: LeviGuilherme
  status: completed
  note: All milestones completed
---

# Gate 8 accepts a low bug the user moved to a later release

Bug plan for BUG-009.

## Backlog items

### BUG-009: Gate 8 refuses a low bug the user moved to a later release
- **Severity**: medium
- **Status**: open
- **Found**: 2026-12-16, 2.10.0-rc.2
- **Plan**: -
- **Description**: dev-cycle-protocol says a low bug of the release moved on is the user's decision, and gate 8 lists the open items of the release for the user to move or finish. But with backlog.bug_deadline next_release, gate 8 reports a low bug scheduled in a later release as not triaged ('scheduled for v2.10.1; the deadline is v2.10.0') and fails, and --accept-open-bugs does not cover it, so the only way through is to keep the bug in the release or to fix it. Seen on v2.10.0 with BUG-008. The deadline should accept a bug the user moved on with a recorded reason (or gate 8 should take --accept-open-bugs for it), and the skill and docs/configuration.md should say the same thing.

## 1. Triage

- **Expected**: a `low` bug of the release can be moved on by the user (`dev-cycle-protocol/SKILL.md`, Backlog and Roadmap, **Release**). **Actual**: once it is moved, gate 8 fails with "not triaged". The documentation and the gate contradict each other.
- **Verdict**: bug, severity `medium` confirmed: the workaround is to fix the bug or leave it in the release as open.
- **Code paths**: `triage` in `crates/plan-memory/src/backlog.rs`; gates 3 and 8 in `crates/dev-cycle-protocol/src/verify_gate.rs`; `assign` in `crates/plan-memory/src/roadmap.rs`.

## 2. Reproduction

With engine 0.46.4, on a project with releases v0.1.0 and v0.2.0 and a low bug in v0.1.0: `roadmap assign BUG-001 --release v0.2.0 --move`, then `verify_gate --gate 8 --accept-open-bugs "later"`:

`BUG-001 (low) Typo: scheduled for v0.2.0; the deadline is v0.1.0`

## 3. Evidence and root cause

`triage` compares the release of the bug only with the first release not released. Moving the bug leaves no record of the user's decision, so an accepted postponement looks the same as a forgotten bug. `--accept-open-bugs` is passed only to gate 3. Gate 3 has the same defect: it reports the moved bug on every plan that is not a bug plan until the release is out.

## 4. Fix design

The decision is recorded on the bug, in the backlog, and every reader of the triage honours it:

- `roadmap assign <BUG> --release <later> --move --reason "<the user's reason>"` writes `- **Deferred**: <date>, to <version>: <reason>` on the bug.
- `triage` accepts a bug that does not block when its `Deferred` field names the release it is in now. Moving it again needs a new reason.
- Without a reason, the move still works, and warns that the gates will report the bug. The message of gates 3 and 8 shows the command with `--reason`.
- Gate 8 lists the deferred bugs with their reasons, for the known limitations of the release notes.
- A missing or invalid severity still fails. `critical`, `high` and `medium` bugs keep their rule.

**Alternative not taken**: `--accept-open-bugs` on gate 8. Gate 8 has no plan to record the reason in, so the decision would live only in the command line, and gate 3 would keep failing.

## 5. Affected surfaces and files

Command line (`roadmap assign --reason`, new and optional), backlog format (`Deferred`, optional). `backlog.rs`, `roadmap.rs`, `verify_gate.rs`; the diagnosis and `backlog summary` follow through `triage`.

## 6. Tests

Regression tests in `crates/dev-cycle/tests/bugs_first.rs`: a low bug moved with a reason passes gates 3 and 8; moved without a reason fails; moved again without a new reason fails; no severity still fails. A roadmap test for the field. Parity golden files of the changed help and messages recorded again.

## 7. Documentation

`dev-cycle-protocol/SKILL.md`, `plan-memory/SKILL.md`, `quality-assurance/SKILL.md` and `docs/configuration.md` say the same rule.

## 8. Release, migration and rollback

v2.10.1, with a new engine version. Existing backlogs stay valid. Rollback: revert the pull request; an older engine keeps the unknown field.

## 9. Execution steps and milestones

1. Regression tests that fail
2. Deferred record and triage
3. Gates and messages
4. Documentation and engine version
