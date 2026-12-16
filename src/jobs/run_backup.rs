use crenspire_backup::{Backup, RunOptions};
use laravel::container::Inject;
use laravel::queue::{Queueable, job};
use serde::{Deserialize, Serialize};

/// Makes a backup of the databases and files, as `backup:run` does. The admin backups page
/// queues it.
#[derive(Queueable, Serialize, Deserialize)]
pub struct RunBackup;

#[job]
impl RunBackup {
    async fn handle(self, backup: Inject<Backup>) -> laravel::Result<()> {
        backup.run(RunOptions::default()).await?;

        Ok(())
    }
}
