# Android 3.0.2.113 连续输入物理按键路径对照验收

3.0.2.111 两台模拟器的正文组件物理数字按键数分别842、852，与最终持久化字节数完全一致，预期854。此证据尚不能区分系统注入、输入法拦截和组件焦点丢失。AOSP Android 16 InputShellCommand 的 sendText 使用预生成 KeyCharacterMap 事件，而 sendKeyEvent 逐键创建事件并更新释放时间。以真实同步 input keyevent 路径进行对照，仍保留90组（基线30组）及20字符最终输入，无新增延时、中途读取、补写、粘贴或重试，保持原8秒、完全一致SQLite正文、进程死亡恢复门槛。其余原 input text 场景保持不变。新增注入计时和失败后的系统输入分发日志，Rust 数字构造规格防止重复数字遗漏和命令注入。此次仅修改验收驱动，未修复生产代码丢字，也未证实根因；对照结果不可等同于原 input text 路径通过。

AOSP: https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/services/core/java/com/android/server/input/InputShellCommand.java
