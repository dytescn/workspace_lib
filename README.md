# workspace_lib

本项目的**项目管理**能力库：封装项目（project）、项目特性（feature）、项目版本（version）、
版本日志（version_log）、项目日志（log）、设计文件（design_file）、设计类型（design_type）、
设计版本（design_version）以及设计保存编排（`save_design`）。

- MCP 服务规范：[`docs/mcp.md`](docs/mcp.md)（44 个工具、统一插件规范 / MCP 约定）
- 页面与插件不直连 `database.dll` / `sysinfo.dll` / `libostfil.dll`，项目管理统一走本库；
- 其它本地能力库的 MCP 规范：`../material_lib/docs/mcp.md`、
  `../info_lib/docs/mcp.md`（即 `setting_lib`，基础信息 / 设置读写修改）、
  `../designsoft_lib/docs/mcp.md`
