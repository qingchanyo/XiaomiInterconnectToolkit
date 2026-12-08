# XiaomiInterconnectToolkit · 小米互联工具箱

Android 手机模块和 Windows 电脑管家工具分别放在对应目录中。

**[下载 EXE / APK / 完整源码（Releases）](https://github.com/qingchanyo/XiaomiInterconnectToolkit/releases)**

| 目录 | 组件与用途 | 使用和构建说明 |
| --- | --- | --- |
| [android/](android/) | XiaomiDistFileUnlock：Modern Xposed API 102 手机模块，解除分布式文件服务的手机机型白名单 | [Android 说明](android/README.md) |
| [windows/](windows/) | 小米互联工具箱：整合 MiPCM_GUI 2.0.9、电脑管家 6.x 解锁及文件服务启动修复 | [Windows 说明](windows/README.md) |

## 项目结构

```text
android/                 Android 工程、Gradle Wrapper、测试、文档与验证脚本
windows/                 Windows 工程、Rust/Slint 界面、补丁与打包脚本
.github/workflows/       两个平台各自的自动构建流程
```

构建时先进入对应平台目录。Android Studio 打开 `android/`；Windows 工具按 `windows/README.md` 中的步骤构建。

## 使用提示

- Windows 工具是独立 EXE。使用前从托盘完全退出电脑管家，再选择需要的操作；工具打开时只检查状态。文件服务启动恢复修复目前只接受已审计的 **6.0.2.30** DLL。
- Android 模块需要 Root 和支持 **Modern Xposed API 102** 的框架。作用域为 `com.milink.service`，具体版本及依赖条件见 Android 说明。
- 手机存储入口解锁仍需系统组件支持及本人授权。完整使用步骤、备份和撤销方式见各平台说明。

安装包在 Releases 中发布。目录调整不改变应用功能、包名、签名或已发布的 1.0.0 附件。

## 许可与来源

- Android 模块：[MIT License](android/LICENSE)。
- Windows 工具：[GPL-3.0](windows/LICENSE)，基于 [Higanoneko/MiPCManager_Patch v2.0.9](https://github.com/Higanoneko/MiPCManager_Patch/tree/v2.0.9)，保留上游署名。
- 第三方依赖和构建资源见 [第三方说明](THIRD_PARTY_NOTICES.md)。

本项目与小米官方无关。仓库不包含厂商原始 APK、DEX、被修改的厂商 DLL 或签名私钥。
