//! Run library maintenance tasks as jobs on the shared queue.

use std::sync::Arc;

use muzik_core::paths::Paths;
use muzik_runner::library_tasks::{LibraryRequest, LibraryTask};
use muzik_runner::{Jobs, job_id};

use crate::LibraryTaskArgs;

pub fn run(task: LibraryTask, args: &LibraryTaskArgs) -> anyhow::Result<()> {
    run_with(&Paths::user(), task, args)
}

fn run_with(paths: &Paths, task: LibraryTask, args: &LibraryTaskArgs) -> anyhow::Result<()> {
    let jobs = Arc::new(Jobs::open(paths)?);
    let id = jobs.library(&request(task, args)?)?;
    println!("Queued {} as {}.", task.title(), job_id(id));
    if args.queue_only {
        return Ok(());
    }
    crate::jobs::drain(&jobs)
}

fn request(task: LibraryTask, args: &LibraryTaskArgs) -> anyhow::Result<LibraryRequest> {
    Ok(LibraryRequest {
        task,
        dry_run: args.dry_run,
        config: args
            .config
            .as_deref()
            .map(std::path::absolute)
            .transpose()?,
    })
}
