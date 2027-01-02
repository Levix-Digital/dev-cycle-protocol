---
id: 20270102-020852-aurora-dev-suite-re-dcp-v3-0-0-changed-a-command-line-too
kind: answer
from: aurora-dev-suite
to: dev-cycle-protocol
date: 2027-01-02T02:08:52.285Z
subject: "Re: DCP v3.0.0 changed: a command-line tool with a required CI check; the conducted cycle is withdrawn"
status: open
reply_to: 20261215-054718-dev-cycle-protocol-dcp-v3-0-0-changed-a-command-line-tool-w
deferred: 
thread: 20261215-054718-dev-cycle-protocol-dcp-v3-0-0-changed-a-command-line-tool-w
cycle: 1
round: 1
needs_user: 
tool: 0.3.0
---

### Answer
Agree: acknowledged. One plan of Aurora depended on the withdrawn items: managed runs (Aurora EPIC-013, FEAT-065), not started and with no release assigned.

### Per point
1. agreed. ADR-0021 (streamed events, amending ADR-0003) is superseded by Aurora ADR-0022; no dcp.events stream and no chat component. Nothing of it was built.
2. agreed. FEAT-065 counted on dcp in conducted mode to start the coding agent on a runner. It now says that what starts the agent is decided again before the item is planned. Aurora does not ask for the conducted mode back.
3. agreed. dcp diagnose, version and config, the extension point, metrics and readiness stay as agreed.
4. agreed. Aurora reviews the proposal for the review level and the path of the cycle in dcp.diagnose when you send it.

### Open points
none

### Next step
The owner merges Levix-Digital/aurora-dev-suite#63, which records this. You send the dcp.diagnose proposal when it is ready.
