# workspace_lib

本项目的**项目管理**能力库：封装项目（project）、项目特性（feature）、项目版本（version）、
版本日志（version_log）、项目日志（log）、设计文件（design_file）、设计类型（design_type）、
设计版本（design_version）、版本对象映射（design_version_object）、文件变动日志（design_file_log）
以及设计保存编排（`save_design`，每次保存即升版并写入映射 / 日志 / 最新版本信息）。

- MCP 服务规范：[`docs/mcp.md`](docs/mcp.md)（65 个工具、统一插件规范 / MCP 约定）
- 添加本机文件 / 目录：`import_design` 把可编辑的设计文件（cdr/psd/ai/indd/dwg/dxf/svg/pdf/pcraft/ecproj/fcproj/deckcraft/designcraft 等）经 `libostfil` 迁移进 storage 并创建 `design_files` / `design_versions` / `design_version_objects` / `design_file_logs`；选择目录时按目录规则（`design_dir_rules`：path / suffix / has_file，内置含 `screen.json` 或 `.screen` 后缀 → screen）匹配设计类型，screen 目录复用 `upgrade_screen_design` 注册。`design_dir_match` 返回匹配结果，`design_dir_rule_*` 提供规则 CRUD。
- screen 大屏文件集成：`screen_work_dir_list` 列出 `<run_dir>/screen/*.screen` 工作目录与注册状态；
  `upgrade_screen_design` 供 `screen_plugins` 在 edit / sync / publish / 首次加载优化成功后自动记录版本、
  版本对象映射、文件变动日志与最新版本，也供 workspace_ui 注册已有 `.screen` 工作目录。
- 页面与插件不直连 `database.dll` / `sysinfo.dll` / `libostfil.dll`，项目管理统一走本库；
- 其它本地能力库的 MCP 规范：`../material_lib/docs/mcp.md`、
  `../info_lib/docs/mcp.md`（即 `setting_lib`，基础信息 / 设置读写修改）、
  `../designsoft_lib/docs/mcp.md`
