//! Control-center Is*Supported(static string) checks, preserving method sizes.
use crate::{
    infra::{pe::PeImage, snapshot},
    patches::camera::dotnet::metadata,
};
use anyhow::Result;
use std::path::Path;
const FEATURE: &str = "model-support";

pub fn patch_bytes(data: &[u8]) -> Result<(Vec<u8>, usize)> {
    let mut pe = PeImage::parse(data.to_vec())?;
    let methods = metadata::find_bool_string_methods(&pe, "DeviceModelConfig")?;
    let mut changed = 0;
    for method in methods {
        let code = &mut pe.data[method.code_offset..method.code_offset + method.code_size];
        let mut expected = vec![0; method.code_size];
        expected[method.code_size - 2] = 0x17;
        expected[method.code_size - 1] = 0x2a;
        if code != expected.as_slice() {
            code.copy_from_slice(&expected);
            changed += 1;
        }
    }
    Ok((pe.data, changed))
}

pub fn apply(path: &Path) -> Result<Vec<String>> {
    let before = std::fs::read(path)?;
    let (after, changed) = patch_bytes(&before)?;
    snapshot::write(path, FEATURE, &before, &after)?;
    Ok(vec![
        format!("控制中心机型白名单：本次解锁 {changed} 个方法，其他方法保持原样"),
        format!("目标：{}", path.display()),
    ])
}

pub fn status(path: &Path) -> Result<String> {
    let data = std::fs::read(path)?;
    let pe = PeImage::parse(data)?;
    let methods = metadata::find_bool_string_methods(&pe, "DeviceModelConfig")?;
    let patched = methods
        .iter()
        .filter(|method| {
            let code = &pe.data[method.code_offset..method.code_offset + method.code_size];
            code[..code.len() - 2].iter().all(|byte| *byte == 0)
                && code[code.len() - 2..] == [0x17, 0x2a]
        })
        .count();
    Ok(format!(
        "控制中心白名单：{patched}/{} 个方法已解锁",
        methods.len()
    ))
}

pub fn revert(path: &Path) -> Result<()> {
    snapshot::restore(path, FEATURE)
}
