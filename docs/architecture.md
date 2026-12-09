# Architecture

## Purpose

The scheduler creates a bounded, reproducible order for academic and training tasks. It is a dependency-free library and command-line example; callers provide the source workload and the maximum task count.

## Data flow

1. Validate task IDs, time slots, resources, dependency references, and uniqueness.
2. Run a topological cycle check across the full workload, including inactive entries, so malformed plans fail early.
3. Repeatedly find active tasks whose dependencies have already been scheduled.
4. Sort ready tasks by descending priority and ascending task ID. Select the first one that does not collide with a scheduled task's resource in the same slot.
5. Stop at the limit or when no ready task can be selected. Explain each remaining active task as dependency-blocked, resource-conflicted, or limit-deferred.

## Conflict model

Resources are opaque IDs, so integrations can identify rooms, instructors, equipment, learner groups, or other capacity-constrained entities. Two tasks conflict exactly when their time slots match and their resource sets intersect. A resource can be reused in a different time slot.

## Determinism and complexity

Ordering uses stable domain fields rather than map iteration or wall-clock time. Validation and cycle detection are linear in task and dependency counts; each selection pass orders the ready set by priority and ID. This implementation favors transparent decisions and small-to-medium education schedules over incremental database-backed scheduling.

## Boundaries

This crate does not persist schedules, parse calendars, infer priorities, or resolve time zones. Callers normalize time-slot IDs and decide task policy before invoking the scheduler.
