# Multi-Team Resolution Planning Architecture

## 1. Executive Summary

Phase 21 introduces governed Multi-Team Resolution Planning and Work Package Orchestration to OpsPilot:

$$\text{EVENT} \longrightarrow \text{AFFECTED ENTITIES} \longrightarrow \text{ROOT CAUSE HYPOTHESIS} \longrightarrow \text{RESOLUTION PLAN} \longrightarrow \text{WORK PACKAGE} \longrightarrow \text{TASKS} \longrightarrow \text{EVIDENCE} \longrightarrow \text{VERIFICATION} \longrightarrow \text{OUTCOME}$$

Given an operational event, its affected assets, evidence, dependencies, policies, and risks, OpsPilot determines:
- What work needs to happen
- In what sequence order (dependency graph)
- Assigned to which teams/skills
- Under what resolution strategy
- With what required verification procedures

## 2. Resolution Strategies

1. **`FASTEST_SAFE_RESOLUTION`**: Minimizes time-to-resolution by isolating immediate fault.
2. **`MINIMUM_DISRUPTION`**: Minimizes operational interruption to occupied spaces or production lines.
3. **`SLA_FIRST`**: Prioritizes task dispatches to prevent imminent SLA breach windows ($< 45$ min).
4. **`PREVENTIVE_RESOLUTION`**: Evaluates shared subsystem risk and historical recurrence to fix underlying systemic causes.

## 3. Dependency Graph & Task Decomposition

Tasks within a WorkPackage are organized as a directed acyclic graph (DAG):
- Task 1: Inspect AC-204 Drain Line (Unblocked)
- Task 2: Inspect Shared Main Riser (Blocked by Task 1)
- Task 3: Dry & Restore Floor (Blocked by Task 1)
- Task 4: Supervisor Inspection & Sign-off (Blocked by Task 2 & Task 3)

Blocked tasks are enforced deterministically and cannot start until prerequisite tasks are marked completed.

## 4. Policy & Governance Rules

- All `ResolutionPlan` proposals must pass deterministic Policy Engine rules (`POL-201`).
- Requires Supervisor Sign-Off (`APPROVE_PLAN` or `MODIFY_PLAN`) prior to execution.
- AI proposals never bypass policy controls or create unapproved execution state.
