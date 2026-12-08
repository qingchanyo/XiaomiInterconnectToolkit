# 第三方说明

## Gradle Wrapper 9.5.1

`android/` 内的 `gradlew`、`gradlew.bat` 和 `gradle/wrapper/gradle-wrapper.jar` 来自 [Gradle 官方仓库 v9.5.1](https://github.com/gradle/gradle/tree/v9.5.1)，使用 Apache License 2.0。保留了脚本中的版权声明；许可全文保存在 [android/gradle/wrapper/LICENSE](android/gradle/wrapper/LICENSE)，JAR 自身也包含 `META-INF/LICENSE`。

Wrapper 的 SHA-256 已与 Gradle 官方校验文件核对；Gradle 分发包的 SHA-256 固定在 `gradle-wrapper.properties` 中。

Gradle 及 Android SDK 由构建工具下载，不打入手机模块。

## libxposed API 102.0.0

[libxposed/api](https://github.com/libxposed/api) 使用 Apache License 2.0。作为 `compileOnly` 依赖，由框架在手机端提供；其实现不包含在模块 APK 中。单元测试另行加载这个官方依赖来检查 API 接口兼容性。

## 测试依赖

JUnit 4.13.2 使用 EPL-1.0；Hamcrest 使用 BSD 许可。它们仅用于测试，不包含在模块 APK 中。

## 小米组件

本仓库不分发小米原厂 APK、DEX、原厂源码或被修补的厂商 DLL。Android 测试目录中名称相同的简单类是为单元测试独立编写的占位实现，仅用于测试，不包含在模块 APK 中。小米及相关产品名称的权利归各自所有者。

## Windows：MiPCManager_Patch 2.0.9

`windows/` 基于 Higanoneko 的 [MiPCManager_Patch](https://github.com/Higanoneko/MiPCManager_Patch)，固定上游提交 `5f7f3dbb30325ac20ad62ef5fb5461e6fc4ca07c`（v2.0.9），保留源码版权声明并遵循 [GPL-3.0](windows/LICENSE)。界面使用 Slint；其开源 GPL 许可与 Windows 组件的分发方式一致。Android 代码保持 MIT License。

图标与 msimg32.dll / userenv.dll 代理构建资源来自上述上游版本，全部直接随仓库提供：[图标目录](windows/assets/)、[界面图标](windows/src/ui/MiPCManager.png)、[设备伪装代理](windows/src/patches/device/dlls/msimg32.dll)、[超级小爱代理](windows/src/patches/ai/dlls/userenv.dll)。构建使用本地文件，没有上游资源下载和资源哈希校验步骤。不会嵌入或上传用户提供的两个完整 EXE。MiSans 字体不随本工具重新分发，界面使用系统字体。

文件服务入口、控制中心白名单、虚拟盘守卫及启动恢复逻辑以新的 Rust 模块实现，行为核对基于用户提供工具及官方原版备份。厂商二进制测试样本、个人日志、账户配置和签名私钥不进入公开源码或 Release。
