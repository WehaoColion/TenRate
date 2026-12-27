# 构建与交付

本项目 Android 和 Windows 的编译、需要编译的测试、签名及打包统一在 GitHub Actions 托管运行器执行。本机只编辑源码、做静态检查、推送分支、查看构建结果、下载并核验正式产物及检查同步服务。不要在本机安装或下载构建环境，不运行本地编译。云端失败时修复后在 GitHub 重跑。

Android 使用独立版本分支和仅构建签名的工作流，推送前核对分支触发范围，排除模拟器和自动发布。按提交号检查构建与产物，保留正式包、签名配置和必要记录，清理本次临时下载与解压文件。

# 版本更新规则

从现在起，每次发布更新只能增加 0.0.0.1，固定前三段，只递增第四段，不得自行跳升主版本、次版本或第三段。已有三段版本视为第四段为 0，例如 Windows 1.0.3 的下一版为 1.0.3.1，再下一版为 1.0.3.2；Android 2.22.49.2 的下一版为 2.22.49.3。第四段可继续递增，不满十进位到第三段。已有正式版本及其历史记录保留原号。

Windows 从 1.0.1 开始使用独立版本序列。不要沿用 Android 的版本号，也不要因为 Android 更新而递增 Windows 版本。以上四段递增规则适用于两端各自的后续更新。

Windows 客户端、配套同步服务、同步守护程序、客户端内显示、Windows 发布文件名和发布清单使用同一个 Windows 版本号。Android 保持自己的版本序列、versionCode 和正式 APK。

发行版本号独立于同步协议和数据格式版本。版本重新编号时保留账户、同步身份、数据目录、登录自启动任务及已配对手机的兼容性。

独立版本首版为 1.0.1。当前实际安装版本以 release_artifacts/current/release_manifest.json 为准，不能把候选构建写成已经发布。

## 同步服务自动运行与交付核对

此电脑上的同步服务默认保持后台运行，独立于 Windows 客户端窗口。关闭客户端不应关闭同步守护程序及其公网隧道。开机登录 Windows 后自动启动，断网期间保留本地服务并继续有界重试，联网后自动恢复公网入口，无需用户提醒或手动打开客户端。

沿用当前用户的 `GridTimerSyncService` 任务和正式稳定入口 `release_artifacts/desktop_entry/TenRate_Desktop_Launcher.exe --ensure-sync`。任务必须保留登录触发、每分钟无限重复恢复、无运行时间上限、不受电池、空闲或网络条件限制，以及防止重复实例的设置。注册与修复复用 `native/gridtimer_native/src/sync_autostart.ps1`，不得改用固定版本路径，不得未经依据改为 SYSTEM 账户或迁移用户的数据与凭据。

在此电脑上完成 Android 或 Windows 更新、安装包交付或同步服务维护后，必须检查自启动任务、正式守护程序和服务身份，并分别核对本机与当前公网入口的健康响应。响应中的产品、服务角色、版本、构建提交及源码快照须与正式清单相符，本机响应的进程编号须与已验证的监听程序一致。不能仅凭进程存在、端口监听或 HTTP 200 声称同步正常。公网尚未恢复时如实说明当前重试状态，不能把自启动成功当成公网同步成功。

维护或测试确需暂时停止本项目服务时，只处理已核对路径与归属的进程，结束前恢复服务并复验。保留 VPN 和其他项目的隧道。真机实际账户同步、重新登录、重启电脑或休眠恢复未验证时，明确列出，不能将主机健康检查替代这些验收。关机、注销或休眠期间无法提供电脑端同步，不得承诺设备不可运行时仍然在线。

## 项目目录归类

Android 更新说明写入 `documents/releases/android/`，Windows 更新说明写入 `documents/releases/windows/`，同时维护 `documents/releases/README.md` 索引。验收、性能和使用说明按 `documents/README.md` 分类，不再往根目录堆放历版说明。

私人论文、旧诊断、审查上下文、Word 报告及历史一次性补丁保存在 `local_archive/`，不得提交或上传。工作临时文件继续放 `tmp/`，缓存保留既有路径。

APK 交付保持项目根目录、`APK/` 和 `app/build/outputs/apk/release/`；旧 APK 仍放 `old_apks/`。正式 Windows 程序、发布清单、稳定桌面入口和签名配置沿用现有路径。两个独立应用 `r2_clock/`、`r2_calendar/` 依赖父目录签名配置，未经依赖核对不得移动。

## Android APK GitHub 交付

每次完成 Android 更新，必须将已构建、通过检查的最新正式签名 APK 及 SHA256 校验文件上传到 GitHub Releases，并向用户提供版本页或 APK 下载链接；不能只交付聊天附件或短期 Actions 产物。沿用原签名证书与同步发现身份，不得上传密钥库、密码或签名配置。

主分支的成功 Android 构建由 `Publish Android APK` 工作流自动发布；已有构建使用该工作流的 `run_id` 手动发布，复用经过验证的原始产物。未合并版本标为预发布，合并后发布为正式版本。已存在的同名资产须字节一致，不得静默覆盖不同 APK。用户仅确认 APK 可用时，不推断所有设备与同步场景已验收；合并按用户明确指令执行。

## Android 仓库硬性契约

版本只修改 `app/build.gradle` 中的 versionName 与 versionCode，并在 Android 更新记录首项新增对应修订；Rust 运行身份、模拟器及候选发布统一读取该配置。不要重新声明另一份版本常量。源码生成器会拒绝缺失、错序或滞后的更新记录。

`Android repository contract and historical error replay` 必须通过才允许签名构建；所有签名构建必须执行 API 35、36 保存验收及真实动效验收。不要新增按历史分支名跳过核心验收的条件。候选 APK 统一由 `tools/android_candidate_publish.rs` 按版本与构建提交生成不可覆盖的预发布，不以候选发布成功代替模拟器验收。正式发布仍使用原有独立流程。

目录导航验收复用 `tools/android_directory_evidence.rs` 的真实可见节点证明，不以面包屑、编辑器内联创建按钮或隐藏节点断言已返回目录。保留原压力规模、回执、重启及帧预算。


## 代理错误防护表

| 错误类别 | 强制约束 | 历史证据 |
| --- | --- | --- |
| APK版本从 PR 标题、分支名或合并状态推断 | app/build.gradle 是唯一版本源；android_release_identity.rs 解析同一配置；android_repository_contract.rs 验证候选发布器使用 GITHUB_SHA 和 ANDROID_RELEASE.candidate_tag，并验证更新索引首项与版本同步 | PR #112 的分支名和标题仍为 3.0.2.15，但同一提交 0cbb8089c76df2431b504f5af063a101af273bdd 的 Gradle versionName 已是 3.0.2.49，实际候选 APK 也为 3.0.2.49 |
| 模拟器探针跨功能或语言硬编码造成假失败 | 动效探针只验证目录与帧耗时；AI 与多语言探针分别使用 android_ai_probe_text.rs 和 android_locale_probe_text.rs；android_repository_contract.rs 在签名前回放旧失败 | 3.0.2.49 的真实 API 35 证据中，动效探针被法律设置阻断；AI 截图显示 Enter a question 与 + Image；日文截图显示知識，而旧探针只接受目录词条ナレッジ |
| GitHub 模拟器把跨行条件拆开执行 | Android 签名工作流的模拟器脚本每行必须是完整命令，签名前用 sh -n 分行检查 | 3.0.2.123 的 API 35 极限用例已安装 APK，随后跨行 Word 条件报缺少 fi，应用没有启动 |
| 文件夹切换重建目录界面、在 UI 线程逐帧提交标题位置、嵌套第二个 Compose 场景、给身份行建立临时离屏层或随主窗口逐帧栅格身份内容 | KnowledgeHierarchyBrowserFrame 跨文件夹保留；标题、子项数和图标只在目录变化时绘制到独立透明 Surface；解析形式的无回弹弹簧驱动该小表面位移；存储操作和 Word 状态按工作区、文件夹隔离；android_repository_contract.rs 回放旧实现 | 3.0.3.67 已移除嵌套 Compose 场景和临时硬件层，但 API 35 的119个完整帧 P95 仍为116.808毫秒，渲染队列 P95 40.234毫秒、交换 P95 39.637毫秒，说明身份行仍随主窗口动画帧进入软件 GPU 链路 |
| 工作台滑动时为每个可见计时读数和表盘指针额外建立空图层 | TimerReadout 与 TimerDial 的动态内容直接绘制在 LazyGrid 卡片既有 RenderNode；TimerDialFace 继续缓存静态刻度和渐变；android_responsiveness.rs 回放空 graphicsLayer 旧实现 | 3.0.3.68 的 API 35 真实计时场景完成开始、暂停、恢复、BREAK stream 2、14格顺序和风控12.34重启，但58个滑动完整帧 P95 为217.190毫秒，render queue P95 67.215毫秒、swap P95 59.465毫秒 |
| 连续空行在焦点交接中丢失末次回车，普通计时卡片在中性状态仍建立变换层 | 物理回车先进入当前 TextFieldValue，纯空行序列不切换块焦点；计时卡片只在按压、拖动或占位透明度真实变化时建立 transform RenderNode；JVM 输入测试和 android_repository_contract.rs 回放删除判断与强制中性图层 | 3.0.3.69 的 API35和API36实际版本创建都把三次回车保存成两次；API35工作台67个滑动完整帧 P95 为151.454毫秒，render queue P95 51.815毫秒、swap P95 48.161毫秒 |
| 外部 SQLite 写锁短暂阻断后台保存 | android_timer_latency.rs 仅在进入事务前重试一次数据库锁异常，仓库检查禁止在界面线程、已有事务或写入后重试 | 3.0.2.120 的 API 36 模拟器在释放真实写锁后，编辑器仍显示 Could not save |
| 子页退出保存验收必须发送真实系统返回键 | android_save_exit_policy.rs 明确判定第二次 KEYCODE_BACK；android_repository_contract.rs 回放历史状态并验证探针调用 | 3.0.2.49 的 API 35/36 证据显示 back_sent=false，编辑器仍在屏幕上，8984ms 超时并未触发真正的退出保存 |
| 独立 Rust 模拟器探针必须各自 warnings-as-errors 编译通过 | AI 与本地化文本辅助模块按职责拆分；签名前逐个以 rustc -D warnings 编译动效、AI、多语言、保存和正文输入探针 | 3.0.2.53 将互不相同的文本谓词放进一个私有模块，独立二进制只使用其中一部分，可能触发 dead_code 编译失败 |
| 正文标题与正文回归标记必须避开输入法自动纠正 | tools/android_ime_marker.rs 的 ImeStableMarker 在编译期只接受非空 ASCII 数字；文档输入与分享探针共用同一组标记；android_repository_contract.rs 重放旧 CamelCase 与自然短语误判 | API 36 真实截图显示标题“# Stable heading”仍然存在，但旧探针搜索“StableHeading”而误报丢失；API 36 基础和极限验收重复发生 |
