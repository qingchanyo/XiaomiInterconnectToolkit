# 小米互联工具箱 · Windows

本组件以 Higanoneko 的 [MiPCManager_Patch v2.0.9](https://github.com/Higanoneko/MiPCManager_Patch/tree/5f7f3dbb30325ac20ad62ef5fb5461e6fc4ca07c) 为基础，沿用 Rust/Slint 界面和既有功能。Windows 源码及新增实现遵循 [GNU GPL v3](LICENSE)。仓库根目录的 Android 模块保持原有 MIT License。

## 功能

| 功能 | 行为 |
| --- | --- |
| 地区伪装 | 兼容 XCN 与 GeoOverride；写入所需的用户及 SYSTEM 回退配置 |
| 设备伪装 | 原有 msimg32.dll 代理、预设及自定义机型 |
| 音频流转 | 原有无线/有线广播及 Wi-Fi 本地路由修复 |
| 鼠标快捷键 | 原有中键、右键及两个侧键支持 |
| 安装与卸载 | 保留电脑管家、小米互联、超级小爱及 MiDrop Ext 管理 |
| 文件服务入口 | 精确解除 main.js 的 RemoteFileManager 渲染门控，不更改 RPC 和授权逻辑 |
| 控制中心 | 按元数据定位 DeviceModelConfig.Is*Supported 的 static bool(string) 方法，等长改写 IL |
| 手机存储虚拟盘 | 动态定位 DistFileBusinessMgr 的唯一日志引用及守卫跳转 |
| 文件服务启动恢复 | 在已审计 6.0.2.30 中将单独 StartServer 调用替换为已有 HandleEnable(true)，保留前置开关判断 |

工具启动时只读取状态。新增文件操作要求先完全退出管家，不会强制终止 dist_service 等系统互联服务。原有功能只在对应按钮被点击后执行其组件关闭策略。

“手机存储虚拟盘”默认在受支持文件上同时追加启动修复，两项变更在内存中完成后一次写回。已经用过旧解锁补丁也可继续应用，已存在的守卫修改保留。其他版本可以单独进行动态虚拟盘解锁，固定偏移的启动修复会拒绝未知文件。

## 备份与撤销

新增功能使用 `.xit-<功能>.before.bak` 和 `.xit-<功能>.json` 独立记录：

- 保存操作前的完整文件并校验 SHA256。
- 先写临时文件，再使用 Windows ReplaceFileW 原子替换，不预先删除原 DLL。
- “撤销本工具修改”只恢复到本工具首次修改该文件前的状态；`.orig`、`.bak`、`.orig.bak` 等旧工具备份不被覆盖。
- 已被其他工具继续修改的文件会拒绝整文件还原。不要通过删除记录来强制还原。
- 本工具未修改的旧补丁不会凭空生成可撤销记录。

鼠标快捷键的还原仅撤销已知的鼠标映射片段，不使用整份旧 main.js 覆盖，避免影响文件服务入口。

修改官方 DLL 会使原有 Authenticode 签名校验失效；工具不伪造签名。升级管家或其他补丁覆盖文件后，需重新核对兼容性。

## 构建

需要 Windows x64、Rust 1.100.1 与 Visual Studio C++ Build Tools / Windows SDK。工具链版本与 Cargo.lock 已固定，图标和代理 DLL 全部随仓库提供。

```powershell
cargo test --locked --all-features
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo build --locked --release --no-default-features --features gui --bin MiPCM_GUI
```

运行输出 `target/release/MiPCM_GUI.exe`，发布时命名为 `XiaomiInterconnectToolkit-<版本>-windows-x64.exe`。这是一个原生 EXE，不会在运行时下载和执行补丁脚本。

图标保存在 `assets/` 和 `src/ui/MiPCManager.png`，两个代理 DLL 位于 `src/patches/device/dlls/msimg32.dll` 和 `src/patches/ai/dlls/userenv.dll`。构建直接使用这些本地资源，没有上游资源下载步骤或资源哈希校验。界面使用 Windows 系统字体，不重新分发 MiSans 字体。

发布打包执行 `python tools/package_release.py`：EXE 从本地构建输出读取，已有 Android 1.0.0 APK 从本项目的本地 Git 历史读取；浅克隆或需要使用其他本地 APK 时，可传入 `--android-apk <文件路径>`。打包过程没有网络请求，也不生成校验文件。

## 只读验证

```powershell
MiPCM_GUI.exe --status-report status.json
MiPCM_GUI.exe --audit-fixtures <本地样本目录> --report fixture-report.json
```

样本目录需要 `MiSmartShareDLL.dll.orig`、`XiaomiPCManager.dll.bak`、`main.js.bak`。验证仅在内存中生成候选结果并检查已知哈希，不修改样本和安装文件。厂商样本不进入仓库和 Releases。

`--preview` 展示无操作回调的界面样例，不应用任何补丁。CI 的无管理员清单测试产物只用于本地界面检查，不作为正式 EXE 发布。

正式 Release 仅由包含 `[release-toolkit]` 的 main 分支发布提交触发，所有检查通过后才上传 EXE、Android APK 和完整源码。

## 1.0.0 验证记录

- Windows x64 CI：56 项测试通过，2 项需要未公开厂商样本的测试跳过；格式检查、Clippy 和正式 EXE 构建通过。
- 本机私有 6.0.2.30 原版备份只读验证通过：控制中心定位到 6 个目标方法；虚拟盘及启动修复组合输出与此前审计的 SHA256 一致，重复应用不再改变输出，文件服务 RPC 调用保留。
- 无操作回调的界面预览已检查新增区域、原有功能、安装及卸载区域的显示。
- 这些验证不包含在本次发布过程中重新应用补丁、重启电脑或手机实际文件读写测试。鼠标快捷键等上游功能仍依赖其版本特征匹配，不能识别的版本会拒绝修改。
