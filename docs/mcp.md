# workspace_lib MCP 服务

> 状态：接口文档（对应 `workspace_lib` 1.0.11+ 的 FFI）
> 更新日期：2026-12-19
> 打包产物：`target/release/workspace_lib.dll`
> 底层接口：`post_setup`、11 组 CRUD、`post_project_archive` / `post_project_restore` / `post_save_design` / `post_design_version_history` / `post_open_design` / `post_screen_work_dir_list` / `post_upgrade_screen_design` / `post_import_design` / `post_design_dir_match`

本文把 `workspace_lib` 的 65 个 FFI 接口整理为 MCP 工具：工具名、输入结构、
错误语义与实现注意事项。MCP server 由宿主实现，底层通过 FFI 调用
`workspace_lib.dll`，也可以直接依赖本 crate 的 `rlib`。

`workspace_lib` 封装项目 / 工作区业务数据、设计文件与设计版本，以及保存编排；
**本项目的项目管理工作（项目、特性、版本、设计文件、设计版本、保存编排）统一由
`workspace_lib` 承担**，页面不直连 `database.dll`、`sysinfo.dll` 或 `libostfil.dll`。

---

## 1. 工具映射规则

| 项 | 规则 |
| --- | --- |
| 工具名 | `workspace_` + FFI-Symbol（如 `workspace_project_list`） |
| 底层符号 | `post_` + FFI-Symbol（如 `post_project_list`） |
| HTTP（可选） | `POST /workspace_lib` + `FFI-Symbol: project_list` |
| 输出外壳 | `{ "code": 200, "data": {}, "msg": "success" }` |
| 只读工具 | `*_list` / `*_get` |
| 写工具 | `*_create` / `*_update` / `*_delete` / `setup` / `*_archive` / `*_restore` / `save_design` / `import_design` |

MCP 侧建议：

- 工具结果同时返回 `content`（摘要）与 `structuredContent`（原始 `{code,data,msg}`）；
- `code=200` 时 `isError=false`；其余 `isError=true`，文本使用 `msg`；
- FFI 返回 `-1` / `-2` 视为 server 内部错误。

---

## 2. 调用约定

### 2.1 FFI

```c
int post_project_list(const char *json_in, char *json_out);
```

| 项 | 约定 |
| --- | --- |
| `json_in` | NUL 结尾 UTF-8 JSON；`setup` 可为空 / `null` |
| `json_out` | 至少 1 MB（1048576 字节，含结尾 NUL） |
| 返回值 | `0` 已写入；`-1` 输出指针为空；`-2` 输出超过 1 MB |
| 字段命名 | `snake_case` |
| 时间 | 本地时间字符串 |
| 输出缓冲 | 1 MB |

### 2.2 错误码

| code | 含义 |
| --- | --- |
| `200` | 成功 |
| `400100` | `json_in` 为空 |
| `400101` | 入参不是合法 UTF-8 |
| `400102` | JSON 解析失败 / 请求不是对象 |
| `400103` | 必填字段为空 / 没有可更新字段 |
| `400104` | 非法参数（未知字段、非法过滤字段、缺 `id`/`uuid`、非法 `order`） |
| `404100` | 资源不存在（项目 / 特性 / 版本 / 设计文件等统一码） |
| `409100` | 唯一键冲突（`uuid`） |
| `500100` | 打开数据库失败 |
| `500101` | SQL 执行失败 |
| `500102` | 输出超过 1 MB |
| `500200` | 当前目录 / 工作目录 / 版本目录准备失败 |
| `500300` | 设计文件 / 封面导出失败 |
| `500400` | `ostfil` 归档失败或记录写入失败 |

---

## 3. 资源与字段

10 个资源共用一套 CRUD 语义：

| 资源 | 表 | 字段 | 必填 | 软删除 | 搜索字段 |
| --- | --- | --- | --- | --- | --- |
| `project` | `projects` | `organ_uid`、`create_by`、`pro_tpl_uid`、`cover`、`name`、`description`、`sort`、`schedule`、`is_private`、`is_archived`、`archive_time`、`open_begin_time`、`open_task_private`、`begin_time`、`end_time`、`recycle_time`、`is_recycled`、`auto_update_schedule` | `name` | 是 | `name`、`description` |
| `feature` | `project_features` | `project_uid`、`name`、`description` | `project_uid` | 否 | `name`、`description` |
| `version` | `project_versions` | `project_uid`、`name`、`description`、`start_time`、`publish_time`、`plan_publish_time`、`schedule`、`status`、`features_uid` | `project_uid` | 否 | `name`、`description` |
| `version_log` | `project_version_logs` | `staff_uid`、`content`、`remark`、`log_type`、`task_uid`、`project_uid`、`features_uid` | `project_uid` | 否 | `content`、`remark` |
| `log` | `project_logs` | `project_uid`、`task_uid`、`staff_uid`、`content`、`remark`、`log_type`、`action_type`、`to_staff_uid`、`is_comment` | `project_uid` | 否 | `content`、`remark` |
| `design_file` | `design_files` | `project_uid`、`organ_uid`、`flow_uid`、`type_uid`、`name`、`description`、`create_by`、`cover`、`fuid`、`latest_version_uuid`、`latest_version_name` | `project_uid`、`name` | 否 | `name`、`description` |
| `design_type` | `design_types` | `type_name`、`icon`、`extra` | `type_name` | 否 | `type_name` |
| `design_version` | `design_versions` | `cover`、`design_uid`、`child_uid`、`soft_ver`、`name`、`logs`、`fuid`、`create_by` | `design_uid` | 否 | `name`、`logs` |
| `design_version_object` | `design_version_objects` | `design_uid`、`version_uuid`、`project_uid`、`db_name`、`collection`、`object_uid`、`object_info` | `version_uuid` | 否 | `object_uid`、`object_info` |
| `design_file_log` | `design_file_logs` | `design_uid`、`project_uid`、`version_uuid`、`action`、`content`、`remark`、`create_by` | `design_uid` | 否 | `content`、`remark` |

每个资源都有：

```text
workspace_<resource>_list
workspace_<resource>_get
workspace_<resource>_create
workspace_<resource>_update
workspace_<resource>_delete
```

---

## 4. 通用输入结构

### 4.1 `list`

```json
{
  "page": 1,
  "page_size": 20,
  "include_deleted": false,
  "order": "id DESC",
  "filter": {
    "project_uid": "p-1",
    "name_like": "海报",
    "keyword": "海报"
  }
}
```

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `page` | int | 默认 1 |
| `page_size` | int | 默认 20，上限 200 |
| `limit` | int | 替代分页，范围 1–1000；设置后 offset=0 |
| `include_deleted` | bool | 仅对软删除资源有效 |
| `order` | string | 逗号分隔；字段 + 可选 `asc` / `desc`；非法值回退默认 `id DESC` |
| `filter` | object | 等值过滤；字段必须在资源字段内 |
| `filter.keyword` | string | 在资源 `search` 字段内做 `LIKE` |
| `filter.<field>_like` | string | 对指定字段做 `LIKE` |

响应：

```json
{ "list": [], "page": 1, "page_size": 20, "total": 0 }
```

### 4.2 `get`

```json
{ "id": 12, "include_deleted": false }
```

或 `{ "uuid": "..." }`；至少一个。响应为单条记录。

### 4.3 `create`

```json
{
  "uuid": "可选",
  "name": "必填字段示例",
  "description": "..."
}
```

- 必填字段见资源表；
- 可选 `uuid`，缺省自动生成；
- 字段必须在资源字段内，未知字段返回 `400104`；
- 响应：

```json
{ "id": 1, "uuid": "...", "record": {} }
```

### 4.4 `update`

```json
{ "id": 12, "name": "新名称", "description": "..." }
```

- 定位 `id` 或 `uuid`；
- 只接受资源字段，未知字段 `400104`；
- 至少一个字段，否则 `400103`；
- 响应为更新后的记录。

### 4.5 `delete`

```json
{ "id": 12, "hard": false }
```

- 软删除资源默认写 `deleted_at`；
- `hard=true` 物理删除；
- 响应 `{ "deleted": true, "hard": false }`。

---

## 5. 工具清单（53）

### 5.1 初始化

| 工具 | FFI-Symbol | 说明 | 输入 |
| --- | --- | --- | --- |
| `workspace_setup` | `setup` | 建 11 张表与索引（幂等，含旧库列迁移） | 空 / `null` |

### 5.2 项目

| 工具 | FFI-Symbol | 说明 |
| --- | --- | --- |
| `workspace_project_list` | `project_list` | 项目分页列表 |
| `workspace_project_get` | `project_get` | 项目详情 |
| `workspace_project_create` | `project_create` | 新建项目（`name` 必填；只写 `projects`，不生成版本 / 日志） |
| `workspace_project_update` | `project_update` | 更新项目 |
| `workspace_project_delete` | `project_delete` | 删除项目（软删除） |
| `workspace_project_archive` | `project_archive` | 归档 / 取消归档（`archived`，默认 `true`） |
| `workspace_project_restore` | `project_restore` | 从回收站恢复 |

### 5.3 项目特性

| 工具 | FFI-Symbol | 说明 |
| --- | --- | --- |
| `workspace_feature_list` | `feature_list` | 特性列表 |
| `workspace_feature_get` | `feature_get` | 特性详情 |
| `workspace_feature_create` | `feature_create` | 新建特性（`project_uid` 必填） |
| `workspace_feature_update` | `feature_update` | 更新特性 |
| `workspace_feature_delete` | `feature_delete` | 删除特性 |

### 5.4 项目版本

| 工具 | FFI-Symbol | 说明 |
| --- | --- | --- |
| `workspace_version_list` | `version_list` | 版本列表 |
| `workspace_version_get` | `version_get` | 版本详情 |
| `workspace_version_create` | `version_create` | 新建版本（`project_uid` 必填） |
| `workspace_version_update` | `version_update` | 更新版本 |
| `workspace_version_delete` | `version_delete` | 删除版本 |

### 5.5 版本日志 / 项目日志

| 工具 | FFI-Symbol | 说明 |
| --- | --- | --- |
| `workspace_version_log_list` | `version_log_list` | 版本日志列表 |
| `workspace_version_log_get` | `version_log_get` | 版本日志详情 |
| `workspace_version_log_create` | `version_log_create` | 新建版本日志 |
| `workspace_version_log_update` | `version_log_update` | 更新版本日志 |
| `workspace_version_log_delete` | `version_log_delete` | 删除版本日志 |
| `workspace_log_list` | `log_list` | 项目动态列表 |
| `workspace_log_get` | `log_get` | 项目动态详情 |
| `workspace_log_create` | `log_create` | 新建动态 / 评论 |
| `workspace_log_update` | `log_update` | 更新动态 |
| `workspace_log_delete` | `log_delete` | 删除动态 |

### 5.6 设计文件

| 工具 | FFI-Symbol | 说明 |
| --- | --- | --- |
| `workspace_design_file_list` | `design_file_list` | 设计文件列表 |
| `workspace_design_file_get` | `design_file_get` | 设计文件详情 |
| `workspace_design_file_create` | `design_file_create` | 新建设计文件（`project_uid`、`name` 必填） |
| `workspace_design_file_update` | `design_file_update` | 更新设计文件 |
| `workspace_design_file_delete` | `design_file_delete` | 删除设计文件 |

### 5.7 设计类型 / 设计版本

| 工具 | FFI-Symbol | 说明 |
| --- | --- | --- |
| `workspace_design_type_list` | `design_type_list` | 设计类型列表 |
| `workspace_design_type_get` | `design_type_get` | 设计类型详情 |
| `workspace_design_type_create` | `design_type_create` | 新建类型（`type_name` 必填） |
| `workspace_design_type_update` | `design_type_update` | 更新类型 |
| `workspace_design_type_delete` | `design_type_delete` | 删除类型 |
| `workspace_design_version_list` | `design_version_list` | 设计版本列表 |
| `workspace_design_version_get` | `design_version_get` | 设计版本详情 |
| `workspace_design_version_create` | `design_version_create` | 新建版本（`design_uid` 必填） |
| `workspace_design_version_update` | `design_version_update` | 更新版本 |
| `workspace_design_version_delete` | `design_version_delete` | 删除版本 |
| `workspace_design_version_object_list` | `design_version_object_list` | 版本对象映射列表（可按 `version_uuid` / `design_uid` 过滤） |
| `workspace_design_version_object_get` | `design_version_object_get` | 版本对象映射详情 |
| `workspace_design_version_object_create` | `design_version_object_create` | 新建版本对象映射（`version_uuid` 必填） |
| `workspace_design_version_object_update` | `design_version_object_update` | 更新版本对象映射 |
| `workspace_design_version_object_delete` | `design_version_object_delete` | 删除版本对象映射 |
| `workspace_design_file_log_list` | `design_file_log_list` | 设计文件变动日志列表（可按 `design_uid` / `project_uid` / `version_uuid` 过滤） |
| `workspace_design_file_log_get` | `design_file_log_get` | 文件变动日志详情 |
| `workspace_design_file_log_create` | `design_file_log_create` | 新建文件变动日志（`design_uid` 必填） |
| `workspace_design_file_log_update` | `design_file_log_update` | 更新文件变动日志 |
| `workspace_design_file_log_delete` | `design_file_log_delete` | 删除文件变动日志 |

### 5.8 保存编排

| 工具 | FFI-Symbol | 说明 | 输入 |
| --- | --- | --- | --- |
| `workspace_save_design` | `save_design` | 保存当前设计到 workspace 项目并升版（文件入 ostfil，元数据入数据库） | `{project_uid, file_name?, puid?, uuid?, ver?, object_info?}` |
| `workspace_design_version_history` | `design_version_history` | 版本更新历史（关联设计文件名） | `{project_uid?, design_uid?, limit?}`（二者至少一个） |
| `workspace_open_design` | `open_design` | 把 ostfil 中的设计文件取到本地临时路径并用对应软件打开 | `{uuid}` |

> `open_design` 按设计文件 `uuid` 查 `design_files.fuid`（为空时回退最新 `design_versions.fuid`），
> 从 `storage/<fuid>/original` 取回文件到系统临时目录并保留扩展名；打开动作统一委托
> **`designsoft_lib`**（`design_plugins` 插件，`./plugins/designsoft_lib/designsoft_lib.dll`）
> 的 `post_open`，并把设计类型（`design_types.type_name`，如 `cadcraft` / `vectorcraft`）作为
> `keyword` 传入：CorelDRAW 走 COM `OpenDocument`；ArtCraft 系设计软件（CadCraft / DeckCraft /
> DesignCraft / EffectCraft / FilmCraft / PDFCraft / PhotoCraft / VectorCraft）由便携包启动 GUI
> 并传入文件路径；其它已安装软件按注册表 exe 启动并传入文件路径。screen 类型仍走独立的
> `.screen` 工作目录启动分支。旧数据没有 `fuid` 时回退 `workspace/<name>` 本地文件。
>
> `save_design` 通过本地 `libary/coreldraw.dll` 插件完成当前文档另存
> （`doc_info` / `doc_save_as`）与封面导出（`doc_export`）：当前文档先导出到系统临时目录，
> 再经 `libostfil.post_storage` 归档，临时文件随即删除；**不创建 `workspace` 存储目录**，
> 文件本体保存在 ostfil（`./storage/<uuid>/`），`design_files.fuid` 与 `design_versions.fuid`
> 记录 ostfil uuid，其余元数据仍在 `database`。已不再依赖已移除的 `cdrimex.dll`。
>
> 每次 `save_design` 即一次文件升版：新增 `design_versions` 记录；在
> `design_version_objects` 写入版本 uuid 与 designdb 对象的映射（`db_name` = 设计文件 uuid、
> `collection` = `objects`、`object_uid` = 版本 uuid、`object_info` = 对象元信息 JSON，可由请求
> `object_info` 覆盖，仅记录映射、不直接写 designdb 内容）；在 `design_file_logs` 按
> `design_uid`（文件 uuid）记录 `create` / `upgrade` 变动；并更新
> `design_files.latest_version_uuid` / `latest_version_name` 为本次版本。
> 创建项目（`project_create`）不生成版本、映射或日志。

### 5.9 screen 大屏文件

| 工具 | FFI-Symbol | 说明 | 输入 |
| --- | --- | --- | --- |
| `workspace_screen_work_dir_list` | `screen_work_dir_list` | 列出 `<run_dir>/screen/*.screen` 工作目录、screen.json 与 design_files 注册状态 | `{app_dir?}` |
| `workspace_upgrade_screen_design` | `upgrade_screen_design` | 注册 / 升级 screen 设计文件：写版本、版本对象映射、文件变动日志，更新 latest_version，并补齐 screen.json 关联字段 | `{design_uid?/file_uuid?, work_dir?, name?, project?, project_uid?, register?, action?, version?, logs?, source_dir?}` |

> `upgrade_screen_design` 由 `screen_plugins` 的 `screen_edit` / `screen_sync` / `screen_publish` / 首次加载优化成功后自动调用（返回体带 `workspace` 字段），
> 也供 workspace_ui “添加大屏文件”注册 `.screen` 工作目录（`register: true` + `project_uid`）。
> 注册 / 升级时写入 `design_versions`、`design_version_objects`（`db_name` = 文件 uuid、`collection` = `objects`、`object_uid` = 版本 uuid、
> `object_info` 含 project / work_dir / web 版本与文件摘要）、`design_file_logs`（`design_uid` = 文件 uuid，`action` = `create` / `upgrade`，
> `remark` 记录来源 action），并更新 `design_files.latest_version_uuid` / `latest_version_name`；
> `screen.json` 只补缺失的 `file_uuid` / `file_name` / `project` / `project_dir`，不覆盖已有值。
> screen 工作目录查找优先 `screen.json` 的 `file_uuid` / `file_name` / `project`，其次按目录名（`yumen_screen98` → `yumen98.screen`）回退。

### 5.10 添加文件 / 目录匹配规则

| 工具 | FFI-Symbol | 说明 | 输入 |
| --- | --- | --- | --- |
| `workspace_import_design` | `import_design` | 导入本机文件/目录：可编辑设计文件迁移进 ostfil 并创建版本；目录按规则匹配（screen 注册）；`save_rule=true` 时保存目录匹配规则 | `{project_uid, path, type_uid?, type_name?, name?, description?, create_by?, save_rule?, rule_type?, pattern?}` |
| `workspace_design_dir_match` | `design_dir_match` | 目录匹配：返回是否命中规则及对应设计类型 | `{path}` |
| `workspace_design_dir_rule_list` | `design_dir_rule_list` | 目录匹配规则列表 | `{limit?, filter?}` |
| `workspace_design_dir_rule_get` | `design_dir_rule_get` | 目录匹配规则详情 | `{uuid}` |
| `workspace_design_dir_rule_create` | `design_dir_rule_create` | 新建目录匹配规则（`rule_type`、`pattern` 必填；`type_uid`/`type_name` 指定类型） | CRUD create |
| `workspace_design_dir_rule_update` | `design_dir_rule_update` | 更新目录匹配规则 | CRUD update |
| `workspace_design_dir_rule_delete` | `design_dir_rule_delete` | 删除目录匹配规则 | `{uuid}` |

> 目录规则 `rule_type`：`path`（精确目录路径）/ `suffix`（目录名后缀，如 `.screen`）/ `has_file`（目录内包含特征文件，如 `screen.json`）。
> 自定义规则优先于内置规则；内置规则：目录含 `screen.json` 或目录名以 `.screen` 结尾 → `screen` 类型。
> `import_design` 文件分支：按扩展名匹配 `design_types.extra`（再按软件名 `type_name`），支持 cdr/psd/ai/indd/dwg/dxf/dwt/pptx/ppt/deckcraft/designcraft/idml/ecproj/fcproj/fcmod/pcraft/pdf/vectorcraft/svg/svgz/lightcraft；经 `libostfil.post_storage` 迁移文件并写 design_files / design_versions / design_version_objects / design_file_logs。
> 目录分支：匹配到 `screen` 时复用 `upgrade_screen_design`（`register: true`）注册；其它目录类型暂不支持。

---

## 6. MCP 工具 Schema 示例

### 6.1 列表工具

```json
{
  "name": "workspace_project_list",
  "description": "分页查询项目，支持关键词、归档 / 回收站过滤。",
  "inputSchema": {
    "type": "object",
    "properties": {
      "page": { "type": "integer", "minimum": 1, "default": 1 },
      "page_size": { "type": "integer", "minimum": 1, "maximum": 200, "default": 20 },
      "limit": { "type": "integer", "minimum": 1, "maximum": 1000 },
      "include_deleted": { "type": "boolean", "default": false },
      "order": { "type": "string", "default": "id DESC" },
      "filter": {
        "type": "object",
        "properties": {
          "keyword": { "type": "string" },
          "name": { "type": "string" },
          "name_like": { "type": "string" },
          "is_archived": { "type": "integer" },
          "is_recycled": { "type": "integer" }
        },
        "additionalProperties": true
      }
    },
    "additionalProperties": false
  }
}
```

### 6.2 创建工具

```json
{
  "name": "workspace_design_file_create",
  "description": "新建设计文件；project_uid 与 name 必填。",
  "inputSchema": {
    "type": "object",
    "properties": {
      "uuid": { "type": "string" },
      "project_uid": { "type": "string", "minLength": 1 },
      "organ_uid": { "type": "string" },
      "flow_uid": { "type": "string" },
      "type_uid": { "type": "string" },
      "name": { "type": "string", "minLength": 1 },
      "description": { "type": "string" },
      "create_by": { "type": "string" },
      "cover": { "type": "string" }
    },
    "required": ["project_uid", "name"],
    "additionalProperties": false
  }
}
```

### 6.3 删除工具

```json
{
  "name": "workspace_project_delete",
  "description": "删除项目；默认软删除进回收站，hard=true 时物理删除。",
  "inputSchema": {
    "type": "object",
    "properties": {
      "id": { "type": "integer" },
      "uuid": { "type": "string" },
      "hard": { "type": "boolean", "default": false }
    },
    "anyOf": [
      { "required": ["id"] },
      { "required": ["uuid"] }
    ],
    "additionalProperties": false
  }
}
```

### 6.4 归档 / 恢复

```json
{
  "name": "workspace_project_archive",
  "description": "归档或取消归档项目。",
  "inputSchema": {
    "type": "object",
    "properties": {
      "id": { "type": "integer" },
      "uuid": { "type": "string" },
      "archived": { "type": "boolean", "default": true }
    },
    "anyOf": [
      { "required": ["id"] },
      { "required": ["uuid"] }
    ],
    "additionalProperties": false
  }
}
```

---

## 7. 输出

| 工具类型 | `data` |
| --- | --- |
| `setup` | `{ "tables": 11, "indexes": 30 }` |
| `*_list` | `{ "list": [], "page": 1, "page_size": 20, "total": 0 }` |
| `*_get` / `*_update` / `*_archive` / `*_restore` | 单条记录 |
| `*_create` | `{ "id": 1, "uuid": "...", "record": {} }` |
| `*_delete` | `{ "deleted": true, "hard": false }` |
| `save_design` | `{uuid, puid, file_name, fuid, storage_uuid, storage_size, sha256, version_uuid, version_name, latest_version_uuid, latest_version_name, object_uuid, log_uuid, cover}` |
| `design_version_history` | `{ "list": [], "total": 0 }`（每行含版本字段与 `design_name`） |
| `open_design` | `{uuid, name, path, fuid, type_name, software, keyword, entry, exe, via, version}`（CorelDRAW 常 `via=com`；ArtCraft 系 `via=package` 且含 `entry`/`exe`；其它已安装软件 `via=installed`；screen 文件额外含 `work_dir` / `project` / `port` / `screen: true`） |
| `screen_work_dir_list` | `{ "run_dir": "...", "screen_root": "...", "count": 2, "list": [{name, stem, work_dir, project, port, file_uuid, file_name, registered, design_uid, design_name, latest_version_name}] }` |
| `upgrade_screen_design` | `{uuid, name, project_uid, registered, work_dir, project, source_version, version_uuid, version_name, latest_version_uuid, latest_version_name, object_uuid, log_uuid, action, logs, config_updated}` |
| `design_dir_match` | `{path, is_dir, matched, type_uid, type_name, rule: {rule_type, pattern, builtin, uuid?}}` |
| `import_design` | 文件：`{kind:"file", uuid, name, type_uid, type_name, fuid, storage_uuid, storage_size, sha256, version_uuid, version_name, latest_version_uuid, latest_version_name, object_uuid, log_uuid}`；目录（screen）：`{kind:"screen", ...upgrade_screen_design 字段, path, rule?}` |

---

## 8. 实现指南

### 8.1 FFI 调用

```c
int post_project_list(const char *json_in, char *json_out);
```

Rust（`libloading`）示例：

```rust
let lib = unsafe { Library::new("workspace_lib.dll")? };
let f: Symbol<unsafe extern "C" fn(*const c_char, *mut c_char) -> i32> =
    unsafe { lib.get(b"post_project_list\0")? };
let input = CString::new(r#"{"page":1,"page_size":20}"#)?;
let mut out = vec![0 as c_char; 1024 * 1024];
let ret = unsafe { f(input.as_ptr(), out.as_mut_ptr()) };
assert_eq!(ret, 0);
```

### 8.2 缓冲区

- 固定 **1 MB**（含 NUL）；
- `-2` 时不保证内容完整，应扩容重试或报内部错误；
- `-1` 表示 `json_out` 为空，属于 server 编码错误。

### 8.3 线程与超时

- 所有接口同步执行；`save_design` 会调用 `sysinfo` / `coreldraw` 插件 / `ostfil`（导出封面与另存可能耗时数十秒），可能较慢；
- 建议 MCP server 用 `spawn_blocking` 包住 FFI 调用；
- `save_design` 建议超时 ≥ 60 秒；普通 CRUD 10 秒量级。

### 8.4 安全

- 调用方不接触 SQL；字段、过滤与排序都在库内白名单校验；
- `save_design` 会写入 `libostfil` 存储并更新设计文件 / 版本表，属于有副作用的写操作；
- 项目、日志内容可能包含用户数据，输出应遵循宿主脱敏策略。

---

## 9. 资源与提示词（可选）

| URI | 内容 |
| --- | --- |
| `workspace://schema` | 8 张表与字段说明（来自 `ui/workspace/db.md`） |
| `workspace://projects` | 项目列表（`project_list` 的缓存） |

提示词示例：

```json
{
  "name": "create-project",
  "description": "创建一个项目并返回项目 uuid",
  "arguments": [
    { "name": "name", "required": true },
    { "name": "description", "required": false }
  ]
}
```

---

## 10. 版本与兼容

| 项 | 值 |
| --- | --- |
| 包名 / 版本 | `workspace_lib` / 1.0.11+ |
| 发布产物 | `workspace_lib.dll` |
| 端点数 | 65 |
| 平台 | Windows（`platform-exports.windows`） |
| 输出缓冲 | 1 MB |

升级时：

- 新增资源沿用 `list/get/create/update/delete` 命名；
- 新增字段必须加入资源白名单，否则更新 / 过滤会被拒绝；
- 错误码只新增，不复用。

---

## 11. 插件规范（项目管理 MCP 统一约定）

本节定义本项目内「项目管理类插件」与本地能力库的 MCP 接入规范。核心原则：

1. **workspace = 项目管理**：项目、特性、版本、日志、设计文件、设计类型 / 版本以及
   `save_design` 保存编排只通过 `workspace_lib` 的 MCP 工具完成；插件不得直接读写
   `database.dll` / `designdb` / `libostfil.dll` 或 `workspace` 相关表。
2. **本地能力库各自暴露 MCP 规范文档**（均随包发布为 `mcp.md`）：

   | 能力库 | 工具命名前缀 / 规则 | MCP 规范文档（源码仓库） | 主要职责 |
   | --- | --- | --- | --- |
   | `workspace_lib` | `workspace_` + FFI-Symbol | `sys/workspace_lib/docs/mcp.md` | 项目管理：项目 / 特性 / 版本 / 日志 / 设计文件 / 设计版本 / 保存编排 |
   | `material_lib` | `material_` + FFI-Symbol | `sys/material_lib/docs/mcp.md` | 素材文件 / 类型 / 版本 / 标签 / 内容搜索 |
   | `info_lib`（即 `setting_lib`） | `info_router_*` / `info_setting_*`（`setting_*` 为别名） | `sys/info_lib/docs/mcp.md` | 路由 `router_*` + 基础信息 / 设置 `info_*`（建表、默认值、note、读写修改） |
   | `designsoft_lib` | `design_software_*` | `sys/designsoft_lib/docs/mcp.md` | 设计软件发现、启动、状态查询 |

3. **插件包的 MCP 能力声明**沿用 `designplugin_lib` 的
   [`plugin-spec/mcp-json.md`](../../designplugin_lib/docs/plugin-spec/mcp-json.md)：

   - 文件位置：包根 `mcp.json` 优先，其次 `mcp/mcp.json`；`design_*` 包必须提供；
   - 顶层结构：`{ "tools": [ ... ] }`；
   - 每个 tool 字段：`name`（必填非空、包内唯一）、`uuid` / `id`（建议显式、发布后不变）、
     `ffi_symbol`（必须是动态库真实导出符号，如 `post_project_list`）、`title`（必填）、
     `description`（必填，写清输入、输出与副作用）、`inputSchema` / `outputSchema`
     （JSON Schema 对象）、`inputExample` / `outputExample`（与 schema 一致，不含真实密钥 /
     用户数据 / 生产地址）、`use_ai`（0/1，缺省继承 `dytes.json.use_ai`）；
   - 插件包内调用 workspace 项目管理时，优先声明自己的 MCP tool 并在实现中调用
     `workspace_lib` 对应符号 / MCP 工具，不在插件核心中硬编码项目表结构或 SQL。

4. **`mcp.json` 示例（项目管理工具声明片段）**：

   ```json
   {
     "tools": [
       {
         "name": "project_create",
         "uuid": "11111111-2222-4333-8444-555555555555",
         "ffi_symbol": "post_project_create",
         "title": "创建项目",
         "description": "创建一个项目；name 必填。写入 workspace 项目库，有副作用。",
         "inputSchema": {
           "type": "object",
           "properties": {
             "name": { "type": "string", "minLength": 1 },
             "description": { "type": "string" }
           },
           "required": ["name"],
           "additionalProperties": false
         },
         "outputSchema": {
           "type": "object",
           "properties": {
             "id": { "type": "integer" },
             "uuid": { "type": "string" },
             "record": { "type": "object" }
           }
         },
         "inputExample": { "name": "263项目" },
         "outputExample": { "id": 1, "uuid": "p-1", "record": { "name": "263项目" } },
         "use_ai": 1
       }
     ]
   }
   ```

5. **MCP 响应与错误映射（统一约定）**：

   - 所有能力库 FFI 输出统一为 `{ "code": 200, "data": ..., "msg": "success" }`；
   - MCP server 返回 `content`（摘要文本）+ `structuredContent`（原始 JSON）+
     `isError`：`code=200` → `isError=false`，其余 `code` → `isError=true`（文本用 `msg`）；
   - FFI 返回 `-1`（输出指针空）/ `-2`（超过 1 MB）→ MCP server 内部错误；
   - 各库错误码独立（见各库 MCP 文档），不得复用或改义；只增不改。

6. **超时与并发建议**：

   | 工具类型 | 建议超时 | 说明 |
   | --- | --- | --- |
   | CRUD / 查询类 | 10 秒 | 同步 SQLite 操作 |
   | `workspace_save_design` | ≥ 60 秒 | 可能调用导出 / 封面 / `libostfil` 归档 |
   | `design_software_start` | ≥ 60 秒 | 可能下载托管包并启动软件 |
   | `material_file_search` / 向量检索类 | ≥ 30 秒 | 可能调用 embedding / `kv_lib` |

   写操作（`*_create` / `*_update` / `*_delete` / `*_archive` / `*_restore` /
   `*_set` / `save_design`）建议由 MCP server 串行化；高风险操作在工具描述中标注并
   按宿主策略要求确认。

7. **安全与边界**：

   - 插件只通过 MCP 工具访问能力库，不接触 SQL / 文件名 / 内部路径；
   - `secret` 类设置（如 API Key）默认脱敏，工具输出不得泄露明文；
   - 项目 / 素材 / 日志内容可能含用户数据，遵循宿主脱敏策略；
   - 副作用的工具（写库、归档、启动软件、下载托管包）必须在 `description` 中明确写出。

