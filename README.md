# TasksTracer

**TasksTracer** 是一个基于 **Tauri v2 + Rust + SQLite (`rusqlite` bundled) + Vue 3 + TypeScript + Tailwind CSS v4** 构建的本地优先（Local-First）敏捷项目管理与缺陷追踪桌面应用，对标 Jira 的核心研发协同体验。

## 核心功能特性

1. **多项目与敏捷问题追踪体系**
   - 支持创建与切换多个项目空间（自动生成类似 `TT-1`、`OPS-1` 的递增问题编号 Key）。
   - 完整问题层级：**史诗 (Epic)**、**用户故事 (Story)**、**研发任务 (Task)**、**缺陷 (Bug)**、**子任务 (Subtask)**。
   - 多维属性管理：工作流状态（`Backlog` / `To Do` / `In Progress` / `In Review` / `Done`）、五级优先级、经办人/报告人、故事点（Story Points）、所属模块、自定义标签与截止日期逾期提示。

2. **敏捷看板（Kanban Board）与泳道视图**
   - 支持跨列与列内顺滑拖拽流转（自动归一化列内 `position` 顺序并持久化至 SQLite）。
   - 同时提供卡片无障碍快捷流转按钮（`←` / `→`），支持按**标准列**、**经办人泳道**、**优先级泳道**分组以及按迭代范围筛选。

3. **待办池（Backlog）与 Scrum Sprint 迭代管理**
   - 支持规划新 Sprint、启动活跃迭代（单项目并发唯一约束）、拖拽分配任务至迭代或待办池。
   - **完成迭代结算弹窗**：自动汇总已完成与未完成任务数量，并支持一键将未完成任务顺延至下一计划迭代或退回产品待办池。

4. **问题详情抽屉、时间追踪与审计历史**
   - **子任务拆解**：在父问题详情页回车快速拆解子任务、一键勾选完成并实时计算完成百分比进度条。
   - **工时追踪（Time Tracking）**：记录预估工时（Original Estimate）与实际工作日志明细（Worklogs），自动汇总已耗工时并在超支时高亮预警。
   - **讨论评论与完整审计日志（Audit History）**：所有问题创建、状态流转、优先级调整、经办人变更、工时登记与评论均自动记录时间线审计流水。

5. **研发效能统计仪表盘与全局检索**
   - 内置 **活跃迭代燃尽图（SVG Sprint Burndown）**、工作流状态占比、优先级风险分布、问题类型结构、团队成员负载与工时对比，以及实时研发审计动态流。
   - 全局快捷键：`Ctrl+K` 唤起全局命令与跨项目问题搜索面板；非输入态按 `C` 快速新建问题；`Esc` 关闭弹窗或抽屉。

6. **深色/浅色主题、中英文切换与 JSON 全量备份**
   - 一键切换高对比度 **深色 / 浅色主题** 与 **简体中文 / English** 双语界面。
   - 支持将本地 SQLite 数据库完整导出为结构化 **JSON 快照文件**，并支持事务级一键恢复导入。

---

## 目录结构

```text
TasksTracer/
├── src/                        # Vue 3 + TypeScript + Pinia + Tailwind CSS 前端
│   ├── components/
│   │   ├── backlog/            # 待办池与 Scrum Sprint 迭代规划视图
│   │   ├── board/              # 敏捷拖拽看板与泳道视图
│   │   ├── common/             # 语义化类型/状态/优先级徽章与成员头像组件
│   │   ├── epics/              # Epic 史诗路线图与关联进度视图
│   │   ├── issues/             # 多维排序与行内编辑的问题列表表格视图
│   │   ├── layout/             # 侧边栏项目切换器与顶栏筛选工具条
│   │   ├── modals/             # 问题详情抽屉、新建弹窗与 Ctrl+K 命令面板
│   │   ├── reports/            # 统计仪表盘与 SVG 迭代燃尽图
│   │   └── settings/           # 项目配置、团队成员管理与 JSON 备份恢复
│   ├── i18n/                   # 中英文双语词典 (zh-CN / en-US)
│   ├── services/               # Tauri IPC 调用与浏览器预览回退适配层
│   ├── stores/                 # Pinia 状态管理 (workspace & preferences)
│   └── types/                  # 前后端对齐的领域模型类型定义
└── src-tauri/                  # Tauri v2 + Rust + rusqlite 本地存储后端
    ├── src/
    │   ├── models.rs           # 序列化领域结构体
    │   ├── db.rs               # SQLite WAL 建表、种子数据、事务 CRUD 与单测
    │   ├── commands.rs         # Tauri IPC 命令处理器
    │   └── lib.rs              # Tauri 插件与状态注册入口
    └── tauri.conf.json         # Tauri 窗口与构建配置
```

---

## 快速启动与构建

### 环境依赖
- **Node.js** >= 20
- **Rust** >= 1.85 (`stable-x86_64-pc-windows-msvc` / macOS / Linux)
- **Windows C++ 构建工具**：在 Windows 上编译 Tauri 桌面端需安装 **Visual Studio 2022 Build Tools**（勾选“使用 C++ 的桌面开发”以提供 `link.exe` / MSVC 工具链）及 WebView2 Runtime：
  ```powershell
  winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
  ```

### 安装前端依赖
```bash
npm install
```

### 启动 Tauri 桌面开发模式
```bash
npm run tauri:dev
```

### 仅启动前端浏览器预览模式
（前端内置同构本地存储回退引擎，也可直接在浏览器中预览完整交互）
```bash
npm run dev
```

### 运行后端 SQLite 单元测试与前端类型构建检查
```bash
npm run build
cd src-tauri && cargo test
```

### 打包桌面端安装包
```bash
npm run tauri:build
```

打包成功后，各平台的安装包会自动整理到项目根目录的 `release/bundle` 文件夹。请从中下载与当前操作系统匹配的安装包。
