//! Explicit read-only reporting and local, unpublished fixture verification.
use crate::{
    infra::snapshot,
    ops,
    patches::{distfile, fileservice_ui, model_unlock},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub fn audit_fixtures(directory: &Path) -> Result<Value> {
    let native = std::fs::read(directory.join("MiSmartShareDLL.dll.orig"))?;
    let (unlocked, _) = distfile::patch_bytes(&native, true, false)?;
    ensure!(
        snapshot::digest(&unlocked)
            == "8fa37eb85995530042c8e9841c73f741057e766255fd3af904faaff0219e9392",
        "虚拟盘输出与审计结果不一致"
    );
    let (combined, _) = distfile::patch_bytes(&native, true, true)?;
    ensure!(
        snapshot::digest(&combined)
            == "66d7300f42641172962eca032c3e136e5f2674de6b7d79602a7c72d30b353ae4",
        "组合输出与审计结果不一致"
    );
    let (startup, _) = distfile::patch_bytes(&unlocked, false, true)?;
    ensure!(startup == combined, "单独追加启动修复与组合操作不一致");
    ensure!(
        distfile::patch_bytes(&combined, true, true)?.0 == combined,
        "重复应用不幂等"
    );
    let model = std::fs::read(directory.join("XiaomiPCManager.dll.bak"))?;
    let (model_result, changed) = model_unlock::patch_bytes(&model)?;
    ensure!(changed > 0, "没有定位到白名单方法");
    ensure!(
        snapshot::digest(&model_result)
            == "bffac4db2a180e60cb885df429b9ce5d6f33aec347cae31e0603bab69b7c1765",
        "控制中心解锁输出与既有补丁不一致"
    );
    ensure!(
        model_unlock::patch_bytes(&model_result)?.1 == 0,
        "白名单解锁不幂等"
    );
    let js = std::fs::read_to_string(directory.join("main.js.bak"))?;
    let js_result = fileservice_ui::patch_text(&js, None)?;
    ensure!(
        fileservice_ui::patch_text(&js_result, None)? == js_result,
        "文件服务入口解锁不幂等"
    );
    for method in [
        "smartshare.appSetting.getRemoteFileManagement",
        "smartshare.appSetting.setRemoteFileManagement",
    ] {
        ensure!(
            js.matches(method).count() == js_result.matches(method).count(),
            "文件服务 RPC 行为受到意外修改"
        );
    }
    Ok(
        json!({"success":true,"mode":"read-only-fixture-audit","native_output_sha256":snapshot::digest(&combined),
        "preserves_previous_unlock":true,"native_idempotent":true,"model_methods_changed":changed,
        "model_output_sha256":snapshot::digest(&model_result),"settings_gate_idempotent":true,"settings_rpc_calls_preserved":true}),
    )
}

pub fn handle_readonly_arguments() -> bool {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = arguments.first() else {
        return false;
    };
    if command != "--status-report" && command != "--audit-fixtures" {
        return false;
    }
    let run = || -> Result<()> {
        let report = if command == "--status-report" {
            PathBuf::from(arguments.get(1).context("缺少报告路径")?)
        } else {
            let index = arguments
                .iter()
                .position(|value| value == "--report")
                .context("缺少 --report")?;
            PathBuf::from(arguments.get(index + 1).context("缺少报告路径")?)
        };
        let result = if command == "--status-report" {
            Ok(json!({"success":true,"mode":"read-only-status","lines":ops::status_lines()}))
        } else {
            audit_fixtures(Path::new(arguments.get(1).context("缺少样本目录")?))
        };
        let value = match &result {
            Ok(value) => value.clone(),
            Err(error) => json!({"success":false,"error":format!("{error:#}")}),
        };
        std::fs::write(&report, serde_json::to_vec_pretty(&value)?)?;
        result.map(|_| ())
    };
    if let Err(error) = run() {
        eprintln!("{error:#}");
        std::process::exit(1);
    }
    true
}
