# Android 3.0.2.98 Word 内部关系目标安全校验

Rust DOCX 解析在关系模式检查之外验证 Target，拒绝缺失目标、绝对 URI 方案、网络路径和歧义百分号编码。保留合法包内相对路径和根路径。扩展原安全边界规格以覆盖缺失 TargetMode 和伪造 Internal 的真实旧逻辑绕过；尚待 CI 及签名模拟器验收。不宣称已实现 Word 编辑或 PDF 转换。
