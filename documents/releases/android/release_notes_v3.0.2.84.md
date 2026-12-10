# Android 3.0.2.84 修复历史分块稳定版 Rust 编译回归

3.0.2.83 Windows CI 46275837780 在 android_history_chunks.rs 的常量齿轮函数中触发 E0658：稳定版 Rust 尚不支持 const From<u8>。改用无损的 u8 到 u64 原生扩展转换，保留算法、分块边界、摘要、计划格式及全部压力验收条件。不升级 nightly，不放宽验收门槛。须重新执行 Windows 构建、原生历史测试及 Android 签名模拟器验收；生产分块迁移尚未启用。
