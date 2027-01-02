---
name: environment
description: Machines, cloud and CI: versions, blocked hosts, setup quirks. Read when a command, install or network call fails or behaves differently between machines.
updated: 2027-01-02
---

- 2027-01-01: Cloud sessions have a gh CLI that serves only `gh api` (REST); `gh pr`, `gh release` and GraphQL are refused.
- 2026-11-14: In cloud sessions, deleting a remote branch through the session's Git proxy is refused (HTTP 403); leftover branches are deleted by the owner on GitHub.
- 2026-11-14: Spec Kit commands that install or upgrade (speckit_setup init, check, upgrade, specify integration ...) need uv and network access to github.com; run specify as `uvx --from git+https://github.com/github/spec-kit.git@<version> specify ...` with the version pinned in .dev-cycle.json.
- 2026-11-14: `specify integration switch` drops the executable bit on .specify/scripts/bash/*.sh; restore it (`chmod +x`, or `git update-index --chmod=+x`) before committing.
- 2026-11-14: A cloud session whose repository source is still listed under the old name `ai-code-agent-skills` cannot push to `Levix-Digital/dev-cycle-protocol` (the Git proxy authorizes by name, HTTP 403), so `dcp-integrations` fails on this project's own inbox. Run it with `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0='url.https://github.com/Levix-Digital/ai-code-agent-skills.insteadOf' GIT_CONFIG_VALUE_0='https://github.com/Levix-Digital/dev-cycle-protocol'` exported; GitHub redirects the old name.
- 2026-12-21: In cloud sessions the Git proxy refuses tag pushes (HTTP 403) and GitHub GraphQL is refused, so `release_status verify` and `pr_sync resolve` fail there; release candidate tags are pushed from the owner's machine and a release is checked through the REST API (`gh api repos/<owner>/<repo>/releases`).
- 2027-01-01: The cloud proxy refuses `repos/<repo>/environments` (HTTP 403), so gates `rc` and `8` cannot verify the required reviewer there. Run them from the owner's machine (`gh` signed in), where the check works. Past approvals are readable: `gh api repos/<repo>/actions/runs/<promote run>/approvals`.
