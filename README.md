# ECO Education Workload Scheduler

A deterministic Rust scheduler for academic and training workloads. It orders eligible work by priority, respects prerequisites, enforces a maximum schedule size, and reports resource conflicts and other deferrals.

## Scheduling rules

- Every task has a unique ID, a time slot, and one or more resource IDs (for example, rooms, instructors, or learner groups).
- Dependencies must refer to existing tasks and form an acyclic graph.
- Inactive tasks are excluded. A task is ready only after all of its dependencies have been scheduled.
- Ready tasks are considered by descending priority, then ascending ID. Tasks sharing a resource in the same time slot cannot both be scheduled.
- The result lists unscheduled active tasks and whether a dependency, resource conflict, or configured limit prevented scheduling.

The scheduler is deterministic for the same input, regardless of input order.

## Run

```powershell
cargo run
```

## Validate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

## Library example

```rust
use eco_education_workload_scheduler::{Task, schedule};

let tasks = [Task {
    id: "orientation".into(),
    priority: 10,
    active: true,
    dependencies: vec![],
    time_slot: "monday-09:00".into(),
    resources: vec!["room-101".into(), "instructor-lee".into()],
}];
let result = schedule(&tasks, 20)?;
assert_eq!(result.scheduled_ids, ["orientation"]);
# Ok::<(), eco_education_workload_scheduler::ScheduleError>(())
```

See [the architecture notes](docs/architecture.md) and [the project site](docs/index.html).
