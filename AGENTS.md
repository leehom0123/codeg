# AGENTS.md

Codeg 是多智能体编码工作台，支持 Tauri 桌面端、独立服务器和 Docker。OpenChamber 的本机参考源码位于 `D:\repos\agent-app\openchamber`。

## 分支与发布

1. **开发**。每次开始或接续开发前，先执行 `git fetch origin main`，将本地 `main` 快进到 `origin/main` 并确认提交一致。新分支从同步后的本地 `main` 创建，一个功能或独立修复用一个分支。并行开发时在 `.tree/` 下使用独立工作树。
2. **交付**。本地功能分支跟踪 `leehom0123/codeg` 的同名分支。接手时先同步远端。新建或更新上游 PR，须先获得用户明确批准。推送已被上游 PR 使用的分支也会更新该 PR，同样须先获批。获批后向 `spacering-net/codeg` 提交，并确认本地、fork 和 PR 的最新提交一致。提到 PR 编号时默认指上游。
3. **集成**。将最新上游 `main` 和新功能分支合入 `leehom0123/codeg` 的 `release/custom`。继续同步已经纳入的分支。合入范围排除已关闭且未合并的 PR 及其衍生分支。
4. **修冲突**。新 `main` 和已纳入 custom 的旧功能冲突时，回到对应的旧功能分支，基于最新 `main` 修复，再将修好的旧分支合入 `release/custom`。推送及更新上游 PR 按交付规则执行。上游 PR 的分支始终以上游 `main` 为基准。
5. **发布**。在最终的 `release/custom` 上做定向验证，通过后写清中文发布说明和用户操作入口，再打包发布。取上游最新正式版和上一次正式发布的定制版中较新的版本号，将补丁位加 `1`。例如，上游为 `0.48.1` 时发 `0.48.2`，定制版已正式发过 `0.48.2` 时下次发 `0.48.3`。应用、安装包和 GitHub Release 使用同一版本号。

在 [分支清单](docs/branches.md) 记录新分支的用途，及时更新合入状态和上游 PR 链接。

## 架构与编码

- `src-tauri/src/` 包含 Rust 后端。`codeg` 默认使用 `tauri-runtime`，`codeg-server` 和 `codeg-mcp` 分别通过 `server-bin` 和 `mcp-bin` 启用。Tauri 会将已启用的二进制目标打包，独立二进制的 feature 默认关闭，包括 `computer-helper`。
- 桌面端通过 Tauri `invoke()` 调用，Web 端通过 Axum HTTP API 调用。两端共用 `commands/` 的 `_core` 业务逻辑和 `app_state.rs` 的 `AppState`，通过 `web/event_bridge.rs` 的 `EventEmitter` 发出 Tauri 事件或 WebSocket 广播。桌面专用代码用 `#[cfg(feature = "tauri-runtime")]`，共用函数可用 `cfg_attr` 条件标记为 Tauri 命令。
- `acp/` 管理智能体连接，MCP 入口为 `bin/codeg_mcp.rs`。会话解析器位于 `parsers/`，共享模型位于 `models/`，持久化走 `db/` 的 SeaORM + SQLite。
- 前端使用 Next.js 16、React 19、TypeScript strict、Tailwind CSS v4 和 shadcn/ui。沿用 `src/lib/transport/` 和 `src/lib/api.ts`，共享类型与 Rust 模型对齐。`@/*` 映射到 `src/*`。Next.js 采用静态导出，动态参数通过查询字符串传递。界面文案用 next-intl，同步 `src/i18n/messages/` 的 10 种语言。
- 服务端配置使用 `CODEG_PORT`、`CODEG_HOST`、`CODEG_TOKEN`、`CODEG_DATA_DIR` 和 `CODEG_STATIC_DIR`。前端遵循仓库的 ESLint 和 Prettier 配置，Rust 使用 2021 edition 和 `thiserror`。

## 检查与测试

用户明确要求发布后，才运行 CI。日常推送跳过 CI，使用工作流支持的跳过方式。

本地验证按改动涉及的功能、入口和运行模式，优先按文件、测试名或模块名筛选。文档改动检查内容和格式。只有用户要求，或定向测试无法覆盖时，才扩大范围。解析器输出变化时用 `cargo insta review` 审阅快照，更新快照也按测试名或模块名筛选。

前端命令在仓库根目录运行，Rust 命令在 `src-tauri/` 运行。

```bash
pnpm test -- path/to/file.test.tsx
pnpm exec eslint path/to/changed-file.tsx
cargo test --features test-utils <测试名或模块名>
cargo test --no-default-features --features server-bin --bin codeg-server --lib <测试名或模块名>
cargo check --no-default-features --features mcp-bin --bin codeg-mcp
```
