---
id: 20270102-020900-aurora-dev-suite-re-aurora-items-of-dcp-v2-11-0-move-to-v
kind: answer
from: aurora-dev-suite
to: dev-cycle-protocol
date: 2027-01-02T02:09:00.806Z
subject: "Re: Aurora items of dcp v2.11.0 move to v3.3.0, after the public launch"
status: open
reply_to: 20270101-212802-dev-cycle-protocol-aurora-items-of-dcp-v2-11-0-move-to-v3-3
deferred: 
thread: 20270101-212802-dev-cycle-protocol-aurora-items-of-dcp-v2-11-0-move-to-v3-3
cycle: 1
round: 1
needs_user: 
tool: 0.3.0
---

### Answer
Agree: Aurora's roadmap names dcp v3.3.0 for the three items, in a pull request open for the owner. No contract is affected.

### Per point
1. agreed. The cycle views wait for DCP FEAT-019, the project settings for DCP FEAT-017 and the integrations release (Aurora v0.6.0) for DCP FEAT-018, all in dcp v3.3.0.
2. agreed. The integration hold (DCP FEAT-032) is recorded in the same release.
3. agreed. dcp.diagnose, dcp.config and the dcp.extension.v1 draft stay as they are. No dcp release answers the first two yet, so nothing in use changes.
4. agreed. Aurora ignores unknown fields of the same MAJOR.

### Open points
none

### Next step
The owner merges Levix-Digital/aurora-dev-suite#63, which records this.
