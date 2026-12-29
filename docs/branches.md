# 分支清单

开发基准、冲突处理和发布版本规则见 [AGENTS.md](../AGENTS.md#分支与发布)。`origin` 指上游 `spacering-net/codeg`，`fork` 指 `leehom0123/codeg`。

状态截至 2026-12-29（已同步上游 v0.60.0，定制版 0.60.3）。"自有提交"指不属于上游 main 的提交数。2026-12-24 全部功能分支重切到上游 0.59.0（基底 61ad987e4）：diff 只含各自功能；协作线四个拆分 PR（#1207/#1302/#1303/#1304）关闭，合并为新 PR #1575。桌面与服务器更新源均已指向 fork（tauri.conf.json endpoints、version.rs 常量），custom 的 latest.json 发布在 fork。上游新发布由 Codeg 自动化每小时检测，命中后评估定制清单、合入 release/custom、全量验证、打包发布（仓库不自带检测工作流）。

### 已合入 release/custom

| 分支 | 用途 | 上游 PR | 备注 |
|---|---|---|---|
| feat/btw-side-question | 会话旁路提问 | [#1251](https://github.com/spacering-net/codeg/pull/1251) open | 已合入；0.60.1 起侧问作为独立顶层会话列出（不再挂父会话下，8f0523413），存量行不变 |
| feat/enter-steer-f2-rename | 回车转向排队消息、F2 重命名 | [#1208](https://github.com/spacering-net/codeg/pull/1208) open | 已合入 |
| feat/live-output-auto-reload | 输出文件实时自动重载 | [#775](https://github.com/spacering-net/codeg/pull/775) open | 已合入 |
| fix/sidebar-subsession-disclosure | 子会话折叠箭头配色修复 | [#1122](https://github.com/spacering-net/codeg/pull/1122) open | 已合入 custom；上游 PR 仍开着 |
| feat/aux-collapsed-tab-rail | 辅助面板折叠 tab 栏 | [#1258](https://github.com/spacering-net/codeg/pull/1258) open | 已合入共享侧栏按钮更新 |
| feat/project-knowledge | 共享项目笔记与计划；M1 知识进仓库、M2 项目待办 | [#1299](https://github.com/spacering-net/codeg/pull/1299) open | 已合入，知识页签共用侧栏按钮；M1/M2 在 8be8e19a2/bc4f784c8，MCP 工具表瘦身 360bef51f |
| feat/session-messaging | 独立会话创建、通信、运行时选项；协作关联已删除；重切后并入 pr/session-messaging 全家桶 | [#1575](https://github.com/spacering-net/codeg/pull/1575) open（取代 [#1207](https://github.com/spacering-net/codeg/pull/1207) closed） | 已合入，默认开启通信，复用 ACP 投递回执；conversation_collaborator 整链移除 b9801f736 |
| feat/session-history | 分页和关键词查询历史 | [#1313](https://github.com/spacering-net/codeg/pull/1313) 草稿 | 独立交付，已合入；重切至 0.59.0 后 4 提交 |
| feat/delegation-delivery-core | 委派结果持久回投和持续上报 | ~~#1302~~ closed，并入 #1575 | 已合入，依赖 #1207。由 feat/delegation-result-delivery 接续演进 |
| feat/delegation-result-delivery | 回投持久化重写、会话进度区 | ~~#1302~~ closed，并入 #1575 | custom 0.50.1 合入；含旧 delivery-core 与 stacked 的重写；独立协作关联已随 b9801f736 移除；结果合批与回投卡片渲染已完成，随 c607557d0 合入 release/custom |
| feat/session-progress-stacked | 会话 Brief、Digest（原手动协作关联已删） | ~~#1303~~ closed，并入 #1575 | 已合入，依赖 #1302。0.50.1 起 Brief/Digest 并入协作页签；关联 UI 移除、组件更名 SessionProgress（9534661be） |
| feat/delegation-model-options | 委派时指定模型和推理档位 | ~~#1304~~ closed，并入 #1575 | 已合入，依赖 #1302，复用 list_agent_options 与 ACP 启动配置 |
| feat/sidebar-folder-sort | 文件夹区排序菜单（手动/按最后会话时间，正倒序）与远端服务器行 | 无 | 已合入 c7ec1b615；含 F2 重命名快捷键与侧栏视口立即初始化修复 32e9dee70；排序按钮取消常亮改统一悬停显隐 e7bb37096 |
| fix/personal-agent-aux-path | Windows 兼容的个人助理侧栏目录 | 无 | 已随上游同步合入 |
| feat/windows-server-self-update | Windows 服务器版原地自更新（rename 交换 + spawn 重启 + 端口交接） | [#1462](https://github.com/spacering-net/codeg/pull/1462) 已合并 | 已并入上游 0.55.0（含上游后续的回滚加固），fork 分支已删；自 custom 0.54.1 起 Windows 服务器版可原地自更新 |

| fix/custom-delegation-guidance | 会话路由、委派回传、项目知识及 90 个 MCP 工具说明 | 无 | 已合入 2aa8904c7，定制版 0.60.3 保留 poll 默认值和显式查询 |
| fix/mcp-tool-contracts | MCP 工具参数说明、任务长度校验和提问结果 | [#1592](https://github.com/spacering-net/codeg/pull/1592) open | 按 c7169d90b 整合工具说明，定制版保留追加材料与评审动作互斥校验 |
| fix/custom-mcp-contracts | 独立会话、消息回执、项目知识写入校验和工具清单 | 无 | 已合入 custom，包含上游修复分支 |
| fix/custom-release-notes | 按版本读取仓库中的中文发布说明 | 无 | 已合入 custom，发布时读取 docs/releases/版本号.md |
| fix/custom-updater-key | 桌面版验证定制版安装包签名 | 无 | 已合入 custom，桌面和服务器使用同一把定制版公钥 |

### 未合入 release/custom

| 分支 | 用途 | 上游 PR | 自有提交 | 备注 |
|---|---|---|---|---|
| fix/custom-session-options | 新建会话时返回目标模型配置键及权限要求，区分新建和已有收件人 | 无 | 0 | 基于定制版 0.60.3，本地验证 |
| feat/acp-close-session-on-disconnect | ACP 断连时关闭 agent 侧会话 | [#1030](https://github.com/spacering-net/codeg/pull/1030) open | 1 | 上游仍未实现，保留待定 |
| feat/acp-delete-session-on-disconnect | 删除会话时丢弃 agent 侧会话 | [#1031](https://github.com/spacering-net/codeg/pull/1031) open | 2 | 建立在 close 分支之上，先合 close |
| feat/codeg-static-dir | CODEG_STATIC_DIR 加载 web 静态目录 | [#829](https://github.com/spacering-net/codeg/pull/829) open | 2 | 已淘汰：上游 main 已自行实现同一环境变量（bin/codeg_server.rs），fork 远端分支已删 |
| feat/rename-session | MCP 重命名当前/子会话 | 无 | 1 | 已淘汰：内容已随 session-messaging 进 custom（补丁等价），fork 远端分支已删 |
| fix/steer-turn-settings | Codex 转向/设置变更后的回合重启 | [#1298](https://github.com/spacering-net/codeg/pull/1298) closed 未合并 | 2 | 已淘汰：0.53 上游重写 steering/准入，补丁落点已不存在，fork 远端分支已删 |
| feat/aux-subagent-panel-two-column | 子智能体面板双列布局 | [#784](https://github.com/spacering-net/codeg/pull/784) 已关闭 | 4 | 已淘汰，未合入 custom。本地分支已删除，停止同步 |
| pr/render-page | MCP 渲染可应答页面卡片 | [#1061](https://github.com/spacering-net/codeg/pull/1061) open | 3 | 贡献分支，不合即淘汰 |
| integration/long-task | 长程协作联调 | 无 | — | 已淘汰：14 个独有提交全是被正式分支覆盖的中间版本，fork 远端分支已删 |


已有合入记录的分支继续同步，新的功能分支按开发与集成流程纳入。已关闭且未合并的 PR 及其定制版本排除。已由正式分支覆盖的试验或旧实现保留作记录。

## 维护规则

- 自 2026-12-04 起不再向 `spacering-net/codeg` 提交或更新 PR，功能只经 `release/custom` 交付。表中的"上游 PR"链接与状态停留在最后一次记录，仅作历史索引。
- fork 的 GitHub Actions 启用 `build-custom.yml`（推送 `release/custom` 即打包）与 `watch-upstream.yml`（每 6 小时检测上游新发布，开 issue 报告重叠文件与发布说明，由人决定何时集成）；`sync-upstream.yml` 的自动合并自 2026-12-22 停用。
- 新建开发分支：在"未合入"表中加一行，写清用途。
- 分支合入后移到「已合入」表并记录版本。放弃的分支在备注里记录。
- 每次完成上游同步后：更新"状态截至"日期，并按需修正"自有提交"数。

## 长程协作合并顺序（历史）

当时计划先合 #1207，再合 #1302。#1303 和 #1304 随后可并行合入。#1299 和 #1313 可独立合入。每个交付分支对应一个上游 PR，验收清单见 [#1300](https://github.com/spacering-net/codeg/issues/1300)。上述分支均已合入 `release/custom`，顺序记录保留备查。
