//! Perintah console (sync, rotasi kredensial, rekonsiliasi).
//! Didaftarkan saat task terkait dikerjakan; lihat `docs/04` Bagian M.

use laravel::console::{Commands, Console, clap};

use crate::actions::credentials::reencrypt_all;
use crate::crypto::CredentialBox;

/// Enkripsi ulang seluruh kredensial integrasi dengan `APP_KEY` aktif.
#[derive(clap::Parser)]
#[command(name = "credentials:reencrypt")]
pub struct ReencryptCredentials {
    /// Verifikasi dekripsi tanpa menulis perubahan ke database.
    #[arg(long)]
    pub dry_run: bool,
}

#[laravel::console::command]
impl ReencryptCredentials {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let crypto_box = CredentialBox::from_config()?;
        let report = reencrypt_all(&crypto_box, self.dry_run).await?;

        if self.dry_run {
            console.info(format!(
                "Dry-run selesai: {} kredensial siap dienkripsi ulang ke key_version {}.",
                report.total_checked, report.active_key_version
            ));
        } else {
            console.success(format!(
                "{} dari {} kredensial diperbarui ke key_version {}.",
                report.reencrypted, report.total_checked, report.active_key_version
            ));
        }

        Ok(0)
    }
}

pub fn register(commands: &mut Commands) {
    commands.add::<ReencryptCredentials>();
}
