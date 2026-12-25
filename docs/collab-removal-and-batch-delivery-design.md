# 删除会话协作关联，委托结果回投合并投递

删除 `conversation_collaborator` 的数据库、命令、MCP 和界面链路，保留会话摘要（Digest）和简报（Brief）。委托结果仍逐条入队，收件人空闲时把队首连续的多份委托结果送进同一个 prompt。两项功能独立交付，协作删除按后端和界面拆成两个分支提交。

## 一、删除会话协作关联

### 为什么删

关联边从 `source_id` 指向 `target_id`。它不参与消息路由、授权或委派父链。当前有两处写入，分别是派生独立会话时自动写入，以及详情页手动维护。详情页用它列出已关联会话，MCP `get_session_info` 用它向智能体提供关联会话 ID 和状态。派生时的写入与创建会话同事务，删除该写入同时去掉一个会使派生失败的条件。

### 逐文件删除清单

下列行号以 `release/custom@bc4f784c8` 为准。Rust 路径以 `src-tauri/` 为起点，前端路径以仓库根目录为起点。

**后端和 MCP，归 `feat/session-messaging`**

| 文件 | 最终操作 |
| --- | --- |
| `crates/codeg-db-schema/src/db/migration/m20261124_000006_conversation_collaborator.rs` | 保留原文件及注册，让已执行该版本的数据库能继续通过 SeaORM 校验。该做法沿用保留 `m20260227_000001_folder_parent_branch`、再追加 `m20260423_000001_drop_folder_parent_branch` 的迁移惯例。 |
| `crates/codeg-db-schema/src/db/migration/m20261224_000001_drop_conversation_collaborator.rs` | 新增迁移。`up` 执行 `DROP TABLE IF EXISTS conversation_collaborator`，容忍实际缺表。`down` 在同一事务照原迁移第 10–19 行重建空表和 `idx_conversation_collaborator_target`，恢复复合主键、外键及级联规则。原数据不会恢复。 |
| `crates/codeg-db-schema/src/db/migration/mod.rs` | 保留旧迁移的第 66、166、293 行。新增模块声明，在 `Migrator::migrations()` 的 `m20261223_000001_project_todo` 后追加实例，并在 `migrations_are_the_released_ones_in_order` 的 `released` 列表末尾追加同名字符串（现第 86、186、313 行之后）。保留两个顺序测试的完整断言。若同步后末尾已有更晚迁移，给新迁移使用排序更晚的版本名。 |
| `crates/codeg-db-schema/src/db/entities/conversation_collaborator.rs`、`crates/codeg-db-schema/src/db/entities/mod.rs` | 删除实体文件。模块入口删第 13 行 `pub mod conversation_collaborator;`。 |
| `crates/codeg-core/src/db/service/conversation_service.rs` | 删除 `set_collaborator`（含第 2513 行文档注释）、`list_collaborators`（第 2543–2569 行）及专属测试 `independent_collaborator_keeps_root_kind_and_can_be_unlinked`（第 2667 行起）。保留同文件的委派子会话查询。 |
| `crates/codeg-core/src/commands/conversation_ops.rs` | 删除第 597–598 行的 `COLLABORATION_CHANGED_EVENT` 及其注释。 |
| `crates/codeg-acp/src/acp/session_messages.rs` | 在派生独立会话的 `create` 中删第 257–258 行 `set_collaborator` 和第 263–265 行事件发射。保留创建、标题更新、事务提交、`emit_conversation_upsert`、启动与首条消息入队。 |
| `crates/codeg-acp/src/acp/session_info.rs` | 删 `SessionInfo::collaborators`、`SessionInfo::collaborators_truncated` 及各自的序列化属性（第 104–107 行）。保留 `SessionChild` 和 `children`。 |
| `crates/codeg-acp/src/acp/emit.rs` | 将第 306 行测试改名为 `reply_prompt_lifecycle_reaches_clients_not_attached_to_the_recipient`，保留断言。 |
| `src/commands/session_info.rs` | 删除默认构造中的第 170–171 行及 `match conversation_service::list_collaborators` 整块（第 191 行起，含第 199 行的失败 note）。保留第 175 行起的 `list_children`。 |
| `src/commands/conversations.rs` | 删除第 141 行事件重导出，删除 `list_conversation_collaborators_core`、`set_conversation_collaborator_core` 和同名去掉 `_core` 的两个 Tauri 包装函数，连同包装函数的属性。 |
| `src/invoke_handler.rs`、`src/web/router.rs` | 分别删除第 93–94 行命令注册和第 168–169 行两条协作 POST 路由。 |
| `src/web/handlers/conversations.rs` | 删除 `ConversationCollaboratorsParams`（第 46 行）、`list_conversation_collaborators`（第 50 行）、`SetConversationCollaboratorParams`（第 61 行）和 `set_conversation_collaborator`（第 67 行），连同参数结构体上的 derive。 |
| `apps/codeg-mcp/src/companion.rs`、`apps/codeg-mcp/src/tool_schema.json` | 删第 5123–5133 行独立协作会话渲染。第 199 行把 `and collaborators` 从工具描述移除，保留委派子会话描述。 |

**会话详情界面，归 `feat/session-progress-stacked`**

| 文件 | 最终操作 |
| --- | --- |
| `src/components/layout/session-collaborators.tsx` | 更名为 `session-progress.tsx`，导出 `SessionProgress`。删第 44–114 行关联专用 state、整个列表刷新 effect、选择和写入逻辑，以及第 145 行起的关联 UI。连带清除协作用的 API、订阅、重连、工作区列表、状态文案和页签操作导入。保留第 37–43 行 Digest/Brief hooks 和第 118–144 行的进度标题、Digest 面板与 Brief 折叠区，翻译域改为 `SessionProgress`。 |
| `src/components/layout/session-collaborators.test.tsx` | 随组件更名为 `session-progress.test.tsx`，改 import 和挂载对象。删第 12 行起关联 API mock、第 16 行起仅用于关联刷新的平台 mock、第 59 行起页签 mock 及第 99 行起跳转协作会话用例。删关联专用测试数据、工作区列表注入和其余用例内的 `api.list` 设置及等待。保留第 82 行起 Digest 答复用例和第 113 行起无 Brief 的用例。增加 Brief 展开与收起断言。 |
| `src/components/layout/aux-panel-session-details-tab.tsx` | 更新第 27 行 import 和第 138 行 JSX 为 `SessionProgress`。 |
| `src/components/layout/aux-panel-session-details-tab.test.tsx` | 第 53–55 行 mock 改为 `./session-progress`、`SessionProgress` 和测试 ID `session-progress`，保留会话详情的其他断言。 |
| `src/lib/api.ts` | 删除第 2517、2525 行起的 `listConversationCollaborators`、`setConversationCollaborator` 两个完整函数。 |
| `src/i18n/messages/{ar,de,en,es,fr,ja,ko,pt,zh-CN,zh-TW}.json` | 各文件第 15272 行起将块名 `SessionCollaboration` 改为 `SessionProgress`，保留原译文 `progress`、`brief`，删除 `title`、`link`、`choose`、`unlink`、`empty`、`error`。 |

`src/lib/types.ts` 没有这两个响应字段。保留 `session-reply-prompts.test.tsx:70` 的定向回复提示用例。GitHub 反馈权限检查（`codeg-work/src/forge/feedback.rs:154`、`codeg-personal-agent/src/personal_agent/tests.rs:14572`）和 Harness 的协作设置分区不属于本功能。

### 对外契约变化

- 详情页原来以 `include_children=true` 取列表（`src/commands/conversations.rs:147`、`conversation_service.rs:2551`）。删除区块会同时移去这里的委派子会话入口。侧栏子会话树和 MCP `get_session_info.children` 继续可用。`/mobile` 通过 `mobile-files-drawer.tsx:242` 和 `aux-panel.tsx:304` 复用同一个详情页。
- `get_session_info` 的 broker 响应不再返回关联字段，发布时一起替换宿主与 MCP 伴生进程。删除两条协作 Tauri/HTTP 命令和事件。Web 独立部署须同步换掉 `CODEG_STATIC_DIR` 指向的前端资源，否则旧页面仍会调用已删除路由。
- 升级会永久丢弃关联行。`down` 只恢复空表。需要恢复旧数据时使用升级前的数据库备份。直接用旧二进制打开已升级库，可能因旧版本不认识新增迁移而启动失败。

## 二、委托结果回投合并投递

### 现状与问题

`turn_delivery_service::complete` 先持久化回合结果，再按首回合 `notify_mode=deliver`、后续回合 `follow=true` 或输入消息的 `reply_back` 策略逐条入队。自动结果按 `(result_turn_id, conversation_id)` 去重。`session_message_service::queued` 按行 ID 升序读取，`session_messages::start` 每秒按收件人分组，并限制一个收件人同一时间只有一个后台 `dispatch`。当前收件人空闲时一次只发送一行，忙时只从分组中挑一条 `mode == "steer"` 的消息。父会话等待的多份委托结果如果已经入队，可以在一个回合内一起读完。成功和失败的委托结果使用相同的队列与规则。

### 合并范围和选取顺序

1. **用现有 `session_message.mode` 标记委托结果。** 在 `session_message_service.rs` 声明内部常量 `DELEGATION_RESULT_MODE: &str = "delegation_result"`。给 `turn_delivery_service::deliver_in_tx` 增加 `kind: ResultDeliveryKind`，枚举固定为 `Delegation`、`DirectedReply`。`complete` 的 `reply_back` 分支传 `DirectedReply` 并写原有 `"queue"`，`delegation_delivery` 策略分支传 `Delegation` 并写该常量。两类行的 `reply_back` 仍为 `false`。保持定向答复先处理和现有去重键。两条策略命中同一回合和收件人时仍只写一条定向答复。公开 `send_to_session` 的 `enqueue` 仍只接受 `queue` 和 `steer`。现有列允许内部枚举值，标记在生产位置写入，避免按策略表或 `cause_message_id` 猜测来源。已有 `mode="queue"` 的历史结果和修复前已生成的定向答复照常单发，不回填。
2. **只扫描空闲收件人队首。** `dispatch` 先沿用会话存活检查和连接选择。忙时沿用挑选单条 `steer` 的逻辑。`PromptRequired`、`FeedbackDisabled` 或 `NoActiveTurn` 回落到原单条 prompt 路径，忙态冲突仍由 `defer_as_queue` 释放该行。空闲时从有效行队首起取。若队首不满足 `row.mode == DELEGATION_RESULT_MODE && row.result_turn_id.is_some() && !row.reply_back`，只取队首。若满足，按 ID 连续扫描，遇到第一条不满足的行立即停，从不越过普通消息、定向答复或旧结果。固定最多 **8 行**且多条格式经过渲染后最多 **64 KiB UTF-8**（含头、分隔符和正文）。追加下一条会超过任一上限就停，队首始终可单发，即使其正文超过 64 KiB。未选行和读取快照后新到的行留在 `queued`。
3. **保留逐行语义。** 单条和批量空闲投递都进入下述 admission。每行原有的正文、来源、`result_turn_id`、`hop` 和消息 ID 都保留。批量行不附加自动答复指令。定向消息需要 `reply_back` 时，仍单发并沿用单条指令及原来的回复目标。

### 函数级设计

`crates/codeg-core/src/db/service/turn_delivery_service.rs` 的内部签名改为：

```rust
enum TurnInputs<'a> {
    None,
    Claimed(&'a str),
    Queued(&'a [session_message::Model]),
}

async fn begin_with_state(
    db: &DatabaseConnection,
    conversation_id: i32,
    inputs: TurnInputs<'_>,
    policy: Option<&DeliveryPolicy>,
    state: &str,
) -> Result<Option<String>, DbErr>
```

- `begin`、`admit` 的公开签名维持原样。它们把原 `Option<&str>` 转成 `None` 或 `Claimed`，保留无输入和既有单条绑定行为。`begin` 保持 `in_flight`，`admit` 保持 `admitted`。新增 `pub async fn admit_queued(db: &DatabaseConnection, conversation_id: i32, rows: &[session_message::Model]) -> Result<Option<String>, DbErr>`，空切片报参数错误，以 `Queued(rows)`、`None` 策略和 `"admitted"` 调用内部函数。只有该路径会返回 `Ok(None)`，表示快照失效，本次没有建回合、没有提交 prompt。
- `begin_with_state` 用现有 `queue::begin_write` 拿写锁。同一事务验证收件人和各发送人未删除，所有选中行 ID 唯一、属于该收件人，按 `id + status="queued" + updated_at + recipient_turn_id IS NULL` 核对快照。插入回合后，按同一条件逐条 CAS，把状态改为 `in_flight`，写同一个 `recipient_turn_id` 并刷新 `updated_at`。抽取 `session_message_service::claim` 现有 CAS 为可接收事务连接的内部实现，共享状态和时间戳条件。任何一行不匹配或更新行数不为 1，回滚整批并返回 `Ok(None)`。数据库错误回滚并返回 `Err`。回合、输入绑定和原有委派策略记录一起提交。
- 回合因果归属按 `(row.hop, row.id)` 取最大值，等 hop 时取 ID 较大的行。用这行的消息 ID 作 `cause_message_id`，以其 `root_id`、`source_conversation_id`、`hop` 初始化回合，字段缺省时沿用现有单条回退规则。`enqueue`、`deliver_in_tx` 保持回合 hop 加 1 和既有第 9 跳拒绝规则。批后新消息共用该回合的因果信息。后续接受原生 steer 时，继续走 `connection.rs:20429` 的 `bind/unbind`，高 hop 覆盖及拒绝时恢复语义照旧。
- 在 `manager.rs` 新增供 `dispatch` 空闲分支调用的 `send_queued_session_messages`。它通过 `send_prompt_linked_full` 显式传入队列行快照，现有入口传空参数。继续使用队首行生成的 `session-message-{message_id}` 作为单个 prompt 的客户端 ID，供回显和现有 pending-turn 检查使用。只有传入队列快照的入口使用 `admit_queued`，无需从 prompt ID 或正文反解批成员。沿用 `prompt.before`、prompt 锁以及 `send_prompt_gated` 的提交边界。锁内核对连接仍绑定目标会话、上一回合已结算且 `pending_delivery` 为空。委派首轮保留的 `pending_delivery` 仍由原首轮 prompt 消费。把队列入口的 `admit_queued` 放在 `manager.rs:3033` 写 `InProgress` 前，写 `pending_turn_id` 并交给连接循环前必须已提交绑定。`Ok(None)` 直接结束本次投递，等下一次 tick，不改会话状态、不发布用户消息。入连接队列前若后续步骤失败，统一走下述释放流程。连接循环继续取 `pending_turn_id`，在发送给 CLI 前调用 `activate`（`connection.rs:19114`）。
- `complete` 继续按 `RecipientTurnId` 查全部绑定行，在原事务逐条结算。同一接收回合的最终 stop reason 决定这些行的 `completed` 或 `failed`。批内各子回合的结果状态在各自正文里保留。需回复的单条输入仍按原策略生成答复。

### Prompt 与会话记录

- 单条沿用 `session_messages.rs:547–573` 的字节格式、旧结果头剥离、空结果兜底及回复指令。内部 mode 的变化不进入 prompt。
- 两条及以上只发一个 Text block。用 LF 拼接，头部 ID 按入队顺序以英文逗号加空格连接。每项正文用原结果行 `row.message`（包括已生成的子回合 ID 和 `stop_reason`），组装前将 CRLF 统一为 LF。在结果正文为空时保留结果头，用 `The delegated turn returned no text.` 作正文。下列示意中的占位符均由程序写入，`bytes` 是紧随该项头之后的正文 UTF-8 字节数。项间固定为 `\n\n---\n\n`，最后一项结束后不追加字符。

```text
[Codeg delegation results; count {n}; messages {message_id_1}, {message_id_2}]

[Codeg message from conversation {sender_1}; message {message_id_1}; bytes {bytes_1}]

[Result from conversation {sender_1}; turn {turn_id_1}; stop_reason {stop_reason_1}]

{body_1}

---

[Codeg message from conversation {sender_2}; message {message_id_2}; bytes {bytes_2}]

[Result from conversation {sender_2}; turn {turn_id_2}; stop_reason {stop_reason_2}]

{body_2}
```

- 收件人的 CLI 记录只有一个用户 prompt，队列表仍有各自独立的行。批量分支同时更新 `src/lib/session-message-text.ts:13`，增加 `parseSessionMessageBatch`。按 UTF-8 字节数切正文，核对总数、顺序、ID 和分隔符，校验不完整则把全文作为普通消息展示。保留原有单条解析器。修改 `collapsible-user-message.tsx:81` 和 `SessionMessageSource` 的调用处，在一个用户消息气泡中逐项显示来源及正文。修改 `session-message-anchor.ts:15`，让批内每个 ID 都能定位到该合批用户消息。修改 `src/lib/session-files.ts:745`，给文件引用扫描逐项提供去掉协议头的正文。用相同解析覆盖实时回显和重新加载的记录。扩展按现有规则改写内容，若改写后框架失效，显示改写后的正文。

### 提交失败与重启

- **尚未入连接队列。** 初次检查忙、连接暂时退出、CAS 失败等情况，行继续为 `queued`。若已建 `admitted` 回合而 `send_prompt_gated` 确认未入连接队列，新增 `release_admitted_delivery` 在一笔写事务中检查回合仍为 `admitted`，清除对应消息的 `recipient_turn_id`，将 `in_flight` 行恢复为 `queued` 并刷新时间，同时将空回合记为 `interrupted`，原因记为 `delivery_not_enqueued`。只清除指向本次回合的 `pending_turn_id`。若 admission 已写 `InProgress`，按本次写入后的状态和时间戳 CAS 恢复写入前的会话状态，避免覆盖其他写入。这条路径不调用 `complete(send_failed)`，避免把可重试行结算为失败或意外发出回投。锁内 admission 到提交或释放的临界段参照 manager 的 detached task 持锁模式，防止调用方取消留下半途状态。
- **明确拒绝。** 队列入口区分 `PromptSendOutcome`，不能以 `.map(|_| ())` 当作发送成功。连接忙时继续由持久队列持有原消息，跳过生成编辑器的 reroute handle。已经返回 `Rerouted` 时按未提交处理，不能消费其 handle。扩展明确拒绝（`Denied` 且 `cancelled=false`）时，在事务中将仍匹配原快照的选中行标为 `failed` 并记录原因，避免每秒重复触发拒绝。若是 `cancelled=true`，按未提交释放。忙态 steer 仍在原连接循环中处理，单条 prompt 回落也需检查真实发送结果。
- **已入连接队列。** 发送函数以 `permit.send` 为交接点。进程仍存活且连接循环持有命令时，dispatch 不再释放这些行，也不能把交接后的发布错误当成发送失败。重启后，`recover_captured` 先沿用已完成回合的幂等结算，再区分持久状态。启动快照中仍是 `admitted`、已绑定输入且从未 `activate` 的回合，仅在该回合没有登记为委派策略的首回合时走上述释放流程，原因记为 `delivery_not_activated_after_restart`。对每个这样的回合，限定要释放的输入属于启动快照，并与回合状态更新使用同一事务。已经 `activate` 的回合或无法确认有没有发给 CLI 的行标为 `interrupted`，不自动重放。以快照中的回合 ID、消息 ID 和当下状态做 CAS，排除启动后新承接的消息。启动前未绑定的旧 `in_flight` 行仍走原有的未确认处理。

## 三、明确不做

- 不增加协调者或负责人角色，不做会话升格，不加 `origin` 列。
- 不改摘要四分卡及 strands 展示，不改 Harness 设置的「协作」分区。
- 不新增批处理等待窗口、配置项和成功/失败分通道。不改会话消息及委派投递表结构，不合并、补写或回填历史消息行。
- M1「项目知识进仓库」和 M2「项目待办」的后续改动都在现有 `feat/project-knowledge` 上完成，再合回 `release/custom`。同步步骤见第四节。它们不进入协作删除或回投合批的提交。

## 四、验证与交付

### 分支同步和集成

基准为当前工作树 `release/custom@bc4f784c8`。以下是本机观测值，数字按「相对基准独有 / 落后」排列。四个本地分支的 reflog 都已记录指向该基准，本地 `release/custom` 比缓存的 `fork/release/custom@aa9af851e` 多两个提交。实时 fork 查询遇到 Windows 凭据错误，缓存引用不代表远端当前状态。

| 分支 | 本地 tip 与差距 | 缓存的 fork tip 与差距 | 开工前动作 |
| --- | --- | --- | --- |
| `feat/session-messaging` | `bc4f784c8`，0 / 0 | `26e725af7`，0 / 1407 | 刷新 fork 后，在该功能分支把最新本地 `release/custom` 合入。若和表中关系相同，本地已经追平，fork 同名分支可正常快进。承接后端和 MCP 删除。 |
| `feat/session-progress-stacked` | `bc4f784c8`，0 / 0 | `3daa6051a`，2 / 1295 | 刷新 fork 后，从现有本地功能分支合入 `fork/feat/session-progress-stacked` 的独有历史，再合入最新本地 `release/custom`。当前缓存的两个独有提交是 `8777f01c8` 和 `3daa6051a`。处理冲突时核对现行 `codeg-acp` 中 `steer_session_message` 的实参，避免把旧根包路径中的改动恢复到已迁走的文件。正常推送，保留远端历史。承接前端删除。 |
| `feat/delegation-result-delivery` | `bc4f784c8`，0 / 0 | `5f9c2ce2a`，0 / 1336 | 刷新 fork 后，在该分支合入已集成协作删除的最新 `release/custom`，再实现批量 admission、dispatch 及批量消息显示。 |
| `feat/project-knowledge` | `bc4f784c8`，0 / 0 | `3c7e5ad3b`，0 / 1456 | 合入最新本地 `release/custom`。本地已包含 `8be8e19a2`（M1/M2 功能）和 `bc4f784c8`（评审修复），缓存的 fork 分支尚未包含它们。刷新后若仍是祖先关系，可快进同步同名远端分支。无需重复拣选两个提交。 |

- [ ] 开工前按仓库分支规则刷新上游 `main` 与 fork 引用。用 `git rev-list --left-right --count <分支>...release/custom` 重新核对表中差距。用 `git merge-base --is-ancestor release/custom HEAD` 确认每个工作分支包含所选基准。对 M1/M2 再分别检查两个功能提交均为 `feat/project-knowledge` 的祖先。
- [ ] 先集成前端删除，再把最新 `release/custom` 合入后端删除分支、复核后回合到 custom。这样中间版本的界面会先停止调用待删除 API。两部分均纳入后，再同步合批分支、提交并集成。M1/M2 后续改动独立集成。
- [ ] 更新 `docs/branches.md` 的四行登记（基准第 16、17、20、21 行）。记录协作删除和合批状态。将项目知识行补为「M1 项目知识进仓库，M2 项目待办」，注明落地提交和后续分支。交付时同步 #1300 验收清单中「自动关联」项，注明功能已移除。

### 定向构建与删除回归

- [ ] 仓库根目录对改动的 TS/TSX 执行 `pnpm exec eslint <改动文件>`，按文件运行 `pnpm test -- <测试文件>`。至少验证 `session-progress.test.tsx`、`aux-panel-session-details-tab.test.tsx`、`session-reply-prompts.test.tsx` 和批量消息解析、来源跳转、文件引用。执行 `pnpm build` 产出 Web 静态资源。
- [ ] 在 `src-tauri/` 执行 `cargo check --no-default-features --features server-bin --bin codeg-server`、`cargo check --bin codeg`、`cargo build -p codeg-mcp --bin codeg-mcp`。分别运行 `cargo test -p codeg-db-schema db::migration`、`cargo test -p codeg-core --features test-utils turn_delivery_service`、`cargo test -p codeg-core --features test-utils session_message_service`、`cargo test -p codeg-acp --features test-utils session_messages` 和 `cargo test -p codeg-acp --features test-utils reply_prompt_lifecycle`。
- [ ] 在 `src-tauri/` 执行 `bash scripts/check-crate-boundaries.sh` 和 `python3 scripts/check_tracing_targets.py`。检查剩余协作关键词仅出现在历史迁移、交付文档及无关测试或 GitHub/设置代码。核对 Tauri 注册和 Web 路由均已移除，MCP 工具仍可查询委派子会话。

### 迁移验证

- [ ] **全新空库。** 运行完整迁移，确认历史建表版本和新 drop 版本按顺序登记，`sqlite_master` 中没有关联表和索引，服务正常启动。再次启动确认无待应用迁移。
- [ ] **有真实关联的旧库副本。** 升级前确认表内至少一行，记录会话、委派、摘要和简报的抽样记录。运行升级，确认表和索引消失、抽样记录完整、`PRAGMA foreign_key_check` 无新增异常。若有可用的更早版本未建关联表的副本，加验从该版本连续迁移。
- [ ] **回滚库。** 在升级后的测试副本对本次迁移执行一步 `down`，比对空表 DDL、复合主键、外键、级联规则及目标索引与原迁移一致。再次执行 `up`，确认表和索引消失。只用副本执行回滚。

### Dispatch 端到端验证

测试放在 `codeg-acp/src/acp/session_messages.rs` 的测试模块，沿实际 manager、连接命令和回合结算路径。用可控的 ACP 连接捕获 prompt 和控制回合结束，断言队列状态，不靠 sleep 等真实任务刚好同秒结束。`turn_delivery_service` 的原三结果用例继续断言仍入队三行。

- [ ] 先积累三条委托结果（至少一条失败），再使接收方空闲。捕获一个 prompt、三个 ID 及三个正确的结果状态。在 CLI 看见 prompt 前，三个输入已绑定同一回合。令接收回合成功结束，确认三行分别为 `completed`，第四条晚到结果独立投递。
- [ ] 单条委托结果与旧文本逐字节比较，包括空结果兜底。按「委托结果 A、普通消息、委托结果 B、定向答复、历史结果」入队，逐次结束回合，确认无越队、普通消息与两个未标委托结果项单发。再测同一结果触发定向答复与委托策略且收件人相同，仍只产生一条未标批量的定向答复。
- [ ] 9 条连续结果分为 8+1。用超限正文验证 64 KiB 边界、队首超限可单发。用多字节文本和自带分隔行的正文验证显示、文件引用和每个 ID 的跳转。
- [ ] 接收方忙时仅投递一条 steer，覆盖原生注入成功、拒绝解绑和 `PromptRequired` 等回落情形。空闲判断后由另一个 prompt 抢占连接，验证本次不吞队列消息。覆盖扩展明确拒绝、取消、重路由结果及改写后的显示。
- [ ] 模拟批中第二条快照失效和数据库写入失败，确认整笔事务回滚，仍有资格的行可再次选取。模拟提交门拒绝，确认整批回到 `queued`、绑定清空且无 CLI prompt。令 CLI 在收到命令后立即完成，确认不存在补绑窗口。
- [ ] 分别在 `admitted` 未激活和已 `activate` 时重启。验证前者回队、后者为 `interrupted`，两次恢复幂等，已完成和启动后新收的行不受影响。
- [ ] 混合不同 hop、相同 hop 不同 ID，核对回合因果字段来自预定代表行。随后从接收回合再发定向消息，验证第 8 跳可入队、第 9 跳记失败，原生 steer 的因果恢复用例继续通过。

### 浏览器实测

- [ ] 在最终集成 worktree 内准备真实库副本和测试目录。用 `cargo build --no-default-features --features server-bin --bin codeg-server` 构建服务，设 `CODEG_HOST=127.0.0.1`、`CODEG_PORT=3998`、`CODEG_DATA_DIR` 为副本目录、`CODEG_STATIC_DIR` 为本次 `out`、`CODEG_MCP_BIN` 为本次伴生进程的绝对路径，配置测试 token。记录进程 PID。
- [ ] 用浏览器登录 `http://127.0.0.1:3998`。打开一个原来有关联和委派子会话的详情页，验证关联区已消失，Digest 可读、可答，Brief 可展开和收起，侧栏仍能进入委派子会话。在 `/mobile` 文件抽屉重复检查。用真实智能体调用 `get_session_info`，确认可读委派子会话且结果没有独立关联区。
- [ ] 让父会话先派发三个标记不同的子任务，并以可控方式保持父回合忙碌。确认三个子任务均已完成且回投已入队，再让父回合正常结束。检查父会话仅收到一个回合、一个 prompt 中三份结果及来源。刷新页面再核对三份结果，验证批内 ID 的跳转。另发一条普通消息和一条定向答复，验证都单发。
- [ ] 仅停止记录的测试 PID。发布说明写清协作入口删除、Web 静态资源同步更新、关联数据的回滚限制和批量结果在聊天记录中的显示方式。

## 五、已知风险

1. 收件人从空闲变忙、扩展拒绝以及进程中断都发生在共享发送管线。第二节把可确认未提交、明确拒绝和 CLI 接收情况未知分开处理。已激活后进程中断，最坏一次中断 8 条结果，恢复时不会自动重放。
2. 一个回合只有一套因果字段。混合来源按最大 hop 归属，低 hop 的结果可能因此更早触到后续发送上限。每条原始消息的因果字段仍可独立检查。
3. 合批消息头跨 Rust、CLI 记录和前端解析。损坏或被扩展改写到无法解析时，正文仍可阅读，该批的结构化来源和跳转会降级。
