//! Safe staged SteamCMD archive download and extraction with strict zip-slip,
//! symlink, entry-count, and decompression-size guards.
//!
//! Automated tests exercise extraction strictly with synthetic in-memory archives.

use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};

use anyhow::{bail, Context, Result};

#[derive(Debug, Clone, Copy)]
pub struct ArchiveLimits {
    pub max_entries: usize,
    pub max_file_bytes: u64,
    pub max_total_bytes: u64,
}

impl Default for ArchiveLimits {
    fn default() -> Self {
        Self {
            max_entries: 1024,
            max_file_bytes: 128 * 1024 * 1024,
            max_total_bytes: 512 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BootstrapProgress {
    pub stage: &'static str,
    pub bytes_downloaded: u64,
    pub bytes_total: Option<u64>,
}

/// Validates that an archive entry path is strictly relative without traversal, prefixes, or NUL.
fn validate_entry_path(raw: &Path) -> Result<PathBuf> {
    let mut clean = PathBuf::new();
    for comp in raw.components() {
        match comp {
            Component::Normal(part) => {
                if part.to_string_lossy().contains('\0') {
                    bail!("Archive entry contains embedded NUL character.");
                }
                clean.push(part);
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                bail!(
                    "Unsafe archive entry path rejected: {}",
                    raw.to_string_lossy()
                );
            }
        }
    }
    if clean.as_os_str().is_empty() {
        bail!("Archive entry resolves to an empty path.");
    }
    Ok(clean)
}

/// Extracts a ZIP archive strictly inside `staging_dir` enforcing safety limits.
pub fn safe_extract_zip(bytes: &[u8], staging_dir: &Path, limits: ArchiveLimits) -> Result<usize> {
    std::fs::create_dir_all(staging_dir).context("Failed creating staging directory")?;
    let mut archive =
        zip::ZipArchive::new(Cursor::new(bytes)).context("Invalid SteamCMD ZIP archive")?;

    if archive.len() > limits.max_entries {
        bail!(
            "Archive entry count {} exceeds safety limit {}.",
            archive.len(),
            limits.max_entries
        );
    }

    let mut total_written = 0u64;
    let mut extracted = 0usize;

    for i in 0..archive.len() {
        let entry = archive.by_index(i).context("Failed reading ZIP entry")?;
        // Reject symlinks stored in Unix mode bits.
        if let Some(mode) = entry.unix_mode() {
            if (mode & 0o170000) == 0o120000 {
                bail!("Archive symlink entry rejected: {}", entry.name());
            }
        }
        let raw_name = entry.name();
        if raw_name.starts_with('/')
            || raw_name.starts_with('\\')
            || raw_name.contains('\0')
            || raw_name.split(['/', '\\']).any(|seg| seg == "..")
            || Path::new(raw_name).is_absolute()
        {
            bail!("Unsafe ZIP path rejected: {raw_name}");
        }
        let rel = entry
            .enclosed_name()
            .ok_or_else(|| anyhow::anyhow!("Unsafe ZIP path rejected: {}", entry.name()))?;
        let clean_rel = validate_entry_path(&rel)?;
        let out_path = staging_dir.join(&clean_rel);

        if entry.is_dir() {
            std::fs::create_dir_all(&out_path)?;
            continue;
        }
        if entry.size() > limits.max_file_bytes {
            bail!(
                "Archive file '{}' ({} bytes) exceeds limit {}.",
                entry.name(),
                entry.size(),
                limits.max_file_bytes
            );
        }
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut out = std::fs::File::create(&out_path)?;
        let mut limited = entry.take(limits.max_file_bytes.saturating_add(1));
        let written = std::io::copy(&mut limited, &mut out)?;
        if written > limits.max_file_bytes {
            bail!("Decompressed ZIP entry exceeded single-file byte limit.");
        }
        total_written = total_written
            .checked_add(written)
            .ok_or_else(|| anyhow::anyhow!("Archive total byte count overflowed."))?;
        if total_written > limits.max_total_bytes {
            bail!("Archive total decompressed size exceeded safety limit.");
        }
        extracted += 1;
    }

    Ok(extracted)
}

/// Extracts a `.tar.gz` archive strictly inside `staging_dir` enforcing safety limits.
pub fn safe_extract_targz(
    bytes: &[u8],
    staging_dir: &Path,
    limits: ArchiveLimits,
) -> Result<usize> {
    std::fs::create_dir_all(staging_dir).context("Failed creating staging directory")?;
    let decoder = flate2::read::GzDecoder::new(Cursor::new(bytes));
    let mut archive = tar::Archive::new(decoder);

    let mut total_written = 0u64;
    let mut count = 0usize;
    let mut extracted = 0usize;

    for item in archive
        .entries()
        .context("Invalid SteamCMD tar.gz archive")?
    {
        count += 1;
        if count > limits.max_entries {
            bail!(
                "Archive entry count exceeds safety limit {}.",
                limits.max_entries
            );
        }
        let entry = item.context("Failed reading tar entry")?;
        let etype = entry.header().entry_type();
        if etype.is_symlink()
            || etype.is_hard_link()
            || etype.is_character_special()
            || etype.is_block_special()
            || etype.is_fifo()
        {
            bail!("Unsupported unsafe tar entry type rejected.");
        }
        let raw_path = entry.path()?.into_owned();
        let clean_rel = validate_entry_path(&raw_path)?;
        let out_path = staging_dir.join(&clean_rel);

        if etype.is_dir() {
            std::fs::create_dir_all(&out_path)?;
            continue;
        }
        if !etype.is_file() {
            continue;
        }
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut out = std::fs::File::create(&out_path)?;
        let mut limited = entry.take(limits.max_file_bytes.saturating_add(1));
        let written = std::io::copy(&mut limited, &mut out)?;
        if written > limits.max_file_bytes {
            bail!("Decompressed tar entry exceeded single-file byte limit.");
        }
        total_written = total_written
            .checked_add(written)
            .ok_or_else(|| anyhow::anyhow!("Archive total byte count overflowed."))?;
        if total_written > limits.max_total_bytes {
            bail!("Archive total decompressed size exceeded safety limit.");
        }
        extracted += 1;
    }

    Ok(extracted)
}

/// Downloads the official SteamCMD package via HTTPS (TLS verification always enabled),
/// extracts safely into a staging directory, verifies expected binary exists, and publishes
/// files into `install_dir` without deleting an existing working installation on failure.
///
/// Note: Valve does not publish a detached cryptographic checksum alongside the installer
/// URLs; callers must NOT claim cryptographic signature verification occurred.
pub async fn install_steamcmd_safe<F>(
    install_dir: &Path,
    url: &str,
    mut on_progress: F,
) -> Result<PathBuf>
where
    F: FnMut(BootstrapProgress) + Send,
{
    if !url.starts_with("https://") {
        bail!("Refusing non-HTTPS SteamCMD download URL.");
    }

    let parent = install_dir
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Invalid SteamCMD destination directory."))?;
    std::fs::create_dir_all(parent)?;

    let staging = parent.join(format!(
        ".steamcmd_staging_{}",
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::create_dir_all(&staging)?;

    let cleanup = |dir: &Path| {
        let _ = std::fs::remove_dir_all(dir);
    };

    on_progress(BootstrapProgress {
        stage: "Downloading official SteamCMD archive…",
        bytes_downloaded: 0,
        bytes_total: None,
    });

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .context("Failed building HTTPS client")?;

    let mut resp = match client
        .get(url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
    {
        Ok(r) => r,
        Err(err) => {
            cleanup(&staging);
            return Err(err).context("Failed downloading SteamCMD");
        }
    };

    let content_len = resp.content_length();
    let max_archive_bytes = 256 * 1024 * 1024u64;
    if let Some(len) = content_len {
        if len > max_archive_bytes {
            cleanup(&staging);
            bail!("SteamCMD archive size ({len} bytes) exceeds safety limit.");
        }
    }

    let mut downloaded: Vec<u8> = Vec::new();
    while let Some(chunk) = match resp.chunk().await {
        Ok(c) => c,
        Err(err) => {
            cleanup(&staging);
            return Err(err).context("SteamCMD download interrupted");
        }
    } {
        if downloaded.len() as u64 + chunk.len() as u64 > max_archive_bytes {
            cleanup(&staging);
            bail!("SteamCMD download exceeded maximum archive size.");
        }
        downloaded.extend_from_slice(&chunk);
        on_progress(BootstrapProgress {
            stage: "Downloading official SteamCMD archive…",
            bytes_downloaded: downloaded.len() as u64,
            bytes_total: content_len,
        });
    }

    on_progress(BootstrapProgress {
        stage: "Extracting safely into staging directory…",
        bytes_downloaded: downloaded.len() as u64,
        bytes_total: content_len,
    });

    let staging_for_extract = staging.clone();
    let extract_res = tokio::task::spawn_blocking(move || {
        #[cfg(target_os = "windows")]
        {
            safe_extract_zip(&downloaded, &staging_for_extract, ArchiveLimits::default())
        }
        #[cfg(not(target_os = "windows"))]
        {
            safe_extract_targz(&downloaded, &staging_for_extract, ArchiveLimits::default())
        }
    })
    .await;

    match extract_res {
        Ok(Ok(_)) => {}
        Ok(Err(err)) => {
            cleanup(&staging);
            return Err(err);
        }
        Err(err) => {
            cleanup(&staging);
            return Err(anyhow::anyhow!("Extraction task panicked: {err}"));
        }
    }

    let exe_name = if cfg!(target_os = "windows") {
        "steamcmd.exe"
    } else {
        "steamcmd.sh"
    };
    let staged_exe = staging.join(exe_name);
    if !staged_exe.is_file() {
        cleanup(&staging);
        bail!("Extracted archive did not contain expected {exe_name}.");
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(&staged_exe) {
            let mut perms = meta.permissions();
            perms.set_mode(perms.mode() | 0o111);
            let _ = std::fs::set_permissions(&staged_exe, perms);
        }
    }

    // Publish into install_dir cleanly without wiping existing unrelated files or broken installs until ready.
    std::fs::create_dir_all(install_dir)?;
    for entry in std::fs::read_dir(&staging)? {
        let entry = entry?;
        let dest = install_dir.join(entry.file_name());
        if dest.is_dir() {
            let _ = std::fs::remove_dir_all(&dest);
        }
        std::fs::rename(entry.path(), &dest).or_else(|_| {
            std::fs::copy(entry.path(), &dest)?;
            Ok::<(), std::io::Error>(())
        })?;
    }
    cleanup(&staging);

    let final_exe = install_dir.join(exe_name);
    if !final_exe.is_file() {
        bail!("SteamCMD publish completed but {exe_name} was not found.");
    }
    Ok(final_exe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut zw = zip::ZipWriter::new(&mut cursor);
            for (name, data) in entries {
                zw.start_file(*name, SimpleFileOptions::default()).unwrap();
                zw.write_all(data).unwrap();
            }
            zw.finish().unwrap();
        }
        cursor.into_inner()
    }

    #[test]
    fn zip_extraction_accepts_valid_and_rejects_traversal_and_oversized() {
        let tmp = tempfile::tempdir().unwrap();
        let good = make_zip(&[("steamcmd.exe", b"MZ-fake")]);
        let count =
            safe_extract_zip(&good, &tmp.path().join("ok"), ArchiveLimits::default()).unwrap();
        assert_eq!(count, 1);
        assert!(tmp.path().join("ok").join("steamcmd.exe").is_file());

        let evil = make_zip(&[("../escape.txt", b"pwn")]);
        assert!(
            safe_extract_zip(&evil, &tmp.path().join("bad1"), ArchiveLimits::default()).is_err()
        );
        assert!(!tmp.path().join("escape.txt").exists());

        let abs = make_zip(&[("/etc/passwd", b"x")]);
        assert!(
            safe_extract_zip(&abs, &tmp.path().join("bad2"), ArchiveLimits::default()).is_err()
        );

        let big = make_zip(&[("huge.bin", &[0u8; 2048])]);
        assert!(safe_extract_zip(
            &big,
            &tmp.path().join("bad3"),
            ArchiveLimits {
                max_entries: 10,
                max_file_bytes: 512,
                max_total_bytes: 1024,
            }
        )
        .is_err());

        assert!(safe_extract_zip(
            b"not a zip",
            &tmp.path().join("bad4"),
            ArchiveLimits::default()
        )
        .is_err());
    }
}
