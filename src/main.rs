use eco_education_workload_scheduler::{Task, schedule};

fn main() {
    let tasks = [
        Task {
            id: "course-orientation".into(),
            priority: 8,
            active: true,
            dependencies: vec![],
            time_slot: "monday-09:00".into(),
            resources: vec!["room-101".into(), "instructor-lee".into()],
        },
        Task {
            id: "learner-workshop".into(),
            priority: 5,
            active: true,
            dependencies: vec!["course-orientation".into()],
            time_slot: "monday-10:00".into(),
            resources: vec!["room-101".into(), "instructor-lee".into()],
        },
    ];
    match schedule(&tasks, 10) {
        Ok(result) => {
            println!("Scheduled: {:?}", result.scheduled_ids);
            println!("Unscheduled: {:?}", result.unscheduled);
        }
        Err(error) => {
            eprintln!("schedule failed: {error:?}");
            std::process::exit(1);
        }
    }
}
