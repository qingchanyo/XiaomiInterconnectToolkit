# XiaomiInterconnectToolkit · 小米互联工具箱

一个项目同时维护 Windows 电脑管家工具和 Android 文件服务解锁模块。

**[下载 EXE / APK / 完整源码（Releases）](https://github.com/qingchanyo/XiaomiInterconnectToolkit/releases)**

| 组件 | 用途 | 源码 |
| --- | --- | --- |
| Windows 独立 EXE | 整合 MiPCM_GUI 2.0.9 的功能与 6.x 解锁，追加文件服务启动恢复修复 | [windows](windows/) |
| Android APK | Modern Xposed API 102；解除手机端分布式文件服务机型白名单 | [app](app/) |

安装包只放在 Releases。Windows 工具不需要安装 Python；手机模块仍需 Root 及支持 Modern API 102 的框架。

## Windows 工具

沿用 MiPCM_GUI 的 Rust/Slint 界面，保留地区伪装、设备伪装、音频广播与 Wi-Fi 路由、鼠标快捷键、安装/卸载及超级小爱功能，并加入：

- 文件服务设置入口解锁（main.js）。
- 控制中心机型白名单解锁（仅匹配 static bool(string) 的 Is*Supported 方法）。
- 手机存储虚拟盘机型守卫解锁。
- 文件服务启动恢复修复，与虚拟盘解锁在同一个 MiSmartShareDLL.dll 中完成，也可单独追加启动修复。

启动恢复修复只支持已审计的 **6.0.2.30** 原版及已知解锁文件。它在保存开关为开启时调用原程序的 HandleEnable(true)，再初始化共享；关闭状态的判断保留。其他版本不会套用固定偏移。

**使用：**从托盘完全退出电脑管家，运行 EXE，选择需要的操作，完成后重新打开管家。打开工具本身只检查状态。新增操作会创建独立、校验过的备份；“撤销本工具修改”恢复到本工具首次修改该文件前的状态，不会自动拿旧的 .orig 文件覆盖。后续被其他工具修改过的文件会拒绝整文件撤销。

手机虚拟盘入口解锁不等于授权完成，仍需手机组件支持和本人授权。升级电脑管家、运行其他覆盖文件的补丁后需重新核对。

详见 [Windows 构建及验证说明](windows/README.md)。Windows 部分基于 [Higanoneko/MiPCManager_Patch v2.0.9](https://github.com/Higanoneko/MiPCManager_Patch/tree/v2.0.9)，遵循 GPL-3.0 并保留上游署名。

## Android 手机模块 XiaomiDistFileUnlock

用于小米 / Redmi 手机的 **Modern Xposed API 102** 模块，解除设备互联中分布式文件服务的手机机型白名单，供小米电脑管家访问手机存储。现有包名、版本和签名保持，APK 与原 1.0.0 一致。

已有用户确认文件共享开关和电脑端手机存储入口出现；完整读写兼容性仍需结合具体系统组件验证。模块不自动同意访问授权。

## 适用范围

- 已 Root，并安装支持 **libxposed Modern API 102** 的框架；仅支持旧 Xposed API 82/93 或 Modern API 100/101 的框架不适用。
- 手机已安装 `com.milink.service`，不同系统中可能叫“设备互联”“互联互通服务”或“投屏”。
- 已静态核对的组件版本：**18.2.4.1.2611101027**。该版本只把设备代号 `xuanyuan` 放进文件服务白名单。
- 模块不再限制小米 / Redmi 的具体型号。其他组件版本仅在目标类、方法签名仍然一致时尝试加载；不代表所有 MIUI / HyperOS 版本都具备此功能。
- 手机安全中心、MiTrustService、电脑管家、网络连接及文件访问授权仍需满足原有条件。只有机型白名单被解除，缺少原有能力的手机不会因此获得完整功能。

## 下载和使用

1. 下载上方 APK，或在项目的 [Releases](https://github.com/qingchanyo/XiaomiInterconnectToolkit/releases) 获取 APK 及 SHA-256 校验文件，然后安装 APK。
2. 在支持 API 102 的框架管理器中启用 **小米手机文件服务解锁**。
3. 作用域只保留 **设备互联 / 互联互通服务 / 投屏（`com.milink.service`）**。框架应允许该包的相关进程加载模块。
4. 重启手机，使模块在设备互联初始化之前加载。
5. 解锁手机，确认系统的互联及文件共享开关已开启。保持电脑管家连接，再从电脑尝试访问手机存储。
6. 手机若出现文件访问授权提示，由本人确认允许，然后检查电脑中的手机存储入口。

没有桌面图标或独立设置页面；启用状态由框架管理器控制。若同时安装了其他修改文件服务检查的模块，请避免重复 Hook 同一个方法。

## 工作原理

入口是 `onPackageReady()`，在目标应用创建 `Application` 之前注册一个精确 Hook：

```text
com.xiaomi.dist.file.service.permission.DistFilePermissionSwitchUtil
    .isDeviceInWhitelist(android.content.Context) -> true
```

白名单方法原本的设备代号缓存与日志仍会执行，模块只把它正常返回的布尔结果改为 `true`。原始 `isDistFileEnabled()` 仍继续检查依赖组件。模块同时请求取消该工具类相关调用者以及已核对启动 Runnable 的 ART 内联优化，使白名单 Hook 有机会覆盖已经编译的启动路径；这些调用者的逻辑和返回值保持原样。

模块不会自动授予电脑文件权限，不伪装全局机型，不修改系统 APK，不写 Windows 注册表，不负责修复电脑端文件服务的开机状态同步问题。APK 不申请任何 Android 权限，没有网络通信、遥测、后台轮询或远程配置。

## 查看是否生效

在框架日志中搜索 `XiaomiDistFileUnlock`，也可以在已经配置好的 ADB 环境执行：

```sh
adb logcat -s XiaomiDistFileUnlock
```

| 日志 | 含义 |
| --- | --- |
| `MODULE_LOADED` | 模块已进入某个目标进程 |
| `HOOK_INSTALLED` | 找到了精确的方法并注册了 Hook；这不等于手机文件服务已经可用 |
| `WHITELIST_BYPASS` | 手机实际执行过白名单检查，模块已将该检查放行 |
| `UNSUPPORTED_TARGET` | 类或方法签名与已核对版本不同，本次没有安装 Hook |
| `INSTALL_FAILED` | 框架未能注册 Hook |
| `DEOPTIMIZE_WARNING` / `STARTUP_CALLER_UNAVAILABLE` | 部分内联调用者未能取消优化，可能影响启动路径；需要结合实际授权结果判断 |

有 `WHITELIST_BYPASS` 但仍无盘符时，继续检查安全中心的文件授权支持、MiTrustService 版本、系统文件共享设置及电脑端驱动。这个模块不会把这些依赖检查一律改为通过。

停用或卸载模块后重启手机，原有机型判断会恢复。系统可能保留先前由原生流程产生的开关或授权状态；需要时可在系统互联设置里自行关闭文件共享。不要清除系统互联应用数据来代替停用模块。

## 从源码构建

需要 JDK 17 或 21、Android SDK Platform 37.0、Build Tools 37.0.0。编译 SDK 37 是官方 API 102 库的构建要求，不代表手机必须运行 Android 17。通过 Android Studio 配置 SDK，或在不提交的 `local.properties` 中设置 `sdk.dir`。

```powershell
.\gradlew.bat --no-daemon :app:testDebugUnitTest :app:lintDebug :app:assembleDebug
```

Linux / macOS 对应使用 `./gradlew`。Debug 包有独立的 `.debug` 包名，不能覆盖正式版；它仅用于开发验证。正式版和 Debug 版也不要同时在框架中启用。

正式版签名由维护者自己的密钥完成。设置以下四个环境变量后构建：

| 环境变量 | 用途 |
| --- | --- |
| `XDFU_KEYSTORE` | 签名密钥库绝对路径 |
| `XDFU_STORE_PASSWORD` | 密钥库密码 |
| `XDFU_KEY_ALIAS` | 密钥别名 |
| `XDFU_KEY_PASSWORD` | 私钥密码 |

```powershell
.\gradlew.bat --no-daemon -PrequireReleaseSigning=true :app:assembleRelease
```

输出在 `app/build/outputs/apk/release/`。未提供签名变量时，普通 `assembleRelease` 只生成未签名包；发布时必须使用上述强制签名参数。密钥及密码不上传 GitHub，后续版本应使用同一个密钥，才能覆盖升级。

## 源码和依赖

- [模块入口](app/src/main/java/io/github/qingchanyo/xiaomidistfileunlock/FileUnlockModule.java)
- [目标方法解析](app/src/main/java/io/github/qingchanyo/xiaomidistfileunlock/WhitelistTarget.java)
- [Hook 与日志](app/src/main/java/io/github/qingchanyo/xiaomidistfileunlock/WhitelistHookInstaller.java)
- [目标 APK 分析记录](docs/TARGET.md)
- 编译期依赖：[libxposed API 102.0.0](https://github.com/libxposed/api)，Apache-2.0；API 由框架提供，不打入模块 APK。
- 测试依赖：JUnit 4.13.2（EPL-1.0）及其 Hamcrest 依赖，仅用于本地和 CI 测试。

Android 模块源码使用 [MIT License](LICENSE)；Windows 工具源码使用 [GPL-3.0](windows/LICENSE)。Gradle Wrapper 等第三方组件的许可见 [第三方说明](THIRD_PARTY_NOTICES.md)。不包含小米原厂 APK、DEX 或被修改的厂商 DLL；与小米官方无关。
