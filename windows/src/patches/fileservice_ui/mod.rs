//! Unlock the remote-file settings gate without changing its RPC behavior.
use crate::infra::snapshot;
use anyhow::{Context, Result, bail, ensure};
use regex::Regex;
use std::path::Path;

const FEATURE: &str = "fileservice-ui";
const MARKER: &str = "/*XIT_REMOTE_FILE_MANAGER*/h=!0";
const GATE: &str = r"h=Boolean\([A-Za-z_$][\w$]*&&function\([^)]*\)\{var [A-Za-z_$][\w$]*;[^}]*?\.tabs\.deviceConnect[^}]*?\.features\.includes\([^)]*\)\)\}\([A-Za-z_$][\w$]*,[A-Za-z_$][\w$]*\.RemoteFileManager\)\)";

pub fn patch_text(text: &str, baseline: Option<&str>) -> Result<String> {
    ensure!(
        text.contains("RemoteFileManager"),
        "该页面不包含文件服务功能"
    );
    if text.matches(MARKER).count() == 1 {
        return Ok(text.into());
    }
    let regex = Regex::new(GATE)?;
    let gates: Vec<_> = regex.find_iter(text).collect();
    if gates.len() == 1 {
        return Ok(regex.replacen(text, 1, MARKER).into_owned());
    }
    ensure!(gates.is_empty(), "文件服务门控不唯一，拒绝修改");
    if let Some(baseline) = baseline {
        let originals: Vec<_> = regex.find_iter(baseline).collect();
        if originals.len() == 1 {
            let gate = originals[0];
            let prefix: String = baseline[..gate.start()]
                .chars()
                .rev()
                .take(64)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            let suffix: String = baseline[gate.end()..].chars().take(64).collect();
            let previous = format!("{prefix}h=!0{suffix}");
            if text.matches(&previous).count() == 1 {
                return Ok(text.replacen(&previous, &format!("{prefix}{MARKER}{suffix}"), 1));
            }
        }
    }
    bail!("文件服务门控未识别；旧补丁已修改时需保留同版本 main.js.bak，不能用任意 h=!0 猜测已解锁")
}

fn baseline(path: &Path) -> Option<String> {
    let gate = Regex::new(GATE).ok()?;
    for suffix in [".bak", ".orig.bak"] {
        let mut name = path.as_os_str().to_os_string();
        name.push(suffix);
        if let Ok(value) = std::fs::read_to_string(std::path::PathBuf::from(name))
            && gate.is_match(&value)
        {
            return Some(value);
        }
    }
    None
}

pub fn apply(path: &Path) -> Result<Vec<String>> {
    let before = std::fs::read(path)?;
    let text = std::str::from_utf8(&before).context("main.js 不是 UTF-8")?;
    let after = patch_text(text, baseline(path).as_deref())?;
    let changed = snapshot::write(path, FEATURE, &before, after.as_bytes())?;
    Ok(vec![
        if changed {
            "文件服务入口已解锁；原有开关和访问授权流程保留"
        } else {
            "文件服务入口已经解锁"
        }
        .into(),
        format!("目标：{}", path.display()),
    ])
}

pub fn revert(path: &Path) -> Result<()> {
    snapshot::restore(path, FEATURE)
}

pub fn status(path: &Path) -> Result<&'static str> {
    let text = std::fs::read_to_string(path)?;
    if text.contains(MARKER) {
        return Ok("已解锁");
    }
    let next = patch_text(&text, baseline(path).as_deref())?;
    // A bare h=!0 was found only through the same-version backup context.
    if next.len() == text.len() + MARKER.len() - "h=!0".len() {
        Ok("已由旧工具解锁")
    } else {
        Ok("未解锁")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const OLD: &str = "h=Boolean(f&&function(e,t){var n;return!0===(null===(n=Lb(e).tabs.deviceConnect)||void 0===n?void 0:n.features.includes(t))}(f,Bb.RemoteFileManager))";
    #[test]
    fn does_not_treat_an_unrelated_true_expression_as_success() {
        assert!(patch_text("RemoteFileManager;h=!0;unrelated", None).is_err());
        let source = format!("const feature='RemoteFileManager';prefix,{OLD},suffix");
        let legacy = source.replace(OLD, "h=!0");
        let fixed = patch_text(&legacy, Some(&source)).unwrap();
        assert!(fixed.contains(MARKER));
        assert_eq!(patch_text(&fixed, None).unwrap(), fixed);
    }
}
