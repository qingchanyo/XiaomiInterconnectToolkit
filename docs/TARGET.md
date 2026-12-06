# 已核对的目标

## 样本

- 包名：`com.milink.service`
- 版本：`18.2.4.1.2611101027`
- versionCode：`180020401`
- 原始 APK 大小：`63527580` 字节
- 原始 APK SHA-256：`e257e049a2709df9d24d8b44eb20d0980b49e4cfcf6ab192dbf559cddc186c53`

分析只读取本地样本，没有修改或重新分发原厂 APK。下列内容是检查路径的说明，不包含原厂反编译源码。

## 手机型号检查

`classes3.dex` 中的 `com.xiaomi.dist.file.service.permission.DistFilePermissionSwitchUtil`：

1. `SUPPORT_DEVICE_WHITELIST` 在静态初始化时被设为只有 `xuanyuan` 的字符串数组。
2. `isDeviceInWhitelist(Context)` 将 `ro.product.device` 对应的设备代号与该数组比较。
3. `isDistFileEnabled(Context)` 要求机型检查与依赖检查同时通过。
4. 依赖检查包含安全中心 `com.miui.securitycenter` 的 `miui.supportGrantDeviceFilesPermission` 元数据，以及 `com.xiaomi.trustservice` 的 versionCode 至少 `12241101`。

Xiaomi 官方 [内核源码分支清单](https://github.com/MiCode/Xiaomi_Kernel_OpenSource) 中，`xuanyuan` 对应 Xiaomi 15 Ultra，`miro` 对应 Redmi K80 Pro。模块无需枚举手机代号，直接放行上述机型成员检查。

## 启动路径

```text
MiLinkApplication.onCreate()
  -> 原生初始化入口
  -> setDistFilePermissionSwitch(Context)
  -> 启动 permission.d 的 Runnable
  -> 工具类中的初始化方法
  -> isDistFileEnabled(Context)
  -> isDeviceInWhitelist(Context) + 原有依赖检查
```

机型或依赖条件不满足时，原生流程会清除 `Settings.Secure.supportDistFiles` 并禁用 `com.xiaomi.dist.file.service.NotifyService`。条件满足时仍要结合原有文件共享开关决定是否启用服务。

本模块在 `Application` 创建之前安装白名单 Hook；不会直接写这些设置，也不会强行启用组件。

## 文件服务与授权

文件服务提供 `DistributedFile` RPC 和 `DistributedFileServer` 数据通道。电脑访问仍要经过原生设备信任及文件授权流程。不同接口名称不代表接口不匹配。

修改机型检查的目的，是让原有服务有机会正常初始化并进入授权流程。是否弹出提示、是否挂载手机盘符，要靠实机验证；不能由注册 Hook 成功直接推断。

## 版本变化

`permission.d` 是该样本的启动 Runnable 名称，其他版本可能改变。模块将它视为可选的取消内联优化目标，不对其返回值进行修改。核心 Hook 的类名与完整签名不匹配时，模块记录 `UNSUPPORTED_TARGET` 并停止该次安装，不尝试猜测其他布尔方法。
