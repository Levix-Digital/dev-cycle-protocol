---
id: 12
title: Command-line tool used from inside the coding agent, with a required CI check
status: accepted
date: '2026-12-14'
version: v3.0.0
subsystems: [cycle, configuration]
supersedes: [8, 9, 10]
superseded_by: []
amends: []
amended_by: [16]
---

# ADR-0012: Command-line tool used from inside the coding agent, with a required CI check

## Context

ADR-0008 made the `dcp` engine the conductor of the cycle: it starts the coding agent of each role as a subprocess, the developer talks to `dcp` through its terminal client or its own chat screen (ADR-0010), agents are driven through adapters (ADR-0009), and the skills mode is removed with no fallback. None of it was built when the owner reviewed the direction on 2026-12-14. The review found three facts:

- The product was hard to explain. It was neither a set of skills nor a harness, the two categories people know, and it sat between them.
- A conducted cycle moves the developer's conversation out of the coding agent and into an interface of the protocol. Developers do not give up the interface of the coding agent they already use; they would use the protocol as a tool of that agent.
- A company adopts the protocol so that every developer follows it. A team where some use it and others do not ends with incomplete documentation, and the cycles of the ones who use it spend their time adding what the others left out. The conductor does not give that guarantee: a developer who never starts `dcp` is never conducted, and ADR-0011 already states that nothing stops a push of code that never went through the engine. In both designs the only wall that reaches everyone is the CI job.

The conducted cycle also carried a cost out of proportion to that gain: five agent adapters against command lines that change often, a standard (the Agent Client Protocol) with a version 2 in draft, a conformance job holding a credential for each agent, and a desktop application to build, sign and distribute.

## Decision

- The Dev Cycle Protocol is a **tool**, in the known pattern "command-line tool plus required CI check". There are three categories: a skill (text the agent may follow), a harness (the program that runs the model) and a tool (a program with its own state and rules that people and agents use, such as `git`, `gh` or `terraform`). The protocol is the third. The closest known shape is Terraform: plan, human approval, apply, a state kept in files, and a pipeline that refuses what skipped the flow.
- The `dcp` binary holds the state of the cycle, the phase contracts and the deterministic checks. One required CI job (ADR-0011) refuses the merge of a change that did not go through the cycle.
- The developer stays in the coding agent. The cycle runs from inside the coding agent the developer already uses, which calls `dcp` through the shell with `--json`, the same way it calls `git`. `dcp` never replaces the agent's interface and never starts the agent the developer talks to.
- The conducted cycle is withdrawn: no engine that starts a coding agent per role, no agent adapters or catalog, no events interface with a conducting terminal client, no chat screen, no chat component for Aurora Dev Suite, no commits and pull requests made by the engine in place of the developer's agent.
- Kept from ADR-0008:
  - A deterministic state machine in the engine keeps the position of the cycle in the repository, so a cycle can be stopped and resumed, in another session or by another agent.
  - Phase contracts are data in the engine: inputs, artifacts, done criteria, checks.
  - The engine never trusts the agent's claim of being done: only the engine's own checks pass a phase.
  - What is exclusive to the protocol lives in the binary: the instructions of each phase and the Spec Kit skills, scripts and templates (IMP-011, IMP-012).
  - The role crates and their checkers stay one crate per role with the small shared kernel; the state machine and the phase contracts live in crates of their own, and the checkers never call them.
- The phase instructions come from the binary, one phase at a time, in order: `dcp status` says where the cycle is; `dcp next` returns the current step, what it requires and its exit criteria; a phase out of the order of its path is refused. Inside a phase the agent works freely; the engine enforces the order and the gates, not how the work is done.
- The protocol's skills become one short entry skill, `/dev-cycle`, which is the manual of the tool: run `dcp status`, follow what `dcp next` returns. The role skills are no longer files the agent reads.
- The guarantee is at merge. Skipping the tool locally is possible; merging the result is not. The trail and the CI job come first in the roadmap, before anything else of this decision.
- The engine does not run models, as before: it calls no model API and stores no model credential.
- MCP is a transport, not the product. A `dcp mcp` server over the same commands may be added for agents with no shell; it changes no guarantee, since an agent also chooses whether to call an MCP tool.
- Parallel agents stay as in ADR-0005: only with Gedo.

## Alternatives Considered

- **Keep ADR-0008 (conducted cycle, one mode)**: a phase cannot start early and each role is isolated by construction, but the developer leaves the coding agent's interface, the adapters and the desktop application must be maintained against tools that change monthly, agents that exist only inside an editor are excluded, and the developer who bypasses `dcp` is still stopped only by the CI job.
- **Tool and CI check first, the conductor on top as the default experience**: one engine with two ways in; rejected because any conducted mode needs the conversation to move out of the coding agent.
- **Keep the skills and add hooks and a CI check (FEAT-029 and FEAT-030 as they were)**: close to this decision, but fourteen skills installed on each machine stay the product, and the phase text stays outside the engine's control.
- **An MCP server as the main interface (FEAT-009)**: typed tools, but one more thing to register in every agent, and no stronger than the command line.
- **A harness that calls model APIs**: rejected in ADR-0008 for reasons that still hold: it rebuilds what the coding agents already do and ties the product to model providers.

## Consequences

- The product is explained in one sentence: the agent writes the code; `dcp` is the tool that says which phase the work is in, and the CI check proves none was skipped.
- A phase can be started out of order on the developer's machine by an agent that ignores the tool. The cost is late detection, at the pull request; ADR-0015 defines how that work is regularized instead of thrown away.
- Role isolation is no longer given by construction. The review in a fresh context is decided in ADR-0014; per-role agent and model assignment by the engine is dropped.
- The protocol works wherever a coding agent has a shell: local machines, cloud sessions and editors. An agent with no shell needs the MCP transport.
- ADR-0008, ADR-0009 and ADR-0010 are superseded. ADR-0001 and ADR-0002 stay superseded; what this record keeps of them is stated above (one entry skill; one crate per role).
- Backlog: FEAT-034, FEAT-035, FEAT-036, FEAT-037, FEAT-039 and IMP-017 are replaced by the items of the protocol as a tool; FEAT-038 stays. Aurora Dev Suite keeps reading the cycle through `dcp diagnose --json` and `dcp config`; the events draft and the chat component promised in ADR-0010 are withdrawn and Aurora is told by a cross-project message.
- Verify: on the sample projects, `dcp next` refuses implementation before an approved gate 3; a pull request whose trail lacks a phase fails the CI job; and the same cycle is started in one coding agent and resumed in another with no difference in state.
