use crenspire_backup::Backup;
use laravel::container::Inject;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::toast;
use crate::jobs::RunBackup;

#[derive(Serialize)]
struct BackupData {
    disk: String,
    path: String,
    size: u64,
    created_at: Option<Timestamp>,
}

pub async fn index(backup: Inject<Backup>) -> Page {
    let mut backups: Vec<(i64, BackupData)> = Vec::new();
    for disk in backup.list().await {
        for file in disk.backups {
            let created_at = Timestamp::from_second(file.date).ok();
            backups.push((file.date, BackupData { disk: file.disk, path: file.path, size: file.size, created_at }));
        }
    }
    backups.sort_by(|a, b| b.0.cmp(&a.0));
    let backups: Vec<BackupData> = backups.into_iter().map(|(_, data)| data).collect();

    inertia::render("admin/backups", props! { backups })
}

/// Queues a backup, which a queue worker makes.
pub async fn store() -> laravel::Result<Redirect> {
    RunBackup.dispatch().await?;
    toast("A backup has been queued. It appears here once a queue worker has made it.")?;

    Ok(Redirect::back())
}
