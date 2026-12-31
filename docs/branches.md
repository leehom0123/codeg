# 定制版分支清单

2026-12-31 核对。定制版集成分支为 `leehom0123/codeg` 的 `release/custom`。本次合入主线 `9a71a3c77`（含上游 0.62.0），保留定制更新源、独立侧问和现有 MCP 工具。0.62.1 的变更和升级入口见[发布说明](releases/0.62.1.md)。开发和验证流程见 [AGENTS.md](../AGENTS.md)。

本次核对的 9 个 fork 来源均未变化。7 个本地功能分支的提交领先于远端，包含旧版上游合并记录，不直接回灌。侧问沿用定制版的独立会话设计，接入新的停靠面板，并移植 443c697c2 中首次发送升级提示的修复。回车转向读取语音输入完成后的草稿，项目知识保留写入冲突检查，历史查询保留现有字符预算说明。

本地已将 8 个停用的功能与修复分支、9 个重切及原型分支移到 `archive/2026-12-31/`，归档分支不参与自动集成。工作树中仍有独立改动的分支保留原状。

## 持续同步

下表只列需要从 fork 跟踪增量的分支。“已核对提交”是来源分支上次核对的位置。部分功能曾重切分支，定制版保留了等效或后续实现，因此记录的提交不一定是集成分支的祖先。来源没有变化时跳过。来源快进后只审查新增差异，核实合入或等效后再更新记录。来源改写、缺失或无法判断时先报告。

| 来源分支 | 已核对提交 | 功能 | 定制版保留内容 |
|---|---|---|---|
| feat/btw-side-question | `fbd0c48555e2` | 侧问 | 保留独立顶层会话行为 8f0523413，不恢复旧的父子嵌套 |
| feat/enter-steer-f2-rename | `9c08780bb95a` | 回车转向与 F2 重命名 | 保留现有快捷键 |
| feat/live-output-auto-reload | `a08ef3e12095` | 输出文件实时重载 | 已合入 |
| fix/sidebar-subsession-disclosure | `1915c78be4aa` | 子会话展开入口 | 保留主题配色 |
| feat/aux-collapsed-tab-rail | `c5d5bfa40594` | 折叠侧栏的页签入口 | 保留共用按钮 |
| feat/project-knowledge | `e1d05a9c74c7` | 项目知识和待办 | 含知识入库、计划、清单和写入保护，沿用定制版工具说明 |
| feat/session-history | `0f929e426b13` | 会话历史查询 | 保留分页、搜索和工具预览 |
| feat/sidebar-folder-sort | `e7bb37096110` | 文件夹排序 | 含手动排序、最近会话排序及远端服务器行 |
| fix/custom-session-options | `33af76343022` | 定制 MCP 工具 | 接续工具契约、路由和目标模型配置提示，保留 90 个工具 |

### 在 release/custom 统一维护

- **会话协作**涵盖会话通信、委派回传、模型选择、简报和进度摘要。以当前定制版为基础，新增修复走独立分支。保留独立会话、默认轮询、自动回传和明确请求进度时的查询。
- **定制更新**涵盖发布说明、桌面和服务器更新源、签名验证。发布说明和公钥已在 `584c760cd` 合并。后续修复以这套实现为准。

## 待合入

本次本地集成已包含所有获批分支。新增分支获准后，在此写明分支、用途和批准的提交。登记到 release/custom 的清单后，自动化才能读取。

## 已归档

归档仅停止自动合并，保留分支和提交历史。已发布的功能继续保留。

| 旧来源 | 去向 |
|---|---|
| feat/session-messaging | 会话协作，保留已合入的通信实现 |
| feat/delegation-delivery-core | 已由 feat/delegation-result-delivery 接续 |
| feat/delegation-result-delivery | 会话协作，已包含回传核心和模型选项 |
| feat/delegation-model-options | 会话协作，已随回传实现合入 |
| feat/session-progress-stacked | 会话协作，旧 manager 调用已迁移，保留简报和进度摘要 |
| feat/session-progress-consolidation | 会话协作，保留定制版中的简报更新和进度快捷入口 8490132e4 |
| fix/custom-mcp-contracts | 已由 fix/custom-session-options 接续 |
| fix/custom-delegation-guidance | 已由 fix/custom-session-options 接续 |
| fix/custom-release-notes | 定制更新，合入 584c760cd |
| fix/custom-updater-key | 定制更新，合入 584c760cd |
| fix/mcp-tool-contracts | 已随主线合入，保留定制版对非空 sources 和 intent 同传的拒绝 |
| fix/personal-agent-aux-path | 主线已包含 |
| feat/windows-server-self-update | 主线已包含，历史分支已删除 |
| feat/rename-session | 会话通信已包含 |
| feat/codeg-static-dir | 主线已包含 |
| integration/long-task | 旧联调分支，功能已由正式分支接续 |

## 已排除

| 分支 | 原因 |
|---|---|
| pr/session-messaging | #1575 已关闭未合并，旧实现不回灌 |
| feat/aux-subagent-panel-two-column | #784 已关闭未合并，停止同步 |
| fix/steer-turn-settings | #1298 已关闭未合并，原实现已淘汰 |
| feat/acp-close-session-on-disconnect | 未批准纳入，保留待评估 |
| feat/acp-delete-session-on-disconnect | 依赖上一分支，未批准纳入 |
| pr/render-page | 独立贡献分支，未批准纳入 |

## 自动化

Codeg 任务 1 按北京时间每天 10:00、18:00 检查。任务配置决定实际时间。集成工作树为 `.tree/verify-custom`。正常推送 `release/custom` 会触发打包，日常同步按仓库规则跳过 CI。旧的 `sync-upstream.yml` 已停用。

每次只更新已验证的来源记录。对已归档或已排除的分支，不重复请求确认。清单外的功能分支单独列出，获准后再纳入。历史 PR 仅供追溯，查阅旧清单可用 `git show 2011e7022:docs/branches.md`。
