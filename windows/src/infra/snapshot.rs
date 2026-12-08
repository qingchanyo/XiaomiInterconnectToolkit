//! Feature-owned snapshots: restoring one file never overwrites later edits silently.
use crate::install;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
struct Journal {
    schema: u32,
    feature: String,
    before_sha256: String,
    after_sha256: String,
}

pub fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

fn sidecar(path: &Path, feature: &str, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(format!(".xit-{feature}.{suffix}"));
    PathBuf::from(name)
}

pub fn write(path: &Path, feature: &str, before: &[u8], after: &[u8]) -> Result<bool> {
    ensure!(
        feature
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-'),
        "无效备份名称"
    );
    if before == after {
        return Ok(false);
    }
    let backup = sidecar(path, feature, "before.bak");
    let journal_path = sidecar(path, feature, "json");
    let before_hash = digest(before);
    let after_hash = digest(after);
    let original_hash = if journal_path.exists() {
        let journal: Journal = serde_json::from_slice(&std::fs::read(&journal_path)?)?;
        ensure!(
            journal.schema == 1 && journal.feature == feature,
            "备份记录不匹配"
        );
        ensure!(
            before_hash == journal.before_sha256 || before_hash == journal.after_sha256,
            "该文件在上次操作后又被其他工具修改，已停止以保留那些改动"
        );
        ensure!(
            digest(&std::fs::read(&backup)?) == journal.before_sha256,
            "备份校验失败"
        );
        journal.before_sha256
    } else {
        ensure!(
            !backup.exists(),
            "存在没有记录的备份，请先检查：{}",
            backup.display()
        );
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&backup)?;
        std::io::Write::write_all(&mut file, before)?;
        file.sync_all()?;
        ensure!(
            digest(&std::fs::read(&backup)?) == before_hash,
            "备份校验失败"
        );
        before_hash.clone()
    };
    // Record both acceptable states first; an interrupted replace can be safely retried.
    let journal = Journal {
        schema: 1,
        feature: feature.into(),
        before_sha256: original_hash,
        after_sha256: after_hash.clone(),
    };
    install::write_file_atomic(&journal_path, &serde_json::to_vec_pretty(&journal)?)?;
    ensure!(
        digest(&std::fs::read(path)?) == before_hash,
        "文件在备份期间发生变化，已停止"
    );
    install::write_file_atomic(path, after)?;
    ensure!(
        digest(&std::fs::read(path)?) == after_hash,
        "写回校验失败，备份保留在 {}",
        backup.display()
    );
    Ok(true)
}

pub fn restore(path: &Path, feature: &str) -> Result<()> {
    let journal_path = sidecar(path, feature, "json");
    let backup = sidecar(path, feature, "before.bak");
    let journal: Journal = serde_json::from_slice(
        &std::fs::read(&journal_path)
            .with_context(|| "没有本工具的修改记录；不会拿旧工具备份覆盖当前文件")?,
    )?;
    ensure!(
        journal.schema == 1 && journal.feature == feature,
        "备份记录不匹配"
    );
    let saved = std::fs::read(&backup)?;
    ensure!(digest(&saved) == journal.before_sha256, "备份校验失败");
    let current = digest(&std::fs::read(path)?);
    ensure!(
        current == journal.after_sha256 || current == journal.before_sha256,
        "文件在应用后又有其他改动，已拒绝整文件还原以保护这些改动"
    );
    install::write_file_atomic(path, &saved)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rollback_preserves_external_changes_by_refusing_them() {
        let root = std::env::temp_dir().join(format!(
            "xit-snapshot-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("sample.dll");
        std::fs::write(&path, b"before").unwrap();
        assert!(write(&path, "test", b"before", b"after").unwrap());
        std::fs::write(&path, b"external").unwrap();
        assert!(restore(&path, "test").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"external");
        std::fs::write(&path, b"after").unwrap();
        restore(&path, "test").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"before");
        for entry in std::fs::read_dir(&root).unwrap() {
            std::fs::remove_file(entry.unwrap().path()).unwrap();
        }
        std::fs::remove_dir(&root).unwrap();
    }
}
