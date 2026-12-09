use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: String,
    pub priority: u32,
    pub active: bool,
    pub dependencies: Vec<String>,
    pub time_slot: String,
    pub resources: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnscheduledTask {
    pub id: String,
    pub reason: UnscheduledReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnscheduledReason {
    DependencyNotScheduled { dependencies: Vec<String> },
    ResourceConflict { conflicting_tasks: Vec<String> },
    LimitReached,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Schedule {
    pub scheduled_ids: Vec<String>,
    pub unscheduled: Vec<UnscheduledTask>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleError {
    InvalidLimit,
    EmptyField(&'static str),
    DuplicateId(String),
    DuplicateDependency { task: String, dependency: String },
    DuplicateResource { task: String, resource: String },
    UnknownDependency { task: String, dependency: String },
    DependencyCycle,
}

pub fn schedule(tasks: &[Task], limit: usize) -> Result<Schedule, ScheduleError> {
    if limit == 0 {
        return Err(ScheduleError::InvalidLimit);
    }

    let mut by_id = BTreeMap::new();
    for (index, task) in tasks.iter().enumerate() {
        if task.id.trim().is_empty() {
            return Err(ScheduleError::EmptyField("id"));
        }
        if task.time_slot.trim().is_empty() {
            return Err(ScheduleError::EmptyField("time_slot"));
        }
        if task.resources.is_empty() {
            return Err(ScheduleError::EmptyField("resources"));
        }
        if task
            .resources
            .iter()
            .any(|resource| resource.trim().is_empty())
        {
            return Err(ScheduleError::EmptyField("resource"));
        }
        let unique_resources: BTreeSet<_> = task.resources.iter().collect();
        if unique_resources.len() != task.resources.len() {
            let resource = task
                .resources
                .iter()
                .find(|resource| {
                    task.resources
                        .iter()
                        .filter(|candidate| *candidate == *resource)
                        .count()
                        > 1
                })
                .expect("duplicate resource exists")
                .to_string();
            return Err(ScheduleError::DuplicateResource {
                task: task.id.clone(),
                resource,
            });
        }
        if by_id.insert(task.id.as_str(), index).is_some() {
            return Err(ScheduleError::DuplicateId(task.id.clone()));
        }
    }

    for task in tasks {
        let mut dependencies = BTreeSet::new();
        for dependency in &task.dependencies {
            if dependency.trim().is_empty() {
                return Err(ScheduleError::EmptyField("dependency"));
            }
            if !dependencies.insert(dependency) {
                return Err(ScheduleError::DuplicateDependency {
                    task: task.id.clone(),
                    dependency: dependency.clone(),
                });
            }
            if !by_id.contains_key(dependency.as_str()) {
                return Err(ScheduleError::UnknownDependency {
                    task: task.id.clone(),
                    dependency: dependency.clone(),
                });
            }
        }
    }

    ensure_acyclic(tasks, &by_id)?;

    let mut scheduled = Vec::<usize>::new();
    let mut selected = BTreeSet::<String>::new();
    while scheduled.len() < limit {
        let mut ready: Vec<usize> = tasks
            .iter()
            .enumerate()
            .filter(|(index, task)| {
                task.active
                    && !scheduled.contains(index)
                    && task
                        .dependencies
                        .iter()
                        .all(|dependency| selected.contains(dependency))
            })
            .map(|(index, _)| index)
            .collect();
        ready.sort_by(|left, right| {
            tasks[*right]
                .priority
                .cmp(&tasks[*left].priority)
                .then_with(|| tasks[*left].id.cmp(&tasks[*right].id))
        });

        let next = ready
            .into_iter()
            .find(|candidate| conflicting_tasks(*candidate, &scheduled, tasks).is_empty());
        let Some(index) = next else {
            break;
        };
        scheduled.push(index);
        selected.insert(tasks[index].id.clone());
    }

    let scheduled_ids = scheduled
        .iter()
        .map(|index| tasks[*index].id.clone())
        .collect();
    let mut unscheduled: Vec<UnscheduledTask> = tasks
        .iter()
        .filter(|task| task.active && !selected.contains(&task.id))
        .map(|task| {
            let missing_dependencies: Vec<String> = task
                .dependencies
                .iter()
                .filter(|dependency| !selected.contains(*dependency))
                .cloned()
                .collect();
            let reason = if !missing_dependencies.is_empty() {
                UnscheduledReason::DependencyNotScheduled {
                    dependencies: missing_dependencies,
                }
            } else {
                let index = by_id[task.id.as_str()];
                let conflicts = conflicting_tasks(index, &scheduled, tasks);
                if !conflicts.is_empty() {
                    UnscheduledReason::ResourceConflict {
                        conflicting_tasks: conflicts
                            .into_iter()
                            .map(|conflict| tasks[conflict].id.clone())
                            .collect(),
                    }
                } else {
                    UnscheduledReason::LimitReached
                }
            };
            UnscheduledTask {
                id: task.id.clone(),
                reason,
            }
        })
        .collect();
    unscheduled.sort_by(|left, right| left.id.cmp(&right.id));

    Ok(Schedule {
        scheduled_ids,
        unscheduled,
    })
}

fn ensure_acyclic(tasks: &[Task], by_id: &BTreeMap<&str, usize>) -> Result<(), ScheduleError> {
    let mut indegree = vec![0usize; tasks.len()];
    let mut dependents = vec![Vec::new(); tasks.len()];
    for (index, task) in tasks.iter().enumerate() {
        indegree[index] = task.dependencies.len();
        for dependency in &task.dependencies {
            dependents[by_id[dependency.as_str()]].push(index);
        }
    }

    let mut ready: BTreeSet<usize> = indegree
        .iter()
        .enumerate()
        .filter_map(|(index, degree)| (*degree == 0).then_some(index))
        .collect();
    let mut visited = 0usize;
    while let Some(index) = ready.pop_first() {
        visited += 1;
        for dependent in &dependents[index] {
            indegree[*dependent] -= 1;
            if indegree[*dependent] == 0 {
                ready.insert(*dependent);
            }
        }
    }
    if visited == tasks.len() {
        Ok(())
    } else {
        Err(ScheduleError::DependencyCycle)
    }
}

fn conflicting_tasks(candidate: usize, scheduled: &[usize], tasks: &[Task]) -> Vec<usize> {
    let task = &tasks[candidate];
    scheduled
        .iter()
        .copied()
        .filter(|selected| {
            let other = &tasks[*selected];
            task.time_slot == other.time_slot
                && task
                    .resources
                    .iter()
                    .any(|resource| other.resources.contains(resource))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{ScheduleError, Task, UnscheduledReason, schedule};

    fn task(id: &str, priority: u32, slot: &str, resources: &[&str]) -> Task {
        Task {
            id: id.into(),
            priority,
            active: true,
            dependencies: Vec::new(),
            time_slot: slot.into(),
            resources: resources
                .iter()
                .map(|resource| (*resource).into())
                .collect(),
        }
    }

    #[test]
    fn schedules_by_priority_and_respects_the_limit() {
        let result = schedule(
            &[
                task("biology", 3, "mon-09", &["room-1"]),
                task("algebra", 8, "mon-10", &["room-1"]),
                task("history", 8, "mon-11", &["room-1"]),
            ],
            2,
        )
        .expect("valid schedule");
        assert_eq!(result.scheduled_ids, ["algebra", "history"]);
        assert_eq!(result.unscheduled[0].id, "biology");
        assert_eq!(
            result.unscheduled[0].reason,
            UnscheduledReason::LimitReached
        );
    }

    #[test]
    fn dependencies_override_priority_and_unavailable_prerequisites_block_work() {
        let mut advanced = task("advanced", 100, "tue-10", &["room-2"]);
        advanced.dependencies = vec!["intro".into()];
        let result = schedule(&[advanced, task("intro", 1, "tue-09", &["room-2"])], 2)
            .expect("valid dependency graph");
        assert_eq!(result.scheduled_ids, ["intro", "advanced"]);

        let mut disabled = task("disabled", 10, "wed-09", &["room-3"]);
        disabled.active = false;
        let mut follow_up = task("follow-up", 9, "wed-10", &["room-3"]);
        follow_up.dependencies = vec!["disabled".into()];
        let result = schedule(&[disabled, follow_up], 2).expect("valid inactive prerequisite");
        assert!(result.scheduled_ids.is_empty());
        assert_eq!(
            result.unscheduled[0].reason,
            UnscheduledReason::DependencyNotScheduled {
                dependencies: vec!["disabled".into()]
            }
        );
    }

    #[test]
    fn detects_room_and_instructor_conflicts_but_allows_independent_resources() {
        let result = schedule(
            &[
                task("one", 10, "thu-09", &["room-a", "instructor-x"]),
                task("two", 9, "thu-09", &["room-a", "instructor-y"]),
                task("three", 8, "thu-09", &["room-b", "instructor-z"]),
                task("four", 7, "thu-10", &["room-a", "instructor-x"]),
            ],
            4,
        )
        .expect("valid schedule");
        assert_eq!(result.scheduled_ids, ["one", "three", "four"]);
        assert_eq!(
            result.unscheduled[0].reason,
            UnscheduledReason::ResourceConflict {
                conflicting_tasks: vec!["one".into()]
            }
        );
    }

    #[test]
    fn rejects_dangling_dependencies_and_cycles() {
        let mut missing = task("task", 1, "fri-09", &["room"]);
        missing.dependencies = vec!["unknown".into()];
        assert_eq!(
            schedule(&[missing], 1),
            Err(ScheduleError::UnknownDependency {
                task: "task".into(),
                dependency: "unknown".into()
            })
        );

        let mut first = task("first", 1, "fri-09", &["room"]);
        first.dependencies = vec!["second".into()];
        let mut second = task("second", 1, "fri-10", &["room"]);
        second.dependencies = vec!["first".into()];
        assert_eq!(
            schedule(&[first, second], 2),
            Err(ScheduleError::DependencyCycle)
        );
    }

    #[test]
    fn rejects_zero_limit_and_duplicate_task_ids() {
        assert_eq!(schedule(&[], 0), Err(ScheduleError::InvalidLimit));
        assert_eq!(
            schedule(
                &[
                    task("same", 1, "fri-09", &["room"]),
                    task("same", 2, "fri-10", &["room"])
                ],
                2
            ),
            Err(ScheduleError::DuplicateId("same".into()))
        );
    }

    #[test]
    fn result_order_is_independent_of_input_order() {
        let first = task("alpha", 4, "sat-09", &["room-a"]);
        let second = task("beta", 4, "sat-09", &["room-a"]);
        let third = task("gamma", 1, "sat-10", &["room-b"]);
        let forward =
            schedule(&[first.clone(), second.clone(), third.clone()], 3).expect("valid schedule");
        let reverse = schedule(&[third, second, first], 3).expect("same workload reversed");
        assert_eq!(forward, reverse);
    }
}
