//! Native phone-drive guard and the audited PC file-server startup repair.
use crate::infra::{bytes, pe::PeImage, snapshot};
use anyhow::{Context, Result, bail, ensure};
use std::path::Path;

pub const TARGET_DLL: &str = "MiSmartShareDLL.dll";
const FEATURE: &str = "distfile";
const LOG: &[u8] = b"[dist_file] current device unsupport distfile";
const STARTUP_OFFSET: usize = 0x41e104;
const STARTUP_OLD: &[u8] = &[
    0xff, 0x15, 0x46, 0xa2, 0x21, 0x00, 0x48, 0x8b, 0x10, 0x48, 0x8b, 0xc8, 0xff, 0x12,
];
const STARTUP_NEW: &[u8] = &[
    0xb2, 0x01, 0x48, 0x8d, 0x0d, 0xd3, 0xbe, 0x40, 0x00, 0xe8, 0x2e, 0x00, 0x00, 0x00,
];
const AUDITED_HASHES: &[&str] = &[
    "9a9a222f6507722996a43c0067db12c77bf0ae68df9b68b920345901cccde04e",
    "8fa37eb85995530042c8e9841c73f741057e766255fd3af904faaff0219e9392",
    "eced8dcc36e1678da966c13913c7132a85c04929698cb78c4269d7b72ba53e6a",
    "66d7300f42641172962eca032c3e136e5f2674de6b7d79602a7c72d30b353ae4",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Guard {
    offset: usize,
    target_rva: u32,
    patched: bool,
}

fn displacement(data: &[u8], offset: usize) -> Option<i32> {
    Some(i32::from_le_bytes(
        data.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

fn locate_guard(pe: &PeImage) -> Result<Guard> {
    let logs = bytes::find_all(&pe.data, LOG);
    ensure!(logs.len() == 1, "虚拟盘日志锚点不唯一或不存在，已拒绝修改");
    let log_rva = pe.offset_to_rva(logs[0]).context("日志 RVA 无法定位")?;
    let text = pe.section_named(".text").context("缺少 .text 段")?;
    let start = text.raw_pointer as usize;
    let end = start
        .checked_add(text.raw_size as usize)
        .context("代码段溢出")?;
    let code = pe.data.get(start..end).context("代码段越界")?;
    let mut refs = Vec::new();
    for p in 0..code.len().saturating_sub(6) {
        if matches!(code[p], 0x48 | 0x4c) && code[p + 1] == 0x8d && code[p + 2] & 0xc7 == 0x05 {
            let rva = text.virtual_address + p as u32;
            if (rva as i64 + 7 + displacement(code, p + 3).unwrap() as i64) == log_rva as i64 {
                refs.push(rva);
            }
        }
    }
    ensure!(refs.len() == 1, "虚拟盘日志引用不唯一，已拒绝修改");
    let reference = refs[0];
    let low = (reference.saturating_sub(text.virtual_address) as usize).saturating_sub(512);
    let high = (reference - text.virtual_address) as usize;
    let mut candidates = Vec::new();
    for q in low..high {
        let rva = text.virtual_address + q as u32;
        let (length, relative, patched) = if code.get(q..q + 2) == Some(&[0x0f, 0x85]) {
            (6, displacement(code, q + 2), false)
        } else if code.get(q) == Some(&0xe9) && code.get(q + 5) == Some(&0x90) {
            (5, displacement(code, q + 1), true)
        } else {
            continue;
        };
        let Some(relative) = relative else {
            continue;
        };
        let target = rva as i64 + length + relative as i64;
        if target <= reference as i64 || target > u32::MAX as i64 {
            continue;
        }
        let Some(target_offset) = pe.rva_to_offset(target as u32) else {
            continue;
        };
        if target_offset >= 5 && pe.data.get(target_offset - 5) == Some(&0xe9) {
            candidates.push(Guard {
                offset: start + q,
                target_rva: target as u32,
                patched,
            });
        }
    }
    ensure!(
        candidates.len() == 1,
        "虚拟盘守卫候选数量为 {}，已拒绝猜测补丁点",
        candidates.len()
    );
    Ok(candidates[0])
}

pub fn startup_supported(data: &[u8]) -> bool {
    AUDITED_HASHES.contains(&snapshot::digest(data).as_str())
}

pub fn patch_bytes(
    data: &[u8],
    unlock_drive: bool,
    repair_startup: bool,
) -> Result<(Vec<u8>, Vec<String>)> {
    ensure!(unlock_drive || repair_startup, "没有选择操作");
    if repair_startup {
        ensure!(
            startup_supported(data),
            "启动修复仅支持已审计的 6.0.2.30 DLL；其他版本可单独使用虚拟盘解锁"
        );
        ensure!(
            data.get(STARTUP_OFFSET - 4..STARTUP_OFFSET) == Some(&[0x85, 0xff, 0x74, 0x0e]),
            "启动开关判断与审计版本不同"
        );
    }
    let mut pe = PeImage::parse(data.to_vec())?;
    let mut log = Vec::new();
    if unlock_drive {
        let guard = locate_guard(&pe)?;
        if guard.patched {
            log.push("手机虚拟盘机型守卫：已经解锁，保留现有修改".into());
        } else {
            let rva = pe
                .offset_to_rva(guard.offset)
                .context("守卫 RVA 无法映射")?;
            let relative = guard.target_rva as i64 - (rva as i64 + 5);
            let relative = i32::try_from(relative).context("守卫跳转范围溢出")?;
            pe.data[guard.offset] = 0xe9;
            pe.data[guard.offset + 1..guard.offset + 5].copy_from_slice(&relative.to_le_bytes());
            pe.data[guard.offset + 5] = 0x90;
            log.push(format!("手机虚拟盘：已解锁，文件偏移 0x{:X}", guard.offset));
        }
    }
    if repair_startup {
        match pe.data.get(STARTUP_OFFSET..STARTUP_OFFSET + 14) {
            Some(code) if code == STARTUP_OLD => {
                pe.data[STARTUP_OFFSET..STARTUP_OFFSET + 14].copy_from_slice(STARTUP_NEW);
                log.push("文件服务启动：已补上 HandleEnable(true)，保留用户开关判断".into());
            }
            Some(code) if code == STARTUP_NEW => {
                log.push("文件服务启动修复：已经生效，未重复修改".into())
            }
            _ => bail!("启动调用指令与已审计版本不匹配"),
        }
        ensure!(
            startup_supported(&pe.data),
            "修复输出 SHA256 不在已审计集合中"
        );
    }
    Ok((pe.data, log))
}

pub fn apply(path: &Path, unlock_drive: bool, repair_startup: bool) -> Result<Vec<String>> {
    ensure!(
        path.file_name().and_then(|n| n.to_str()) == Some(TARGET_DLL),
        "目标必须是 MiSmartShareDLL.dll"
    );
    let before = std::fs::read(path)?;
    let (after, mut log) = patch_bytes(&before, unlock_drive, repair_startup)?;
    if snapshot::write(path, FEATURE, &before, &after)? {
        log.push("已验证备份并一次性写入 DLL，原有其他字节保持不变".into());
    }
    log.push(format!("目标：{}", path.display()));
    Ok(log)
}

pub fn revert(path: &Path) -> Result<()> {
    snapshot::restore(path, FEATURE)
}

pub fn status(path: &Path) -> Result<String> {
    let data = std::fs::read(path)?;
    let pe = PeImage::parse(data.clone())?;
    let drive = locate_guard(&pe)
        .map(|guard| {
            if guard.patched {
                "已解锁"
            } else {
                "未解锁"
            }
        })
        .unwrap_or("结构未识别");
    let startup = if startup_supported(&data) {
        if data.get(STARTUP_OFFSET..STARTUP_OFFSET + 14) == Some(STARTUP_NEW) {
            "已修复"
        } else {
            "可修复"
        }
    } else {
        "版本未审计"
    };
    Ok(format!("手机虚拟盘：{drive} | 文件服务启动：{startup}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_stub_uses_audited_object_and_enable_function() {
        assert_eq!(STARTUP_NEW.len(), STARTUP_OLD.len());
        assert_eq!(&STARTUP_NEW[..2], &[0xb2, 1]); // DL = true
        assert_eq!(
            0x41ed04i64 + 9 + displacement(STARTUP_NEW, 5).unwrap() as i64,
            0x82abe0
        );
        assert_eq!(
            0x41ed04i64 + 14 + displacement(STARTUP_NEW, 10).unwrap() as i64,
            0x41ed40
        );
    }
    #[test]
    fn refuses_unknown_binaries_before_modifying_them() {
        let data = vec![0x90; 256];
        assert!(patch_bytes(&data, true, true).is_err());
        assert!(patch_bytes(&data, false, true).is_err());
    }
}
