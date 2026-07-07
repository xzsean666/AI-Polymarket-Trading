# 程序流程图 / Program Flow

> AI 驱动的 Polymarket 交易系统 —— 端到端流程文档。
> 图使用 [Mermaid](https://mermaid.js.org/),GitHub / VS Code 可直接渲染。
> 代码引用格式为 `crate/文件:行`,便于点击跳转。

---

## 1. 组件总览

系统是一个 Rust workspace,`apps/api-server` 是入口,业务逻辑集中在 `crates/app-orchestrator` 的 `TradingAgent`,它编排其余各 crate。

```mermaid
flowchart TD
    subgraph Client["调用方 (受网络白名单限制)"]
        HTTP["HTTP 请求\nPOST /runs, POST /monitor/cycle\nGET /account/*, /trading-records"]
    end

    subgraph App["apps/api-server"]
        MAIN["main.rs\n加载配置 + 可选 API Key\n启动监控循环"]
        ROUTER["lib.rs\naxum Router + authorize()"]
    end

    subgraph Agent["crates/app-orchestrator :: TradingAgent"]
        RUN["run() 单次决策工作流"]
        MON["run_monitor_cycle() 持仓监控"]
    end

    subgraph Crates["领域 crate"]
        RE["reasoning-engine\n搜索计划 + 证据分析"]
        LLM["llm-core\nOpenAI / 启发式"]
        SC["search-client\n新闻/社媒证据"]
        MF["market-finder\nGamma 市场发现"]
        RISK["risk-engine\n风控闸门"]
        TE["trade-engine\n下单 / 清算执行"]
        AC["account-client\nData API 持仓/盈亏"]
        AUD["audit-log\n审计 + 交易记录落盘"]
        PM["prompt-manager\n提示词模板"]
    end

    subgraph External["外部服务"]
        OPENAI["LLM 接口"]
        SEARCH["Search API"]
        GAMMA["Polymarket Gamma"]
        DATAAPI["Polymarket Data API"]
        CLOB["Polymarket CLOB (下单)"]
        POLY["Polygon RPC / CTF (清算)"]
    end

    HTTP --> ROUTER --> MAIN
    ROUTER --> RUN
    ROUTER --> MON
    MAIN -. 启动即 spawn .-> MON

    RUN --> RE & MF & RISK & TE & AC & AUD
    MON --> RE & MF & RISK & TE & AC & AUD
    RE --> LLM & PM
    LLM --> OPENAI
    SC --> SEARCH
    MF --> GAMMA
    AC --> DATAAPI
    TE --> CLOB
    TE --> POLY
    RUN --> SC
```

**执行模式(`ExecutionMode`)贯穿全流程:**

| 模式 | 是否搜索/分析 | 是否过风控 | 是否下单 |
|---|---|---|---|
| `research_only` | ✅ | ✅(仅评估) | ❌ 永不下单 |
| `dry_run` | ✅ | ✅ | ⚠️ 本地模拟,不触达交易所 |
| `live_trade` | ✅ | ✅(需 `allow_live_trading=true`) | ✅ 真实签名下单 |

---

## 2. 启动流程

```mermaid
flowchart TD
    A["main() 启动"] --> B["load_config(path)\n读取 TOML"]
    B --> C["apply_env_overrides\n环境变量覆盖"]
    C --> D["normalize_config\n去空格/规整"]
    D --> E{"application.api_key_env\n是否配置?"}
    E -->|是| F["加载 API Key\n开启鉴权"]
    E -->|否| G["无鉴权模式\n(依赖网络层)"]
    F --> H["TradingAgent::from_config"]
    G --> H
    H --> H1["构建 LLM / 搜索 / 市场发现\n风控 / 交易执行 / 清算 / 账户 / 审计"]
    H1 --> I{"monitor.enabled?"}
    I -->|是| J["tokio::spawn 监控循环\nrun_monitor_loop()"]
    I -->|否| K["跳过监控"]
    J --> L["axum::serve 监听 bind_address"]
    K --> L
```

- 代码:`apps/api-server/src/main.rs:34`、`app-orchestrator/src/lib.rs:73` (`from_config`)、`:1258` (`load_config`)。
- `trade_execution.provider` 决定注入 `GuardedTradeEngine`(dry/guarded)还是 `PolymarketClobTradeEngine`(真实下单):`build_trade_executor` `:1507`。
- `cleanup.provider` 同理决定 `GuardedPositionCleanupEngine` vs `PolymarketCtfCleanupEngine`:`build_cleanup_executor` `:1520`。

---

## 3. 核心交易工作流 `run()`

单次"提问 → 决策 →(可选)下单"的主流程。代码:`app-orchestrator/src/lib.rs:710`。

```mermaid
flowchart TD
    START["POST /runs\nRunRequest{question, execution_mode, ...}"] --> AUTH["authorize()\n(有 key 才校验)"]
    AUTH --> Q{"question 为空?"}
    Q -->|是| E400["400 Bad Request"]
    Q -->|否| MODE["解析 execution_mode\n(缺省用配置默认)"]

    MODE --> PF1["resolve_portfolio_snapshot()①\n加载持仓 + AI入场增强 + 日亏输入"]
    PF1 --> GUARD{"live 且 未配置账户/未开同步?"}
    GUARD -->|是| EGUARD["报错拒绝\n(防幻影空仓)"]
    GUARD -->|否| SP

    SP["02 build_search_plan\nLLM 生成关键词+查询"] --> EV["03 collect_search_evidence\n最多4条查询, 单条失败可容忍"]
    EV --> FM["04 find_markets\nGamma 市场发现 + 打分"]
    FM --> SEL["05 select_market\n(持仓市场优先, 需区分度)"]
    SEL --> AN["06 analyze_evidence\nLLM 产出 TradeDecision"]
    AN --> ENR["07 enrich_decision\n补市场概率/edge; 无市场则降级 needs_review"]

    ENR --> COV["08 计算证据覆盖度\nevidence_coverage"]
    COV --> LOCK{"execution_mode\n= research_only?"}
    LOCK -->|否| CRIT["获取 execution_lock\n临界区内 resolve_portfolio_snapshot()②\n重取最新敞口"]
    LOCK -->|是| NOLOCK["不加锁"]
    CRIT --> RISK
    NOLOCK --> RISK

    RISK["risk_engine.evaluate_with_context\n(见第5节)"] --> ALLOW{"风控通过\n且 非 research_only?"}
    ALLOW -->|否| SKIP["跳过下单"]
    ALLOW -->|是| BUILD["09 build_order_request\n滑点受限限价单"]
    BUILD --> EXEC["trade_executor.execute\n(见第6节)"]

    EXEC --> STATUS["final_status_for\n汇总最终状态"]
    SKIP --> STATUS
    STATUS --> WRITE["10 写审计记录 (audit-log)\n+ AI交易记录 + PnL趋势 + 持仓归因"]
    WRITE --> RESP["11 返回 WorkflowResponse"]
```

**关键点**
- ① 与 ② 两次 `resolve_portfolio_snapshot`:第一次给"市场选择"用(持仓市场优先),第二次在**执行锁临界区内**重取,保证风控看到最新敞口,防止连续 run 基于过期持仓突破 `max_total_exposure`。代码 `:926`。
- 账户同步失败时,对**可下单模式 fail-closed**(拒绝在未知持仓上交易);仅 `research_only` 放行:`load_account_snapshot_for_run` `:1124`。
- LLM 分析异常 → 降级为保守 `no_trade` 并照常记录,绝不中断流程:`reasoning-engine/src/lib.rs:141`。
- 证据质量闸门:买入动作若缺乏"近 7 天高质量来源"会被降级为 `no_trade`:`reasoning-engine/src/lib.rs:182`。

---

## 4. 证据与决策子流程

```mermaid
flowchart LR
    subgraph Search["搜索证据"]
        SQ["search_queries (≤4)"] --> SAPI["search-client"]
        SAPI --> DEDUP["合并/去重结果"]
    end
    subgraph Reason["推理"]
        DEDUP --> RANK["按新鲜度+来源分级排序\nsource_tier 只认 URL 域名"]
        RANK --> PROMPT["渲染 analyze_search_evidence 提示词"]
        PROMPT --> CALL["LLM 调用"]
        CALL -->|成功| PARSE["解析 TradeDecision\nsanitize: 概率/置信度夹到[0,1]"]
        CALL -->|失败/超时| FALLBACK["保守 no_trade"]
        PARSE --> GATE["证据质量闸门\n无新鲜高质量源→降级 no_trade"]
    end
    GATE --> OUT["TradeDecision\n(action, probability, edge, confidence, ...)"]
    FALLBACK --> OUT
```

- 来源分级防伪造:标题里写 "Reuters" 无效,只按 URL 注册域名判级:`reasoning-engine/src/lib.rs:341`。
- LLM 数值净化(非有限值回退):`llm-core/src/lib.rs:372`。

---

## 5. 风控闸门顺序 `risk-engine`

`evaluate_with_context` 按顺序逐条检查,任一不过即 `rejected`。代码:`crates/risk-engine/src/lib.rs:51`。

```mermaid
flowchart TD
    S["开始"] --> V1["风控参数/组合快照\n数值有效性"]
    V1 --> V2{"是 sell 动作?"}
    V2 -->|是| RJ1["拒绝: 卖出走监控退出闸门"]
    V2 -->|否| V3["日亏 ≥ max_daily_loss? → 拒绝"]
    V3 --> V4["live 但 allow_live_trading=false? → 拒绝"]
    V4 --> V5["无选中市场 / no_trade / needs_review? → 拒绝"]
    V5 --> V6["市场未激活/已关闭/不接单? → 拒绝"]
    V6 --> V7["缺 YES/NO token / 缺价格时间戳? → 拒绝"]
    V7 --> V8["价格陈旧 > max_price_staleness? → 拒绝"]
    V8 --> V9["超 max_open_markets(新市场)? → 拒绝"]
    V9 --> V10["持仓侧概率止损信号? → 拒绝"]
    V10 --> V11["到期时间: 已过/太远? → 拒绝"]
    V11 --> V12["证据数量/来源数不足? → 拒绝"]
    V12 --> V13["存在反向持仓(双向持有)? → 拒绝"]
    V13 --> V14["同向持仓: 触发止损/亏损禁加仓? → 拒绝"]
    V14 --> V15["流动性 < min_liquidity? → 拒绝"]
    V15 --> V16["置信度 < min_confidence? → 拒绝"]
    V16 --> V17["缺 edge / edge 非有限? → 拒绝"]
    V17 --> V18{"临近到期窗口?"}
    V18 -->|是| V18a["侧价过高 / edge 低于近close要求? → 拒绝"]
    V18 --> V19["edge < min_probability_edge? → 拒绝"]
    V19 --> V20["单笔/单市场/总敞口超限? → 拒绝"]
    V20 --> OK["✅ 通过: risk_checks_passed"]
    V18a --> V19
```

> 卖出/退出走单独的 `evaluate_exit`(校验方向匹配、数量不超持仓、市场可交易、价格新鲜等)。代码 `:410`。

---

## 6. 交易执行 `trade-engine`

`TradeExecutor::execute` 依 provider 与 execution_mode 分流。代码:`crates/trade-engine/src/lib.rs`。

```mermaid
flowchart TD
    IN["execute(order, risk_result, mode)"] --> RK{"risk 允许?"}
    RK -->|否| REJ["OrderStatus::Rejected"]
    RK -->|是| PROV{"provider?"}

    PROV -->|guarded| GM{"mode?"}
    GM -->|dry_run| DR["Status::DryRun\n本地接受, 不触达交易所"]
    GM -->|research_only| RO["Rejected(research_only 不下单)"]
    GM -->|live_trade| NI["Rejected(未实现签名下单)"]

    PROV -->|polymarket_clob| CL{"mode = live_trade?"}
    CL -->|否| GUARD["回退到 guarded 行为"]
    CL -->|是| LIVE["execute_live_order()"]

    LIVE --> SIGN["用 POLYMARKET_PK 构造签名者\n(非EOA 需 POLYMARKET_FUNDER)"]
    SIGN --> AUTHN["CLOB 认证"]
    AUTHN --> POST["limit_order + FAK\nbuild_sign_and_post"]
    POST --> CLASS{"响应状态?"}
    CLASS -->|success=false| FAIL["Status::Failed"]
    CLASS -->|Matched| ACC["Status::Accepted(已成交)"]
    CLASS -->|Unmatched/Canceled| NOFILL["Status::Rejected(未成交, 无仓位)"]
    CLASS -->|其他| WARN["Accepted + warn 待复核"]
```

**FAK(Fill-And-Kill)**:以滑点受限限价尽量立即成交,剩余自动撤销——不会留下系统不追踪的游离挂单;部分成交只会少于风控批准额度(风险方向保守)。代码 `:360`。

- 下单额换算:买入按 `amount / limit_price` 转成 token 数量;卖出直接用持仓 token 数。`order_size_for_clob` `:386`。
- 限价 = 参考价 × (1 ± 滑点),并按 tick 取整。`build_order_request` `:97`。

---

## 7. 持仓监控循环 `run_monitor_cycle`

定时(默认 900s; `production.sean.test.toml` 配 300s)扫描账户持仓,先清算(赎回/合并到 USDC),再对活跃持仓做止损判断。默认不跑搜索/LLM; 只有显式设置 `monitor.ai_analysis_enabled = true` 时才会做 AI 概率恶化分析。代码 `crates/app-orchestrator/src/lib.rs`。

```mermaid
flowchart TD
    T["定时触发 / POST /monitor/cycle"] --> LK["monitor_lock 防重入"]
    LK --> SNAP["sync_account_snapshot\n拉取持仓+盈亏, 落 PnL 趋势"]
    SNAP --> CLEAN["run_cleanup_cycle\n对可赎回/可合并/已到期持仓生成清算动作"]
    CLEAN --> LOOP{"逐个持仓\n(≤ max_positions_per_cycle)"}

    LOOP --> HASCLEAN{"该持仓已被清算处理?"}
    HASCLEAN -->|是| WNOTE["记 no_trade + 清算状态\n(转USDC流程接管)"]
    HASCLEAN -->|否| MAP{"能映射 side/token?"}
    MAP -->|否| FAILP["记失败, 待人工"]
    MAP -->|是| MATCH["market-finder 匹配当前市场"]
    MATCH --> STATE{"市场活跃?"}
    STATE -->|否| CLEANUP["记 no_trade + 需清算"]
    STATE -->|是| AICFG{"monitor.ai_analysis_enabled?"}

    AICFG -->|否| STOPONLY["只检查止损风控\n不搜索,不调用LLM"]
    AICFG -->|是| ANALYZE["搜索证据 + LLM 分析\n(持仓上下文,搜索计划按market id缓存)"]
    STOPONLY --> EXITCHK{"退出条件命中?"}
    ANALYZE --> EXITCHK
    EXITCHK -->|是| FORCE["强制 sell 决策\n(按开关 exit_on_*)"]
    EXITCHK -->|否| HOLD["保持持有"]
    FORCE --> EXITRISK["evaluate_exit 退出风控"]
    EXITRISK -->|允许且非research| SELL["构造退出单 + 执行卖出"]
    HOLD --> WRITE2
    SELL --> WRITE2["write_monitor_decision\n审计 + 交易记录"]
    WNOTE --> WRITE2
    CLEANUP --> WRITE2
    FAILP --> WRITE2
    WRITE2 --> LOOP
    LOOP -->|完成| REPORT["MonitorCycleReport\n(缓存供 /monitor/status)"]
```

> 监控的 `execution_mode` 独立于主流程(配置 `monitor.execution_mode`),因此可让主流程 live、监控仍 dry,或反之。默认 `monitor.ai_analysis_enabled=false`、`monitor.exit_on_probability_deterioration=false`,循环监控只靠确定性止损风险因子触发退出。

---

## 8. 清算流程 `cleanup`(链上 CTF)

将已结算/可合并的持仓换回 USDC/抵押物。代码:`build_position_cleanup_requests` `:690`、`PolymarketCtfCleanupEngine` `:471`。

```mermaid
flowchart TD
    P["账户持仓"] --> GRP["按 condition_id 分组\n(need cleanup 才纳入)"]
    GRP --> DECIDE{"判定动作"}
    DECIDE -->|缺 condition_id| MR["ManualReview"]
    DECIDE -->|负风险且可赎回| RNR["RedeemNegRisk"]
    DECIDE -->|可赎回| RED["Redeem"]
    DECIDE -->|可合并且有配对| MRG["Merge"]
    DECIDE -->|已关闭未结算| WAIT["WaitForResolution"]

    RNR --> EXEC{"cleanup 执行器"}
    RED --> EXEC
    MRG --> EXEC
    EXEC -->|guarded 或 非live| DRYC["DryRun / 记录, 不上链"]
    EXEC -->|ctf 且 live| G1{"allow_live_cleanup?"}
    G1 -->|否| RJC["拒绝"]
    G1 -->|是| G2{"负风险且未允许?"}
    G2 -->|是| RJC
    G2 -->|否| G3["校验 owner/proxy 与签名者一致\n(除非显式允许)"]
    G3 --> TX["Polygon RPC 提交\nredeem / merge / redeem_neg_risk"]
```

多重保险:`allow_live_cleanup`、负风险单独开关、proxy-owner 一致性校验,任一不满足即拒绝上链。

---

## 9. 数据落盘

每次 `run()` / 监控决策都会持久化,供复盘与学习:

```mermaid
flowchart LR
    DEC["决策 + 风控 + 订单"] --> AUD["审计记录\ndata/audit/*"]
    DEC --> TR["AI 交易记录\ndata/trading-records/*"]
    SNAP2["账户快照"] --> PNL["PnL 趋势样本\n(日亏熔断输入源)"]
    SNAP2 --> OUT["持仓结果归因\n(盈亏 + AI 入场关联)"]
```

- 目录由 `audit.directory` 与 `account.trading_records_directory` 配置。
- 日亏熔断 `compute_daily_realized_pnl` 从 PnL 趋势取当日基线求差:`:161`。

---

## 附:HTTP 接口一览

| 方法/路径 | 作用 |
|---|---|
| `GET /health` | 健康检查(无需鉴权) |
| `POST /runs` | 触发单次交易工作流 |
| `POST /monitor/cycle` | 手动触发一次监控循环 |
| `GET /monitor/status` | 监控状态 + 最近一次报告 |
| `GET /account/snapshot` | 同步并返回账户快照 |
| `GET /account/pnl-trend` | PnL 趋势 |
| `GET /account/position-outcomes` | 持仓结果归因 |
| `GET /trading-records` | AI 交易记录 |
| `GET /accounts/log` | 账户事件日志 |

> 除 `/health` 外,配置了 `application.api_key_env` 时均需 `Authorization: Bearer <key>` 或 `x-api-key`。代码:`apps/api-server/src/lib.rs:172`。
