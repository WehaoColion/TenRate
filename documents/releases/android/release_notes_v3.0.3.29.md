# 十倍率 Android 3.0.3.29 修复 PDF 控件标识编译错误

3.0.3.28 签名构建在生成的 NoteMediaUi.kt:368 因 testTagsAsResourceId 实验性接口缺少局部 opt-in 而失败。本修订复用现有 Word 控件的局部 ExperimentalComposeUiApi 声明方式，保留 PDF 页面资源标识和两行翻页布局。签名前的 Rust 仓库契约回放缺失声明的旧错误，并拒绝关闭资源标识，不使用全局实验性接口抑制。

API 35/36 的 101 页 PDF 真正渲染第 1、2、101 页并返回附件操作界面的要求不变；百万级压力规模、时间预算、签名和数据格式不变。签名构建及模拟器实际结果以本提交 Actions 为准。
