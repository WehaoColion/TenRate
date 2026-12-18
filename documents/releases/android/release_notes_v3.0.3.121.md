# Android 3.0.3.121

- 修正签名 APK 的 SDK 校验：从 Android 16 AAPT2 输出读取 `minSdkVersion` 和 `targetSdkVersion`，严格要求分别为 26、36；缺失、重复、值不符或命令失败都拒绝进入后续设备验收。
- 延用 3.0.3.120 的 SDK 与签名配置，不改变产品行为和发布门槛。验证分支不自动发布。
