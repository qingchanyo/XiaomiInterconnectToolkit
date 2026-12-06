# 第三方说明

## Gradle Wrapper 9.5.1

`gradlew`、`gradlew.bat` 和 `gradle/wrapper/gradle-wrapper.jar` 来自 [Gradle 官方仓库 v9.5.1](https://github.com/gradle/gradle/tree/v9.5.1)，使用 Apache License 2.0。保留了脚本中的版权声明；许可全文保存在 [gradle/wrapper/LICENSE](gradle/wrapper/LICENSE)，JAR 自身也包含 `META-INF/LICENSE`。

Wrapper 的 SHA-256 已与 Gradle 官方校验文件核对；Gradle 分发包的 SHA-256 固定在 `gradle-wrapper.properties` 中。

Gradle 及 Android SDK 由构建工具下载，不打入手机模块。

## libxposed API 102.0.0

[libxposed/api](https://github.com/libxposed/api) 使用 Apache License 2.0。作为 `compileOnly` 依赖，由框架在手机端提供；其实现不包含在模块 APK 中。单元测试另行加载这个官方依赖来检查 API 接口兼容性。

## 测试依赖

JUnit 4.13.2 使用 EPL-1.0；Hamcrest 使用 BSD 许可。它们仅用于测试，不包含在模块 APK 中。

## 小米组件

本仓库不分发小米 APK、DEX、原厂源码或 Windows 补丁。测试目录中名称相同的简单类是为单元测试独立编写的占位实现，仅用于测试，不包含在模块 APK 中。小米及相关产品名称的权利归各自所有者。
