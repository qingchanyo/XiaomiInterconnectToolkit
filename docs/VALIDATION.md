# 验证说明

日期：2026-12-07；模块版本：1.0.0（实验版本）。

## 已完成

| 项目 | 结果 |
| --- | --- |
| 原厂 APK 静态分析 | 机型白名单、启动路径、依赖检查和目标方法签名已确认，见 [TARGET.md](TARGET.md) |
| 编译期 API | 使用 Maven Central 的官方 `io.github.libxposed:api:102.0.0`，并直接核对了其真实类和方法接口 |
| 本地构建 | Windows x64；Temurin JDK 21.0.13.1；Gradle 9.5.1；AGP 9.2.1；SDK 37.0；Build Tools 37.0.0 |
| 单元测试 | 14 项通过，0 失败、0 错误、0 跳过 |
| Android Lint | Debug 和 Release 均为 0 错误；各保留 1 个“存在更新版本 Gradle”的提示，构建版本已固定并验证 |
| Release 构建 | R8 压缩与资源收缩成功；保留了 Modern Xposed 入口的类名与生命周期方法 |
| APK 结构 | API 102 入口、静态作用域与模块属性通过检查；发布 APK 包含 4 个 DEX 类 |
| APK 边界 | 不含框架 API 实现、旧 Xposed 入口、JUnit、测试占位类或原生库；不申请 Android 权限，无独立 Activity、Service 或 Receiver |
| APK 签名与对齐 | APK Signature Scheme v2 / v3 验证通过，RSA 3072；zipalign 检查通过 |

单元测试使用官方 API 102 接口配合内存中的框架替身，检查包名隔离、精确签名、原方法执行与异常保留、返回值覆盖、重复加载、缺失方法与框架注册失败等行为。它们没有在手机 ART 中实际安装 Hook。

## 发布包

- 文件名：`XiaomiDistFileUnlock-1.0.0.apk`
- 大小：`11581` 字节
- APK SHA-256：`3d6d8f153b821c3c1a74be626509ee6fa6ab5be1cef8b17d7cf1d3d33021abe2`
- 签名证书 SHA-256：`576047d437bf17ffbfc689a1364623f93ba13addacdf52ec956565823bf90ba1`

签名密钥由维护者保存在本地，不包含在源码仓库或源码压缩包中。后续发布使用同一个密钥。

## 尚未完成的实机验证

尚未通过本项目直接操作手机、安装 APK、授予电脑文件权限或验证盘符挂载。因此还没有已确认成功的手机型号；静态核对样本和单元测试不能当作“全部机型实测支持”的证据。

建议实机按顺序验证：启用模块并重启后查看 `HOOK_INSTALLED`，确认出现 `WHITELIST_BYPASS`；再检查原生文件共享设置、手机授权提示和电脑存储入口。依赖或权限检查未通过时，继续定位原生组件，不能把注册 Hook 成功当作功能已可用。
