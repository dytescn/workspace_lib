use crate::ffi::crud::{self, Resource};
use crate::utils::cjson::{handle, parse_input, parse_optional};
use crate::utils::db;
use serde::Deserialize;
use serde_json::{json, Value};
use std::ffi::{c_char, c_int};
use std::path::{Path, PathBuf, MAIN_SEPARATOR};

static PROJECT: Resource = Resource {
    db: db::PROJECT_DB,
    table: "projects",
    fields: &[
        "organ_uid",
        "create_by",
        "pro_tpl_uid",
        "cover",
        "name",
        "description",
        "sort",
        "schedule",
        "is_private",
        "is_archived",
        "archive_time",
        "open_begin_time",
        "open_task_private",
        "begin_time",
        "end_time",
        "recycle_time",
        "is_recycled",
        "auto_update_schedule",
    ],
    required: &["name"],
    soft_delete: true,
    updated_at: true,
    search: &["name", "description"],
    default_order: "id DESC",
};

static FEATURE: Resource = Resource {
    db: db::PROJECT_DB,
    table: "project_features",
    fields: &["project_uid", "name", "description"],
    required: &["project_uid"],
    soft_delete: false,
    updated_at: true,
    search: &["name", "description"],
    default_order: "id DESC",
};

static VERSION: Resource = Resource {
    db: db::PROJECT_DB,
    table: "project_versions",
    fields: &[
        "project_uid",
        "name",
        "description",
        "start_time",
        "publish_time",
        "plan_publish_time",
        "schedule",
        "status",
        "features_uid",
    ],
    required: &["project_uid"],
    soft_delete: false,
    updated_at: true,
    search: &["name", "description"],
    default_order: "id DESC",
};

static VERSION_LOG: Resource = Resource {
    db: db::PROJECT_DB,
    table: "project_version_logs",
    fields: &[
        "staff_uid",
        "content",
        "remark",
        "log_type",
        "task_uid",
        "project_uid",
        "features_uid",
    ],
    required: &["project_uid"],
    soft_delete: false,
    updated_at: false,
    search: &["content", "remark"],
    default_order: "id DESC",
};

static LOG: Resource = Resource {
    db: db::PROJECT_DB,
    table: "project_logs",
    fields: &[
        "project_uid",
        "task_uid",
        "staff_uid",
        "content",
        "remark",
        "log_type",
        "action_type",
        "to_staff_uid",
        "is_comment",
    ],
    required: &["project_uid"],
    soft_delete: false,
    updated_at: false,
    search: &["content", "remark"],
    default_order: "id DESC",
};

static DESIGN_FILE: Resource = Resource {
    db: db::DESIGN_DB,
    table: "design_files",
    fields: &[
        "project_uid",
        "organ_uid",
        "flow_uid",
        "type_uid",
        "name",
        "description",
        "create_by",
        "cover",
        "fuid",
        "latest_version_uuid",
        "latest_version_name",
    ],
    required: &["project_uid", "name"],
    soft_delete: false,
    updated_at: true,
    search: &["name", "description"],
    default_order: "id DESC",
};

static DESIGN_TYPE: Resource = Resource {
    db: db::DESIGN_DB,
    table: "design_types",
    fields: &["type_name", "icon", "extra"],
    required: &["type_name"],
    soft_delete: false,
    updated_at: true,
    search: &["type_name"],
    default_order: "id DESC",
};

static DESIGN_VERSION: Resource = Resource {
    db: db::DESIGN_DB,
    table: "design_versions",
    fields: &[
        "cover",
        "design_uid",
        "child_uid",
        "soft_ver",
        "name",
        "logs",
        "fuid",
        "create_by",
    ],
    required: &["design_uid"],
    soft_delete: false,
    updated_at: true,
    search: &["name", "logs"],
    default_order: "id DESC",
};

/// 版本对象映射：每个版本 uuid 对应 designdb 的库 / 集合 / 对象信息。
static VERSION_OBJECT: Resource = Resource {
    db: db::DESIGN_DB,
    table: "design_version_objects",
    fields: &[
        "design_uid",
        "version_uuid",
        "project_uid",
        "db_name",
        "collection",
        "object_uid",
        "object_info",
    ],
    required: &["version_uuid"],
    soft_delete: false,
    updated_at: true,
    search: &["object_uid", "object_info"],
    default_order: "id DESC",
};

/// 设计文件变动日志：按文件 uuid（design_uid）记录新建 / 升版 / 删除等变动。
static FILE_LOG: Resource = Resource {
    db: db::DESIGN_DB,
    table: "design_file_logs",
    fields: &[
        "design_uid",
        "project_uid",
        "version_uuid",
        "action",
        "content",
        "remark",
        "create_by",
    ],
    required: &["design_uid"],
    soft_delete: false,
    updated_at: false,
    search: &["content", "remark"],
    default_order: "id DESC",
};

/// 目录匹配规则：把目录（精确路径 / 目录名后缀 / 目录内特征文件）映射到设计类型。
static DESIGN_DIR_RULE: Resource = Resource {
    db: db::DESIGN_DB,
    table: "design_dir_rules",
    fields: &["type_uid", "type_name", "rule_type", "pattern"],
    required: &["rule_type", "pattern"],
    soft_delete: false,
    updated_at: true,
    search: &["type_name", "pattern"],
    default_order: "id DESC",
};

macro_rules! crud_api {
    ($list:ident, $get:ident, $create:ident, $update:ident, $delete:ident, $res:expr) => {
        #[no_mangle]
        pub extern "C" fn $list(json_in: *const c_char, json_out: *mut c_char) -> c_int {
            handle(json_in, json_out, || {
                let req: Value = parse_input(json_in)?;
                crud::list(&$res, &req)
            })
        }

        #[no_mangle]
        pub extern "C" fn $get(json_in: *const c_char, json_out: *mut c_char) -> c_int {
            handle(json_in, json_out, || {
                let req: Value = parse_input(json_in)?;
                crud::get(&$res, &req)
            })
        }

        #[no_mangle]
        pub extern "C" fn $create(json_in: *const c_char, json_out: *mut c_char) -> c_int {
            handle(json_in, json_out, || {
                let req: Value = parse_input(json_in)?;
                crud::create(&$res, &req)
            })
        }

        #[no_mangle]
        pub extern "C" fn $update(json_in: *const c_char, json_out: *mut c_char) -> c_int {
            handle(json_in, json_out, || {
                let req: Value = parse_input(json_in)?;
                crud::update(&$res, &req)
            })
        }

        #[no_mangle]
        pub extern "C" fn $delete(json_in: *const c_char, json_out: *mut c_char) -> c_int {
            handle(json_in, json_out, || {
                let req: Value = parse_input(json_in)?;
                crud::delete(&$res, &req)
            })
        }
    };
}

crud_api!(
    post_project_list,
    post_project_get,
    post_project_create,
    post_project_update,
    post_project_delete,
    PROJECT
);
crud_api!(
    post_feature_list,
    post_feature_get,
    post_feature_create,
    post_feature_update,
    post_feature_delete,
    FEATURE
);
crud_api!(
    post_version_list,
    post_version_get,
    post_version_create,
    post_version_update,
    post_version_delete,
    VERSION
);
crud_api!(
    post_version_log_list,
    post_version_log_get,
    post_version_log_create,
    post_version_log_update,
    post_version_log_delete,
    VERSION_LOG
);
crud_api!(
    post_log_list,
    post_log_get,
    post_log_create,
    post_log_update,
    post_log_delete,
    LOG
);
crud_api!(
    post_design_file_list,
    post_design_file_get,
    post_design_file_create,
    post_design_file_update,
    post_design_file_delete,
    DESIGN_FILE
);
crud_api!(
    post_design_type_list,
    post_design_type_get,
    post_design_type_create,
    post_design_type_update,
    post_design_type_delete,
    DESIGN_TYPE
);
crud_api!(
    post_design_version_list,
    post_design_version_get,
    post_design_version_create,
    post_design_version_update,
    post_design_version_delete,
    DESIGN_VERSION
);
crud_api!(
    post_design_version_object_list,
    post_design_version_object_get,
    post_design_version_object_create,
    post_design_version_object_update,
    post_design_version_object_delete,
    VERSION_OBJECT
);
crud_api!(
    post_design_file_log_list,
    post_design_file_log_get,
    post_design_file_log_create,
    post_design_file_log_update,
    post_design_file_log_delete,
    FILE_LOG
);
crud_api!(
    post_design_dir_rule_list,
    post_design_dir_rule_get,
    post_design_dir_rule_create,
    post_design_dir_rule_update,
    post_design_dir_rule_delete,
    DESIGN_DIR_RULE
);

// ---------------------------------------------------------------------------
// setup
// ---------------------------------------------------------------------------

#[derive(Deserialize, Default)]
struct SetupReq {}

#[no_mangle]
pub extern "C" fn post_setup(json_in: *const c_char, json_out: *mut c_char) -> c_int {
    handle(json_in, json_out, || {
        let _: SetupReq = parse_optional(json_in)?;

        db::create_table(db::PROJECT_DB, "projects", "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, organ_uid TEXT, create_by TEXT, pro_tpl_uid TEXT, cover TEXT, name TEXT, description TEXT, sort INTEGER, schedule TEXT, is_private INTEGER DEFAULT 0, is_archived INTEGER DEFAULT 0, archive_time TEXT, open_begin_time TEXT, open_task_private INTEGER DEFAULT 0, begin_time TEXT, end_time TEXT, recycle_time TEXT, is_recycled INTEGER DEFAULT 0, auto_update_schedule INTEGER DEFAULT 0, created_at TEXT DEFAULT (datetime('now','localtime')), updated_at TEXT DEFAULT (datetime('now','localtime')), deleted_at TEXT")?;
        db::create_table(db::PROJECT_DB, "project_features", "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, project_uid TEXT, name TEXT, description TEXT, created_at TEXT DEFAULT (datetime('now','localtime')), updated_at TEXT DEFAULT (datetime('now','localtime'))")?;
        db::create_table(db::PROJECT_DB, "project_versions", "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, project_uid TEXT, name TEXT, description TEXT, start_time TEXT, publish_time TEXT, plan_publish_time TEXT, schedule INTEGER, status INTEGER, features_uid TEXT, created_at TEXT DEFAULT (datetime('now','localtime')), updated_at TEXT DEFAULT (datetime('now','localtime'))")?;
        db::create_table(db::PROJECT_DB, "project_version_logs", "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, staff_uid TEXT, content TEXT, remark TEXT, log_type TEXT, task_uid TEXT, project_uid TEXT, features_uid TEXT, created_at TEXT DEFAULT (datetime('now','localtime'))")?;
        db::create_table(db::PROJECT_DB, "project_logs", "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, project_uid TEXT, task_uid TEXT, staff_uid TEXT, content TEXT, remark TEXT, log_type TEXT, action_type TEXT, to_staff_uid TEXT, is_comment INTEGER DEFAULT 0, created_at TEXT DEFAULT (datetime('now','localtime'))")?;

        db::create_table(db::DESIGN_DB, "design_files", "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, project_uid TEXT, organ_uid TEXT, flow_uid TEXT, type_uid TEXT, name TEXT, description TEXT, create_by TEXT, cover TEXT, fuid TEXT, latest_version_uuid TEXT, latest_version_name TEXT, created_at TEXT DEFAULT (datetime('now','localtime')), updated_at TEXT DEFAULT (datetime('now','localtime'))")?;
        ensure_design_file_columns()?;
        db::create_table(db::DESIGN_DB, "design_types", "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, type_name TEXT, icon TEXT, extra TEXT, created_at TEXT DEFAULT (datetime('now','localtime')), updated_at TEXT DEFAULT (datetime('now','localtime'))")?;
        db::create_table(db::DESIGN_DB, "design_versions", "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, cover TEXT, design_uid TEXT, child_uid TEXT, soft_ver TEXT, name TEXT, logs TEXT, fuid TEXT, create_by TEXT, created_at TEXT DEFAULT (datetime('now','localtime')), updated_at TEXT DEFAULT (datetime('now','localtime'))")?;
        db::create_table(db::DESIGN_DB, "design_version_objects", DESIGN_VERSION_OBJECTS_SCHEMA)?;
        db::create_table(db::DESIGN_DB, "design_file_logs", DESIGN_FILE_LOGS_SCHEMA)?;
        db::create_table(db::DESIGN_DB, "design_dir_rules", DESIGN_DIR_RULES_SCHEMA)?;

        let project_indexes = [
            "CREATE INDEX IF NOT EXISTS idx_projects_organ_uid ON projects(organ_uid)",
            "CREATE INDEX IF NOT EXISTS idx_projects_create_by ON projects(create_by)",
            "CREATE INDEX IF NOT EXISTS idx_projects_pro_tpl_uid ON projects(pro_tpl_uid)",
            "CREATE INDEX IF NOT EXISTS idx_projects_deleted_at ON projects(deleted_at)",
            "CREATE INDEX IF NOT EXISTS idx_project_features_project_uid ON project_features(project_uid)",
            "CREATE INDEX IF NOT EXISTS idx_project_versions_project_uid ON project_versions(project_uid)",
            "CREATE INDEX IF NOT EXISTS idx_project_versions_features_uid ON project_versions(features_uid)",
            "CREATE INDEX IF NOT EXISTS idx_project_version_logs_staff_uid ON project_version_logs(staff_uid)",
            "CREATE INDEX IF NOT EXISTS idx_project_version_logs_task_uid ON project_version_logs(task_uid)",
            "CREATE INDEX IF NOT EXISTS idx_project_version_logs_project_uid ON project_version_logs(project_uid)",
            "CREATE INDEX IF NOT EXISTS idx_project_version_logs_features_uid ON project_version_logs(features_uid)",
            "CREATE INDEX IF NOT EXISTS idx_project_logs_project_uid ON project_logs(project_uid)",
            "CREATE INDEX IF NOT EXISTS idx_project_logs_task_uid ON project_logs(task_uid)",
            "CREATE INDEX IF NOT EXISTS idx_project_logs_staff_uid ON project_logs(staff_uid)",
            "CREATE INDEX IF NOT EXISTS idx_project_logs_to_staff_uid ON project_logs(to_staff_uid)",
        ];
        for sql in project_indexes {
            db::update(db::PROJECT_DB, sql)?;
        }

        let design_indexes = [
            "CREATE INDEX IF NOT EXISTS idx_design_files_project_uid ON design_files(project_uid)",
            "CREATE INDEX IF NOT EXISTS idx_design_files_organ_uid ON design_files(organ_uid)",
            "CREATE INDEX IF NOT EXISTS idx_design_files_flow_uid ON design_files(flow_uid)",
            "CREATE INDEX IF NOT EXISTS idx_design_files_type_uid ON design_files(type_uid)",
            "CREATE INDEX IF NOT EXISTS idx_design_files_create_by ON design_files(create_by)",
            "CREATE INDEX IF NOT EXISTS idx_design_versions_design_uid ON design_versions(design_uid)",
            "CREATE INDEX IF NOT EXISTS idx_design_versions_child_uid ON design_versions(child_uid)",
            "CREATE INDEX IF NOT EXISTS idx_design_versions_fuid ON design_versions(fuid)",
            "CREATE INDEX IF NOT EXISTS idx_design_versions_create_by ON design_versions(create_by)",
            "CREATE INDEX IF NOT EXISTS idx_design_version_objects_version_uid ON design_version_objects(version_uuid)",
            "CREATE INDEX IF NOT EXISTS idx_design_version_objects_design_uid ON design_version_objects(design_uid)",
            "CREATE INDEX IF NOT EXISTS idx_design_file_logs_design_uid ON design_file_logs(design_uid)",
            "CREATE INDEX IF NOT EXISTS idx_design_file_logs_project_uid ON design_file_logs(project_uid)",
            "CREATE INDEX IF NOT EXISTS idx_design_file_logs_version_uid ON design_file_logs(version_uuid)",
            "CREATE INDEX IF NOT EXISTS idx_design_dir_rules_type_uid ON design_dir_rules(type_uid)",
        ];
        for sql in design_indexes {
            db::update(db::DESIGN_DB, sql)?;
        }

        Ok(json!({
            "tables": 11,
            "indexes": project_indexes.len() + design_indexes.len(),
        }))
    })
}

// ---------------------------------------------------------------------------
// project archive / restore
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn post_project_archive(json_in: *const c_char, json_out: *mut c_char) -> c_int {
    handle(json_in, json_out, || {
        let req: Value = parse_input(json_in)?;
        let where_sql = crud::locate(&req)?;
        let archived = req.get("archived").and_then(Value::as_bool).unwrap_or(true);
        let sql = if archived {
            format!(
                "UPDATE projects SET is_archived = 1, archive_time = {}, updated_at = {} WHERE {}",
                db::now_sql(),
                db::now_sql(),
                where_sql
            )
        } else {
            format!(
                "UPDATE projects SET is_archived = 0, archive_time = NULL, updated_at = {} WHERE {}",
                db::now_sql(),
                where_sql
            )
        };
        db::update(db::PROJECT_DB, &sql)?;
        crud::get(&PROJECT, &req)
    })
}

#[no_mangle]
pub extern "C" fn post_project_restore(json_in: *const c_char, json_out: *mut c_char) -> c_int {
    handle(json_in, json_out, || {
        let req: Value = parse_input(json_in)?;
        let where_sql = crud::locate(&req)?;
        db::update(
            db::PROJECT_DB,
            &format!(
                "UPDATE projects SET deleted_at = NULL, recycle_time = NULL, is_recycled = 0, updated_at = {} WHERE {}",
                db::now_sql(),
                where_sql
            ),
        )?;
        let mut req = req;
        if let Some(obj) = req.as_object_mut() {
            obj.insert("include_deleted".to_string(), Value::Bool(true));
        }
        crud::get(&PROJECT, &req)
    })
}

// ---------------------------------------------------------------------------
// save_design
// ---------------------------------------------------------------------------

#[derive(Deserialize, Default)]
struct SaveDesignReq {
    project_uid: Option<String>,
    file_name: Option<String>,
    puid: Option<String>,
    uuid: Option<String>,
    ver: Option<String>,
    /// 可选：外部写入的 designdb 对象信息（对象 / JSON 字符串）。
    object_info: Option<Value>,
}

fn data_path(value: &Value) -> String {
    value
        .get("data")
        .and_then(|d| d.get("path"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}


fn join(dir: &str, name: &str) -> String {
    format!(
        "{}{}{}",
        dir.trim_end_matches(['\\', '/']),
        MAIN_SEPARATOR,
        name
    )
}

fn parse_name(path: &str) -> (String, String) {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let base = file.split('.').next().unwrap_or(file);
    let mut parts = base.splitn(2, '_');
    let puid = parts.next().unwrap_or("").to_string();
    let uuid = parts.next().unwrap_or("").to_string();
    (puid, uuid)
}

const DESIGN_VERSION_OBJECTS_SCHEMA: &str = "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, design_uid TEXT, version_uuid TEXT, project_uid TEXT, db_name TEXT, collection TEXT, object_uid TEXT, object_info TEXT, created_at TEXT DEFAULT (datetime('now','localtime')), updated_at TEXT DEFAULT (datetime('now','localtime'))";
const DESIGN_FILE_LOGS_SCHEMA: &str = "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, design_uid TEXT, project_uid TEXT, version_uuid TEXT, action TEXT, content TEXT, remark TEXT, create_by TEXT, created_at TEXT DEFAULT (datetime('now','localtime'))";
const DESIGN_DIR_RULES_SCHEMA: &str = "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, type_uid TEXT, type_name TEXT, rule_type TEXT, pattern TEXT, created_at TEXT DEFAULT (datetime('now','localtime')), updated_at TEXT DEFAULT (datetime('now','localtime'))";

fn ignore_existing_column(result: Result<(), (i32, String)>) -> Result<(), (i32, String)> {
    match result {
        Ok(()) => Ok(()),
        // 旧库已存在该列时忽略迁移错误。
        Err((_, msg))
            if msg.contains("duplicate column") || msg.contains("already exists") =>
        {
            Ok(())
        }
        Err(err) => Err(err),
    }
}

/// 为旧库补齐 design_files 的新列（fuid / 最新版本信息）。
fn ensure_design_file_columns() -> Result<(), (i32, String)> {
    for sql in [
        "ALTER TABLE design_files ADD COLUMN fuid TEXT",
        "ALTER TABLE design_files ADD COLUMN latest_version_uuid TEXT",
        "ALTER TABLE design_files ADD COLUMN latest_version_name TEXT",
    ] {
        ignore_existing_column(db::update(db::DESIGN_DB, sql))?;
    }
    Ok(())
}

/// 运行时兜底：确保版本对象映射表与文件变动日志表存在。
fn ensure_design_version_tables() -> Result<(), (i32, String)> {
    db::create_table(
        db::DESIGN_DB,
        "design_version_objects",
        DESIGN_VERSION_OBJECTS_SCHEMA,
    )?;
    db::create_table(db::DESIGN_DB, "design_file_logs", DESIGN_FILE_LOGS_SCHEMA)?;
    db::create_table(db::DESIGN_DB, "design_dir_rules", DESIGN_DIR_RULES_SCHEMA)?;
    Ok(())
}

#[no_mangle]
pub extern "C" fn post_save_design(json_in: *const c_char, json_out: *mut c_char) -> c_int {
    handle(json_in, json_out, || {
        let req: SaveDesignReq = parse_input(json_in)?;
        let project_uid = req
            .project_uid
            .filter(|s| !s.is_empty())
            .ok_or_else(|| (400103, "project_uid is required".to_string()))?;
        let ver = req.ver.unwrap_or_else(|| "26".to_string());

        ensure_design_file_columns()?;
        ensure_design_version_tables()?;

        let run_dir = data_path(
            &db::sysinfo(b"post_cur_dir", json!({}))
                .map_err(|(c, m)| (500200, format!("{} ({})", m, c)))?,
        );
        if run_dir.is_empty() {
            return Err((500200, "current dir is empty".to_string()));
        }

        let mut puid = req.puid.unwrap_or_default();
        let mut uuid = req.uuid.unwrap_or_default();

        if puid.is_empty() || uuid.is_empty() {
            if let Ok(value) = db::coreldraw(b"post_doc_info", json!({})) {
                let path = value
                    .get("full_file_name")
                    .and_then(Value::as_str)
                    .or_else(|| value.get("file_path").and_then(Value::as_str))
                    .unwrap_or("");
                let (p, u) = parse_name(path);
                if !p.is_empty() && !u.is_empty() {
                    puid = p;
                    uuid = u;
                }
            }
        }
        if puid.is_empty() {
            puid = project_uid.clone();
        }
        if uuid.is_empty() {
            uuid = uuid::Uuid::new_v4().to_string();
        }

        let file_name = req
            .file_name
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("{}_{}.cdr", puid, uuid));

        // 当前文档先导出到系统临时目录，再交给 ostfil 归档；
        // 不创建 workspace 存储目录，文件本体保存在 ostfil，元数据入库。
        let temp_dir = std::env::temp_dir().join("workspace_lib");
        std::fs::create_dir_all(&temp_dir)
            .map_err(|e| (500200, format!("prepare temp dir failed: {}", e)))?;
        let export_path = temp_dir.join(format!("{}_{}.cdr", puid, uuid));
        let export_path_str = export_path.to_string_lossy().to_string();

        db::coreldraw(b"post_doc_save_as", json!({ "path": export_path_str }))
            .map_err(|(c, m)| (500300, format!("export file failed: {} ({})", m, c)))?;
        let export_size = std::fs::metadata(&export_path)
            .map(|m| m.len())
            .unwrap_or(0);
        if export_size == 0 {
            return Err((
                500300,
                format!("export file failed: file not written: {}", export_path_str),
            ));
        }

        // 经 ostfil 归档当前设计文件，得到存储 uuid
        let stored = db::ostfil(
            b"post_storage",
            json!({ "file_path": export_path_str }),
        )
        .map_err(|(c, m)| (500400, format!("ostfil storage failed: {} ({})", m, c)))?;
        let _ = std::fs::remove_file(&export_path);
        let stored_data = stored.get("data").cloned().unwrap_or(Value::Null);
        let storage_uuid = stored_data
            .get("uuid")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if storage_uuid.is_empty() {
            return Err((500400, "ostfil returned empty uuid".to_string()));
        }
        let storage_size = stored_data
            .get("size")
            .and_then(Value::as_u64)
            .unwrap_or(export_size);
        let sha256 = stored_data
            .get("sha256")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        let assets_dir = join(&join(&run_dir, "web"), "assets");
        let _ = std::fs::create_dir_all(&assets_dir);
        let cover = format!(
            "{}.png",
            uuid::Uuid::new_v4()
                .to_string()
                .replace('-', "")
                .chars()
                .take(16)
                .collect::<String>()
        );
        let cover_path = join(&assets_dir, &cover);
        // 封面导出失败不阻断设计文件保存（cover 置空，页面显示默认封面）。
        let cover = match db::coreldraw(
            b"post_doc_export",
            json!({ "path": cover_path, "filter": "png" }),
        ) {
            Ok(_) if std::fs::metadata(&cover_path).map(|m| m.len()).unwrap_or(0) > 0 => cover,
            _ => String::new(),
        };

        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let version_uuid = uuid::Uuid::new_v4().to_string();
        let version_name = format!("v{}", stamp);

        let existing = db::query(
            db::DESIGN_DB,
            &format!(
                "SELECT * FROM design_files WHERE uuid = {} LIMIT 1",
                db::esc(&uuid)
            ),
        )?;
        let is_new_file = existing.is_empty();
        if let Some(row) = existing.first() {
            let id = row.get("id").and_then(Value::as_i64).unwrap_or(0);
            if id > 0 {
                let mut sets = vec![
                    format!("fuid = {}", db::esc(&storage_uuid)),
                    format!("latest_version_uuid = {}", db::esc(&version_uuid)),
                    format!("latest_version_name = {}", db::esc(&version_name)),
                    format!("updated_at = {}", db::now_sql()),
                ];
                if !cover.is_empty() {
                    sets.push(format!("cover = {}", db::esc(&cover)));
                }
                db::update(
                    db::DESIGN_DB,
                    &format!(
                        "UPDATE design_files SET {} WHERE id = {}",
                        sets.join(", "),
                        id
                    ),
                )?;
            }
        } else {
            db::insert(
                db::DESIGN_DB,
                &format!(
                    "INSERT INTO design_files (uuid, project_uid, name, cover, fuid, latest_version_uuid, latest_version_name, created_at, updated_at) VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {})",
                    db::esc(&uuid),
                    db::esc(&project_uid),
                    db::esc(&file_name),
                    db::esc(&cover),
                    db::esc(&storage_uuid),
                    db::esc(&version_uuid),
                    db::esc(&version_name),
                    db::now_sql(),
                    db::now_sql(),
                ),
            )?;
        }

        let version_logs = if is_new_file { "新建设计文件" } else { "保存更新并升版" };
        db::insert(
            db::DESIGN_DB,
            &format!(
                "INSERT INTO design_versions (uuid, cover, design_uid, child_uid, soft_ver, name, logs, fuid, create_by, created_at, updated_at) \
                 VALUES ({}, {}, {}, '', {}, {}, {}, {}, '', {}, {})",
                db::esc(&version_uuid),
                db::esc(&cover),
                db::esc(&uuid),
                db::esc(&ver),
                db::esc(&version_name),
                db::esc(version_logs),
                db::esc(&storage_uuid),
                db::now_sql(),
                db::now_sql(),
            ),
        )
        .map_err(|(c, m)| (500400, format!("insert design version failed: {} ({})", m, c)))?;

        // 版本文件对象映射：版本 uuid 对应 designdb 的库 / 集合 / 对象信息。
        // 约定：一个设计文件一个 designdb 库（db_name = 文件 uuid），集合 objects，
        // 对象 id 使用版本 uuid；不直接写 designdb 内容，仅记录映射与对象元信息。
        let object_record_uuid = uuid::Uuid::new_v4().to_string();
        let object_uid = version_uuid.clone();
        let object_info_value = req.object_info.clone().unwrap_or_else(|| {
            json!({
                "version_uuid": version_uuid.clone(),
                "design_uid": uuid.clone(),
                "project_uid": project_uid.clone(),
                "name": version_name.clone(),
                "file_name": file_name.clone(),
                "fuid": storage_uuid.clone(),
                "storage_size": storage_size,
                "sha256": sha256.clone(),
                "soft_ver": ver.clone(),
                "logs": version_logs,
            })
        });
        let object_info = match object_info_value {
            Value::String(text) => text,
            other => other.to_string(),
        };
        db::insert(
            db::DESIGN_DB,
            &format!(
                "INSERT INTO design_version_objects (uuid, design_uid, version_uuid, project_uid, db_name, collection, object_uid, object_info, created_at, updated_at) \
                 VALUES ({}, {}, {}, {}, {}, 'objects', {}, {}, {}, {})",
                db::esc(&object_record_uuid),
                db::esc(&uuid),
                db::esc(&version_uuid),
                db::esc(&project_uid),
                db::esc(&uuid),
                db::esc(&object_uid),
                db::esc(&object_info),
                db::now_sql(),
                db::now_sql(),
            ),
        )
        .map_err(|(c, m)| (500400, format!("insert design version object failed: {} ({})", m, c)))?;

        // 文件变动日志：以设计文件 uuid（design_uid）关联，记录新建 / 升版。
        let log_uuid = uuid::Uuid::new_v4().to_string();
        let log_action = if is_new_file { "create" } else { "upgrade" };
        let log_content = if is_new_file {
            format!("新建设计文件 {}，生成版本 {}", file_name, version_name)
        } else {
            format!("保存并升级设计文件 {}，版本 {}", file_name, version_name)
        };
        db::insert(
            db::DESIGN_DB,
            &format!(
                "INSERT INTO design_file_logs (uuid, design_uid, project_uid, version_uuid, action, content, remark, create_by, created_at) \
                 VALUES ({}, {}, {}, {}, {}, {}, '', '', {})",
                db::esc(&log_uuid),
                db::esc(&uuid),
                db::esc(&project_uid),
                db::esc(&version_uuid),
                db::esc(log_action),
                db::esc(&log_content),
                db::now_sql(),
            ),
        )
        .map_err(|(c, m)| (500400, format!("insert design file log failed: {} ({})", m, c)))?;

        Ok(json!({
            "uuid": uuid,
            "puid": puid,
            "file_name": file_name,
            "fuid": storage_uuid,
            "storage_uuid": storage_uuid,
            "storage_size": storage_size,
            "sha256": sha256,
            "version_uuid": version_uuid,
            "version_name": version_name,
            "latest_version_uuid": version_uuid,
            "latest_version_name": version_name,
            "object_uuid": object_record_uuid,
            "log_uuid": log_uuid,
            "cover": cover,
        }))
    })
}

// ---------------------------------------------------------------------------
// design_version_history
// ---------------------------------------------------------------------------

#[derive(Deserialize, Default)]
struct VersionHistoryReq {
    project_uid: Option<String>,
    design_uid: Option<String>,
    limit: Option<i64>,
}

/// 版本抽屉：按项目或单个设计文件返回版本更新历史（含设计文件名）。
#[no_mangle]
pub extern "C" fn post_design_version_history(
    json_in: *const c_char,
    json_out: *mut c_char,
) -> c_int {
    handle(json_in, json_out, || {
        let req: VersionHistoryReq = parse_input(json_in)?;
        let project_uid = req.project_uid.unwrap_or_default();
        let design_uid = req.design_uid.unwrap_or_default();
        if project_uid.is_empty() && design_uid.is_empty() {
            return Err((400103, "project_uid or design_uid is required".to_string()));
        }
        let mut conds = Vec::new();
        if !project_uid.is_empty() {
            conds.push(format!("f.project_uid = {}", db::esc(&project_uid)));
        }
        if !design_uid.is_empty() {
            conds.push(format!("v.design_uid = {}", db::esc(&design_uid)));
        }
        let limit = req.limit.unwrap_or(200).clamp(1, 500);
        let list = db::query(
            db::DESIGN_DB,
            &format!(
                "SELECT v.*, f.name AS design_name FROM design_versions v JOIN design_files f ON f.uuid = v.design_uid WHERE {} ORDER BY v.id DESC LIMIT {}",
                conds.join(" AND "),
                limit
            ),
        )?;
        let total = list.len();
        Ok(json!({ "list": list, "total": total }))
    })
}

// ---------------------------------------------------------------------------
// screen 集成：工作目录列表 / 设计文件升级
// ---------------------------------------------------------------------------

#[derive(Deserialize, Default)]
struct ScreenWorkDirListReq {
    app_dir: Option<String>,
}

#[derive(Deserialize, Default)]
struct UpgradeScreenReq {
    design_uid: Option<String>,
    file_uuid: Option<String>,
    uuid: Option<String>,
    name: Option<String>,
    file_name: Option<String>,
    project: Option<String>,
    work_dir: Option<String>,
    source_dir: Option<String>,
    action: Option<String>,
    version: Option<String>,
    soft_ver: Option<String>,
    logs: Option<String>,
    content: Option<String>,
    remark: Option<String>,
    create_by: Option<String>,
    cover: Option<String>,
    description: Option<String>,
    object_info: Option<Value>,
    register: Option<bool>,
    project_uid: Option<String>,
    type_uid: Option<String>,
    fuid: Option<String>,
}

fn read_json_file(path: &Path) -> Option<Value> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
}

fn json_str<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("")
}

fn non_empty(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

fn row_str<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("")
}

fn screen_work_dir_stem(work_dir: &Path) -> String {
    work_dir
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default()
        .trim_end_matches(".screen")
        .to_string()
}

fn resolve_run_dir() -> Result<String, (i32, String)> {
    let mut run_dir = data_path(
        &db::sysinfo(b"post_cur_dir", json!({}))
            .map_err(|(c, m)| (500200, format!("{} ({})", m, c)))?,
    );
    if run_dir.is_empty() {
        run_dir = std::env::current_dir()
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_default();
    }
    if run_dir.is_empty() {
        return Err((500200, "current dir is empty".to_string()));
    }
    Ok(run_dir)
}

fn screen_root_dir(run_dir: &str) -> PathBuf {
    PathBuf::from(join(run_dir, "screen"))
}

/// 扫描 `<run_dir>/screen` 下的 `.screen` 工作目录（带 screen.json 或 `.screen` 后缀）。
fn scan_screen_work_dirs(run_dir: &str) -> Vec<(String, PathBuf, Value)> {
    let root = screen_root_dir(run_dir);
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if path.join("screen.json").is_file() || name.ends_with(".screen") {
                dirs.push(path);
            }
        }
    }
    dirs.sort();
    dirs.into_iter()
        .map(|path| {
            let name = path
                .file_name()
                .map(|value| value.to_string_lossy().to_string())
                .unwrap_or_default();
            let config = read_json_file(&path.join("screen.json")).unwrap_or_else(|| json!({}));
            (name, path, config)
        })
        .collect()
}

fn screen_type_uid() -> Result<String, (i32, String)> {
    let rows = db::query(
        db::DESIGN_DB,
        "SELECT uuid FROM design_types WHERE lower(type_name) = 'screen' ORDER BY id ASC LIMIT 1",
    )?;
    Ok(rows
        .first()
        .and_then(|row| row.get("uuid"))
        .and_then(Value::as_str)
        .map(|uuid| uuid.trim().to_string())
        .unwrap_or_default())
}

fn match_screen_design_file<'a>(
    files: &'a [Value],
    config: &Value,
    stem: &str,
    screen_type: &str,
) -> Option<&'a Value> {
    let candidates: Vec<&Value> = files
        .iter()
        .filter(|row| {
            let type_uid = row_str(row, "type_uid");
            screen_type.is_empty()
                || type_uid.is_empty()
                || type_uid.eq_ignore_ascii_case(screen_type)
        })
        .collect();

    let file_uuid = json_str(config, "file_uuid");
    if !file_uuid.is_empty() {
        if let Some(found) = candidates
            .iter()
            .find(|row| row_str(row, "uuid").eq_ignore_ascii_case(file_uuid))
        {
            return Some(*found);
        }
    }

    let mut names: Vec<String> = Vec::new();
    let file_name = json_str(config, "file_name");
    if !file_name.is_empty() {
        names.push(file_name.to_ascii_lowercase());
    }
    if !stem.is_empty() {
        names.push(stem.to_ascii_lowercase());
        let stripped = stem.replace("_screen", "");
        if !stripped.is_empty() && stripped != stem {
            names.push(stripped.to_ascii_lowercase());
        }
    }
    let project = json_str(config, "project");
    if !project.is_empty() {
        names.push(project.to_ascii_lowercase());
    }
    if names.is_empty() {
        return None;
    }
    candidates.into_iter().find(|row| {
        let row_name = row_str(row, "name").to_ascii_lowercase();
        if row_name.is_empty() {
            return false;
        }
        let row_stripped = row_name.replace("_screen", "");
        names
            .iter()
            .any(|name| name == &row_name || name == &row_stripped)
    })
}

/// 列出 screen 工作目录及注册状态，供 workspace 文件管理“添加大屏文件”使用。
#[no_mangle]
pub extern "C" fn post_screen_work_dir_list(
    json_in: *const c_char,
    json_out: *mut c_char,
) -> c_int {
    handle(json_in, json_out, || {
        let req: ScreenWorkDirListReq = parse_optional(json_in)?;
        let run_dir = match non_empty(&req.app_dir) {
            Some(dir) => dir,
            None => resolve_run_dir()?,
        };
        let screen_type = screen_type_uid().unwrap_or_default();
        let files = db::query(
            db::DESIGN_DB,
            "SELECT * FROM design_files ORDER BY id DESC",
        )
        .unwrap_or_default();
        let entries = scan_screen_work_dirs(&run_dir);
        let mut list = Vec::new();
        for (dir_name, path, config) in &entries {
            let stem = screen_work_dir_stem(path);
            let design = match_screen_design_file(&files, config, &stem, &screen_type);
            let file_uuid = json_str(config, "file_uuid");
            let file_name = json_str(config, "file_name");
            let project = json_str(config, "project");
            let port = config.get("port").cloned().unwrap_or(Value::Null);
            let project_value = if project.is_empty() {
                Value::Null
            } else {
                Value::String(project.to_string())
            };
            let file_uuid_value = if file_uuid.is_empty() {
                Value::Null
            } else {
                Value::String(file_uuid.to_string())
            };
            let file_name_value = if file_name.is_empty() {
                Value::Null
            } else {
                Value::String(file_name.to_string())
            };
            list.push(json!({
                "name": dir_name,
                "stem": stem,
                "work_dir": path.to_string_lossy(),
                "project": project_value,
                "port": port,
                "file_uuid": file_uuid_value,
                "file_name": file_name_value,
                "registered": design.is_some(),
                "design_uid": design.map(|row| row.get("uuid").cloned().unwrap_or(Value::Null)).unwrap_or(Value::Null),
                "design_name": design.map(|row| row.get("name").cloned().unwrap_or(Value::Null)).unwrap_or(Value::Null),
                "latest_version_uuid": design.map(|row| row.get("latest_version_uuid").cloned().unwrap_or(Value::Null)).unwrap_or(Value::Null),
                "latest_version_name": design.map(|row| row.get("latest_version_name").cloned().unwrap_or(Value::Null)).unwrap_or(Value::Null),
            }));
        }
        Ok(json!({
            "run_dir": run_dir,
            "screen_root": screen_root_dir(&run_dir).to_string_lossy(),
            "count": list.len(),
            "list": list,
        }))
    })
}

fn list_web_files(dir: &Path) -> (Vec<String>, u64, u64) {
    fn walk(
        dir: &Path,
        base: &Path,
        depth: usize,
        names: &mut Vec<String>,
        count: &mut u64,
        total: &mut u64,
    ) {
        if depth > 3 || *count >= 1000 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
        paths.sort();
        for path in paths {
            if *count >= 1000 {
                break;
            }
            if path.is_dir() {
                walk(&path, base, depth + 1, names, count, total);
                continue;
            }
            let size = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
            *count += 1;
            *total += size;
            if names.len() < 200 {
                if let Ok(rel) = path.strip_prefix(base) {
                    names.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    let mut names = Vec::new();
    let mut count = 0u64;
    let mut total = 0u64;
    walk(dir, dir, 0, &mut names, &mut count, &mut total);
    (names, count, total)
}

/// screen 设计文件升级（保存/同步/发布/注册）：
/// 写 `design_versions`、`design_version_objects`、`design_file_logs`，
/// 并把 `design_files.latest_version_*` 更新为本次版本；同时对齐 `screen.json` 的文件关联字段。
fn upgrade_screen_design(req: UpgradeScreenReq) -> Result<Value, (i32, String)> {
    {
        ensure_design_file_columns()?;
        ensure_design_version_tables()?;

        let run_dir = resolve_run_dir()?;
        let all_files =
            db::query(db::DESIGN_DB, "SELECT * FROM design_files ORDER BY id DESC")?;

        let find_by_uuid = |uuid: &str| -> Option<Value> {
            if uuid.trim().is_empty() {
                return None;
            }
            all_files
                .iter()
                .find(|row| row_str(row, "uuid").eq_ignore_ascii_case(uuid.trim()))
                .cloned()
        };

        let requested_uuid = non_empty(&req.design_uid)
            .or_else(|| non_empty(&req.file_uuid))
            .or_else(|| non_empty(&req.uuid))
            .unwrap_or_default();
        let mut design = find_by_uuid(&requested_uuid);

        let lookup_name = non_empty(&req.name)
            .or_else(|| non_empty(&req.file_name))
            .or_else(|| {
                design
                    .as_ref()
                    .map(|row| row_str(row, "name").to_string())
                    .filter(|name| !name.is_empty())
            })
            .unwrap_or_default();

        // 1. 定位 .screen 工作目录
        let work_dir: PathBuf = if let Some(raw) = non_empty(&req.work_dir) {
            let direct = PathBuf::from(&raw);
            let mut candidates = Vec::new();
            if direct.is_absolute() {
                candidates.push(direct.clone());
            }
            if !raw.ends_with(".screen") {
                candidates.push(screen_root_dir(&run_dir).join(format!("{raw}.screen")));
                candidates.push(screen_root_dir(&run_dir).join(&raw));
                candidates.push(PathBuf::from(join(&run_dir, &raw)));
            }
            candidates.push(screen_root_dir(&run_dir).join(&raw));
            candidates.push(direct);
            candidates
                .into_iter()
                .find(|path| path.is_dir())
                .ok_or_else(|| (404100, format!("screen 工作目录不存在: {raw}")))?
        } else {
            let lookup_uuid = if !requested_uuid.is_empty() {
                requested_uuid.clone()
            } else {
                design
                    .as_ref()
                    .map(|row| row_str(row, "uuid").to_string())
                    .unwrap_or_default()
            };
            find_screen_work_dir(&run_dir, &lookup_uuid, &lookup_name).ok_or_else(|| {
                (
                    404100,
                    format!(
                        "未找到对应的 screen 工作目录（name={lookup_name}, uuid={lookup_uuid}）"
                    ),
                )
            })?
        };
        let work_dir_text = work_dir.to_string_lossy().to_string();
        let config_path = work_dir.join("screen.json");
        let mut config = read_json_file(&config_path).unwrap_or_else(|| json!({}));
        let config_uuid = json_str(&config, "file_uuid").to_string();
        let config_name = json_str(&config, "file_name").to_string();
        let config_project = json_str(&config, "project").to_string();
        let port = config.get("port").cloned().unwrap_or(Value::Null);
        let stem = screen_work_dir_stem(&work_dir);

        // 2. 定位 design_files（file_uuid 优先，其次名称 / 目录名 / 项目名回退）
        if design.is_none() && !config_uuid.is_empty() {
            design = find_by_uuid(&config_uuid);
        }
        if design.is_none() {
            let mut names: Vec<String> = Vec::new();
            for candidate in [
                non_empty(&req.name),
                non_empty(&req.file_name),
                Some(config_name.clone()).filter(|value| !value.is_empty()),
                Some(stem.clone()).filter(|value| !value.is_empty()),
                Some(config_project.clone()).filter(|value| !value.is_empty()),
            ]
            .into_iter()
            .flatten()
            {
                names.push(candidate.to_ascii_lowercase());
                let stripped = candidate.replace("_screen", "").to_ascii_lowercase();
                if !stripped.is_empty() {
                    names.push(stripped);
                }
            }
            design = all_files.iter().cloned().find(|row| {
                let row_name = row_str(row, "name").to_ascii_lowercase();
                if row_name.is_empty() {
                    return false;
                }
                let row_stripped = row_name.replace("_screen", "");
                names.iter().any(|name| name == &row_name || name == &row_stripped)
            });
        }

        let registered: bool;
        let design_uuid: String;
        let design_name: String;
        let project_uid: String;
        let existing_cover: String;

        if let Some(row) = design.as_ref() {
            design_uuid = row_str(row, "uuid").to_string();
            design_name = row_str(row, "name").to_string();
            project_uid = row_str(row, "project_uid").to_string();
            existing_cover = row_str(row, "cover").to_string();
            let type_uid = row_str(row, "type_uid").to_string();
            if !type_uid.is_empty() {
                let type_name = design_file_type_name(&type_uid)?;
                if !type_name.is_empty() && !type_name.eq_ignore_ascii_case("screen") {
                    return Err((400104, format!("设计文件类型不是 screen: {type_name}")));
                }
            }
            registered = false;
        } else if req.register.unwrap_or(false) {
            project_uid = non_empty(&req.project_uid).ok_or_else(|| {
                (
                    400103,
                    "project_uid is required when register=true".to_string(),
                )
            })?;
            design_uuid = if !requested_uuid.is_empty() {
                requested_uuid.clone()
            } else if !config_uuid.is_empty() {
                config_uuid.clone()
            } else {
                uuid::Uuid::new_v4().to_string()
            };
            design_name = [
                non_empty(&req.name),
                non_empty(&req.file_name),
                Some(config_name.clone()),
                Some(config_project.clone()),
                Some(stem.clone()),
            ]
            .into_iter()
            .flatten()
            .find(|value| !value.is_empty())
            .unwrap_or_else(|| design_uuid.clone());
            let type_uid = non_empty(&req.type_uid).unwrap_or(screen_type_uid()?);
            let description = req.description.clone().unwrap_or_default();
            let cover = req.cover.clone().unwrap_or_default();
            db::insert(
                db::DESIGN_DB,
                &format!(
                    "INSERT INTO design_files (uuid, project_uid, type_uid, name, description, cover, latest_version_uuid, latest_version_name, created_at, updated_at) \
                     VALUES ({}, {}, {}, {}, {}, {}, NULL, NULL, {}, {})",
                    db::esc(&design_uuid),
                    db::esc(&project_uid),
                    db::esc(&type_uid),
                    db::esc(&design_name),
                    db::esc(&description),
                    db::esc(&cover),
                    db::now_sql(),
                    db::now_sql(),
                ),
            )
            .map_err(|(c, m)| {
                (
                    500400,
                    format!("register screen design failed: {} ({})", m, c),
                )
            })?;
            existing_cover = cover;
            registered = true;
        } else {
            return Err((
                404100,
                format!("screen 设计文件未注册：{stem}（需提供 register=true 与 project_uid）"),
            ));
        }

        // 3. 读取 screen 项目清单与部署产物摘要
        let work_manifest =
            read_json_file(&work_dir.join("dytes.json")).unwrap_or_else(|| json!({}));
        let web_dependencies: Vec<String> = work_manifest
            .get("dependencies-web")
            .and_then(Value::as_object)
            .map(|map| map.keys().cloned().collect())
            .unwrap_or_default();
        let project = non_empty(&req.project)
            .or_else(|| Some(config_project.clone()).filter(|value| !value.is_empty()))
            .or_else(|| web_dependencies.first().cloned())
            .unwrap_or_else(|| stem.clone());
        let web_version = work_manifest
            .get("dependencies-web")
            .and_then(|deps| deps.get(&project))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let source_version = non_empty(&req.version).unwrap_or_else(|| web_version.clone());
        let deploy_dir = work_dir.join("web").join(&project);
        let (web_files, web_file_count, web_total_size) = list_web_files(&deploy_dir);
        let web_entry = deploy_dir.join("index.html").is_file();

        // 4. 生成版本、对象映射与变动日志
        let action_key = non_empty(&req.action).unwrap_or_else(|| "upgrade".to_string());
        let version_logs = non_empty(&req.logs).unwrap_or_else(|| match action_key.as_str() {
            "register" => "注册 screen 设计文件".to_string(),
            "sync" => format!(
                "screen 同步更新{}",
                if source_version.is_empty() {
                    String::new()
                } else {
                    format!(" {source_version}")
                }
            ),
            "publish" => format!(
                "screen 发布版本{}",
                if source_version.is_empty() {
                    String::new()
                } else {
                    format!(" {source_version}")
                }
            ),
            "edit" => "screen 编辑并同步源码".to_string(),
            "optimize" => "screen 首次加载优化".to_string(),
            "manual" => "手动升级 screen 设计文件".to_string(),
            _ => "screen 文件升级".to_string(),
        });
        let soft_ver = non_empty(&req.soft_ver).unwrap_or_else(|| "screen".to_string());
        let stamp_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or(0);
        let version_uuid = uuid::Uuid::new_v4().to_string();
        let version_name = format!("v{}", stamp_ms);
        let cover = existing_cover;
        let fuid = non_empty(&req.fuid).unwrap_or_default();
        let create_by = non_empty(&req.create_by).unwrap_or_default();

        let base_info = json!({
            "kind": "screen",
            "version_uuid": version_uuid,
            "design_uid": design_uuid,
            "project_uid": project_uid,
            "project": project,
            "work_dir": work_dir_text,
            "web_dir": deploy_dir.to_string_lossy(),
            "web_entry": web_entry,
            "web_dependencies": web_dependencies,
            "web_version": web_version,
            "source_version": source_version,
            "soft_ver": soft_ver,
            "port": port,
            "files": web_files,
            "file_count": web_file_count,
            "total_size": web_total_size,
            "action": action_key,
        });
        let object_info = match req.object_info.clone() {
            Some(Value::String(text)) if !text.trim().is_empty() => text.trim().to_string(),
            Some(Value::Object(map)) => {
                let mut merged = base_info.as_object().cloned().unwrap_or_default();
                for (key, value) in map {
                    merged.insert(key, value);
                }
                Value::Object(merged).to_string()
            }
            Some(other) if !other.is_null() => other.to_string(),
            _ => base_info.to_string(),
        };

        // 版本记录（fuid 留空表示 screen 文件本体在 .screen 工作目录，不归档到 ostfil）
        db::insert(
            db::DESIGN_DB,
            &format!(
                "INSERT INTO design_versions (uuid, cover, design_uid, child_uid, soft_ver, name, logs, fuid, create_by, created_at, updated_at) \
                 VALUES ({}, {}, {}, '', {}, {}, {}, {}, {}, {}, {})",
                db::esc(&version_uuid),
                db::esc(&cover),
                db::esc(&design_uuid),
                db::esc(&soft_ver),
                db::esc(&version_name),
                db::esc(&version_logs),
                db::esc(&fuid),
                db::esc(&create_by),
                db::now_sql(),
                db::now_sql(),
            ),
        )
        .map_err(|(c, m)| (500400, format!("insert design version failed: {} ({})", m, c)))?;

        // 版本对象映射：版本 uuid -> designdb 对象信息
        let object_record_uuid = uuid::Uuid::new_v4().to_string();
        db::insert(
            db::DESIGN_DB,
            &format!(
                "INSERT INTO design_version_objects (uuid, design_uid, version_uuid, project_uid, db_name, collection, object_uid, object_info, created_at, updated_at) \
                 VALUES ({}, {}, {}, {}, {}, 'objects', {}, {}, {}, {})",
                db::esc(&object_record_uuid),
                db::esc(&design_uuid),
                db::esc(&version_uuid),
                db::esc(&project_uid),
                db::esc(&design_uuid),
                db::esc(&version_uuid),
                db::esc(&object_info),
                db::now_sql(),
                db::now_sql(),
            ),
        )
        .map_err(|(c, m)| {
            (
                500400,
                format!("insert design version object failed: {} ({})", m, c),
            )
        })?;

        // 文件变动日志：design_uid = 文件 uuid
        let log_uuid = uuid::Uuid::new_v4().to_string();
        let log_action = if registered { "create" } else { "upgrade" };
        let default_log = if registered {
            format!(
                "注册 screen 设计文件 {}（{}），生成版本 {}",
                design_name, project, version_name
            )
        } else {
            format!(
                "{}：{}，版本 {}",
                if action_key == "publish" {
                    "发布 screen 设计文件"
                } else {
                    "升级 screen 设计文件"
                },
                version_logs,
                version_name
            )
        };
        let log_content = non_empty(&req.content).unwrap_or(default_log);
        let log_remark = non_empty(&req.remark).unwrap_or_else(|| action_key.clone());
        db::insert(
            db::DESIGN_DB,
            &format!(
                "INSERT INTO design_file_logs (uuid, design_uid, project_uid, version_uuid, action, content, remark, create_by, created_at) \
                 VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {})",
                db::esc(&log_uuid),
                db::esc(&design_uuid),
                db::esc(&project_uid),
                db::esc(&version_uuid),
                db::esc(log_action),
                db::esc(&log_content),
                db::esc(&log_remark),
                db::esc(&create_by),
                db::now_sql(),
            ),
        )
        .map_err(|(c, m)| {
            (
                500400,
                format!("insert design file log failed: {} ({})", m, c),
            )
        })?;

        // 现有 workspace（design_files）记录最新版本信息
        db::update(
            db::DESIGN_DB,
            &format!(
                "UPDATE design_files SET latest_version_uuid = {}, latest_version_name = {}, updated_at = {} WHERE uuid = {}",
                db::esc(&version_uuid),
                db::esc(&version_name),
                db::now_sql(),
                db::esc(&design_uuid),
            ),
        )?;

        // 5. 对齐 screen.json：补齐 file_uuid / file_name / project / project_dir（不覆盖已有非空值）
        let mut config_updated = false;
        if config.is_object() {
            let mut changed = false;
            if let Some(obj) = config.as_object_mut() {
                if obj
                    .get("file_uuid")
                    .and_then(Value::as_str)
                    .map(|text| text.trim().is_empty())
                    .unwrap_or(true)
                {
                    obj.insert("file_uuid".to_string(), Value::String(design_uuid.clone()));
                    changed = true;
                }
                if obj
                    .get("file_name")
                    .and_then(Value::as_str)
                    .map(|text| text.trim().is_empty())
                    .unwrap_or(true)
                {
                    obj.insert("file_name".to_string(), Value::String(design_name.clone()));
                    changed = true;
                }
                if obj
                    .get("project")
                    .and_then(Value::as_str)
                    .map(|text| text.trim().is_empty())
                    .unwrap_or(true)
                    && !project.is_empty()
                {
                    obj.insert("project".to_string(), Value::String(project.clone()));
                    changed = true;
                }
                if obj
                    .get("project_dir")
                    .and_then(Value::as_str)
                    .map(|text| text.trim().is_empty())
                    .unwrap_or(true)
                {
                    if let Some(dir) = non_empty(&req.source_dir) {
                        obj.insert("project_dir".to_string(), Value::String(dir));
                        changed = true;
                    }
                }
            }
            if changed {
                if let Ok(text) = serde_json::to_string_pretty(&config) {
                    if std::fs::write(&config_path, format!("{text}\n")).is_ok() {
                        config_updated = true;
                    }
                }
            }
        }

        Ok(json!({
            "uuid": design_uuid,
            "name": design_name,
            "project_uid": project_uid,
            "registered": registered,
            "work_dir": work_dir_text,
            "project": project,
            "source_version": source_version,
            "version_uuid": version_uuid,
            "version_name": version_name,
            "latest_version_uuid": version_uuid,
            "latest_version_name": version_name,
            "object_uuid": object_record_uuid,
            "log_uuid": log_uuid,
            "action": log_action,
            "logs": version_logs,
            "config_updated": config_updated,
        }))
    }
}

/// screen 设计文件升级（FFI 入口）。
#[no_mangle]
pub extern "C" fn post_upgrade_screen_design(
    json_in: *const c_char,
    json_out: *mut c_char,
) -> c_int {
    handle(json_in, json_out, || {
        let req: UpgradeScreenReq = parse_optional(json_in)?;
        upgrade_screen_design(req)
    })
}

// ---------------------------------------------------------------------------
// open_design
// ---------------------------------------------------------------------------

#[derive(Deserialize, Default)]
struct OpenDesignReq {
    uuid: Option<String>,
}

fn safe_file_name(name: &str) -> String {
    name.rsplit(['/', '\\']).next().unwrap_or(name).to_string()
}

/// 设计文件类型是否为 screen（大屏）。
fn design_file_type_name(type_uid: &str) -> Result<String, (i32, String)> {
    if type_uid.trim().is_empty() {
        return Ok(String::new());
    }
    let rows = db::query(
        db::DESIGN_DB,
        &format!(
            "SELECT type_name FROM design_types WHERE uuid = {} LIMIT 1",
            db::esc(type_uid)
        ),
    )?;
    Ok(rows
        .first()
        .and_then(|row| row.get("type_name"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string())
}

/// 按设计文件 uuid / 名称查找对应的 `.screen` 工作目录。
///
/// 优先读取各 `*.screen/screen.json` 中的 `file_uuid` / `file_name` / `project` 字段；
/// 找不到时按目录名回退（`yumen_screen65` → `yumen65.screen`），大小写不敏感。
fn find_screen_work_dir(run_dir: &str, uuid: &str, name: &str) -> Option<std::path::PathBuf> {
    let entries = scan_screen_work_dirs(run_dir);
    let uuid = uuid.trim();
    let name = name.trim();

    // 1. screen.json：file_uuid / file_name / project 精确匹配
    for (_, dir, config) in &entries {
        let file_uuid = json_str(config, "file_uuid");
        if !uuid.is_empty() && !file_uuid.is_empty() && file_uuid.eq_ignore_ascii_case(uuid) {
            return Some(dir.clone());
        }
        let file_name = json_str(config, "file_name");
        if !name.is_empty() && !file_name.is_empty() && file_name.eq_ignore_ascii_case(name) {
            return Some(dir.clone());
        }
        let project = json_str(config, "project");
        if !name.is_empty() && !project.is_empty() && project.eq_ignore_ascii_case(name) {
            return Some(dir.clone());
        }
    }

    // 2. 目录名 / 项目名回退：yumen_screen65 -> yumen65.screen、yumen65_screen_web 等
    if !name.is_empty() {
        let lower = name.to_ascii_lowercase();
        let stripped = lower.replace("_screen", "");
        let mut candidates = vec![lower.clone()];
        if !stripped.is_empty() && stripped != lower {
            candidates.push(stripped);
        }
        for (dir_name, dir, config) in &entries {
            let dir_lower = dir_name.to_ascii_lowercase();
            let stem = dir_lower.strip_suffix(".screen").unwrap_or(&dir_lower);
            if candidates
                .iter()
                .any(|c| c == stem || c == &dir_lower || format!("{c}.screen") == dir_lower)
            {
                return Some(dir.clone());
            }
            let project = json_str(config, "project").to_ascii_lowercase();
            if !project.is_empty() && candidates.iter().any(|c| c == &project) {
                return Some(dir.clone());
            }
        }
    }
    None
}

fn find_screen_exe(run_dir: &str) -> Option<std::path::PathBuf> {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(value) = std::env::var("SCREEN_EXE") {
        let value = value.trim();
        if !value.is_empty() {
            candidates.push(std::path::PathBuf::from(value));
        }
    }
    candidates.push(std::path::PathBuf::from(join(&join(run_dir, "apps"), "screen")).join("screen.exe"));
    candidates.push(std::path::PathBuf::from(join(run_dir, "screen.exe")));
    candidates.push(std::path::PathBuf::from(join(run_dir, "apps")).join("screen"));
    candidates.into_iter().find(|path| path.is_file())
}

/// 打开 screen 类型的设计文件：先停止已有实例，再以对应 .screen 目录启动 screen。
fn open_screen_design(run_dir: &str, uuid: &str, name: &str) -> Result<Value, (i32, String)> {
    let work_dir = find_screen_work_dir(run_dir, uuid, name).ok_or_else(|| {
        (
            404100,
            format!("screen 工作目录不存在（{}）", name),
        )
    })?;
    let exe = find_screen_exe(run_dir).ok_or_else(|| {
        (
            500300,
            "未找到 screen.exe（可放在 <app>\\apps\\screen\\screen.exe 或设置 SCREEN_EXE）"
                .to_string(),
        )
    })?;
    let work_dir_text = work_dir.to_string_lossy().to_string();

    // 已运行的实例先停止，保证每次点击重新加载对应目录内容。
    let _ = std::process::Command::new(&exe)
        .arg("stop")
        .arg("--work-dir")
        .arg(&work_dir_text)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();

    let child = std::process::Command::new(&exe)
        .arg("start")
        .arg("--work-dir")
        .arg(&work_dir_text)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|err| (500300, format!("启动 screen 失败: {err}")))?;

    let config = read_json_file(&work_dir.join("screen.json")).unwrap_or_else(|| json!({}));
    Ok(json!({
        "uuid": uuid,
        "name": name,
        "path": work_dir_text,
        "work_dir": work_dir_text,
        "project": json_str(&config, "project"),
        "port": config.get("port").cloned().unwrap_or(Value::Null),
        "screen": true,
        "pid": child.id(),
    }))
}

/// 点击 workspace 文件：把 ostfil 中的设计文件取到临时路径，并用对应软件打开；
/// screen 类型文件改为启动 screen 运行对应 `.screen` 工作目录。
#[no_mangle]
pub extern "C" fn post_open_design(json_in: *const c_char, json_out: *mut c_char) -> c_int {
    handle(json_in, json_out, || {
        let req: OpenDesignReq = parse_input(json_in)?;
        let uuid = req
            .uuid
            .filter(|s| !s.is_empty())
            .ok_or_else(|| (400103, "uuid is required".to_string()))?;

        let rows = db::query(
            db::DESIGN_DB,
            &format!(
                "SELECT * FROM design_files WHERE uuid = {} LIMIT 1",
                db::esc(&uuid)
            ),
        )?;
        let row = rows
            .first()
            .ok_or_else(|| (404100, "design file not found".to_string()))?;
        let raw_name = row
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let name = safe_file_name(&raw_name);
        if name.is_empty() {
            return Err((400103, "design file name is empty".to_string()));
        }

        let mut fuid = row
            .get("fuid")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if fuid.is_empty() {
            let versions = db::query(
                db::DESIGN_DB,
                &format!(
                    "SELECT fuid FROM design_versions WHERE design_uid = {} AND fuid IS NOT NULL AND fuid <> '' ORDER BY id DESC LIMIT 1",
                    db::esc(&uuid)
                ),
            )?;
            if let Some(version) = versions.first() {
                fuid = version
                    .get("fuid")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
            }
        }

        let mut run_dir = data_path(
            &db::sysinfo(b"post_cur_dir", json!({}))
                .map_err(|(c, m)| (500200, format!("{} ({})", m, c)))?,
        );
        if run_dir.is_empty() {
            run_dir = std::env::current_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
        }
        if run_dir.is_empty() {
            return Err((500200, "current dir is empty".to_string()));
        }

        // screen 类型设计文件：不查 ostfil，直接启动 screen 运行对应的 .screen 目录。
        let type_uid = row
            .get("type_uid")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let type_name = design_file_type_name(&type_uid)?;
        if type_name.eq_ignore_ascii_case("screen") {
            return open_screen_design(&run_dir, &uuid, &name);
        }

        let mut source_path = String::new();
        if !fuid.is_empty() {
            // 让 ostfil 确保 original 存在（必要时从 original.z 解压恢复）
            let _ = db::ostfil(b"post_get_fil", json!({ "uuid": fuid }));
            let original = join(&join(&join(&run_dir, "storage"), &fuid), "original");
            if std::path::Path::new(&original).is_file() {
                source_path = original;
            }
        }
        if source_path.is_empty() {
            // 历史数据兜底：旧版本曾把主文件放在 workspace/<name>
            let legacy = join(&join(&run_dir, "workspace"), &name);
            if std::path::Path::new(&legacy).is_file() {
                source_path = legacy;
            }
        }
        if source_path.is_empty() {
            return Err((
                404100,
                "design file content not found in ostfil storage".to_string(),
            ));
        }

        let temp_dir = std::env::temp_dir()
            .join("workspace_lib")
            .join("open")
            .join(&uuid);
        std::fs::create_dir_all(&temp_dir)
            .map_err(|e| (500300, format!("prepare open dir failed: {}", e)))?;
        let local_path_buf = temp_dir.join(&name);
        let local_path = local_path_buf.to_string_lossy().to_string();
        std::fs::copy(&source_path, &local_path_buf)
            .map_err(|e| (500300, format!("copy design file failed: {}", e)))?;

        // 打开文件统一委托 designsoft_lib 的 post_open：
        // CorelDRAW 走 COM，ArtCraft 系设计软件走便携包/本地软件启动，并传入设计类型作为 keyword。
        let mut open_body = json!({ "path": local_path });
        if !type_name.trim().is_empty() {
            open_body["keyword"] = json!(type_name.trim());
        }
        let opened = db::designsoft(b"post_open", open_body)
            .map_err(|(c, m)| (500300, format!("open document failed: {} ({})", m, c)))?;
        let data = opened.get("data").cloned().unwrap_or(Value::Null);
        let mut software = data
            .get("keyword")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if software.is_empty() {
            software = data
                .get("software")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
        }
        if software.is_empty() {
            software = type_name.trim().to_string();
        }

        Ok(json!({
            "uuid": uuid,
            "name": name,
            "path": local_path,
            "fuid": fuid,
            "type_name": type_name,
            "software": software,
            "keyword": data.get("keyword").cloned().unwrap_or(Value::Null),
            "entry": data.get("entry").cloned().unwrap_or(Value::Null),
            "exe": data.get("exe").cloned().unwrap_or(Value::Null),
            "via": data.get("via").cloned().unwrap_or(Value::Null),
            "version": data.get("version").cloned().unwrap_or(Value::Null),
        }))
    })
}

// ---------------------------------------------------------------------------
// import_design / design_dir_match
// ---------------------------------------------------------------------------

/// 支持导入（可编辑）的设计文件扩展名（与 designsoft_lib 的打开路由一致）。
const EDITABLE_EXTENSIONS: &[&str] = &[
    "cdr",
    "psd",
    "ai",
    "indd",
    "dwg",
    "dxf",
    "dwt",
    "pptx",
    "ppt",
    "deckcraft",
    "designcraft",
    "idml",
    "ecproj",
    "fcproj",
    "fcmod",
    "pcraft",
    "pdf",
    "vectorcraft",
    "svg",
    "svgz",
    "lightcraft",
];

fn is_editable_extension(ext: &str) -> bool {
    let ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    EDITABLE_EXTENSIONS.iter().any(|item| *item == ext)
}

/// 扩展名 → 设计软件名（designsoft_lib 的 keyword 约定）。
fn software_name_for_extension(ext: &str) -> &'static str {
    match ext
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase()
        .as_str()
    {
        "cdr" => "coreldraw",
        "psd" => "photoshop",
        "ai" => "illustrator",
        "indd" => "indesign",
        "dwg" | "dwt" => "autocad",
        "dxf" => "cadcraft",
        "deckcraft" | "pptx" | "ppt" => "deckcraft",
        "designcraft" | "idml" => "designcraft",
        "ecproj" => "effectcraft",
        "fcproj" | "fcmod" => "filmcraft",
        "pcraft" => "photocraft",
        "pdf" => "pdfcraft",
        "vectorcraft" | "svg" | "svgz" => "vectorcraft",
        "lightcraft" => "lightcraft",
        _ => "",
    }
}

/// 按扩展名匹配 design_types（先看 extra 后缀名，再看软件名 type_name）。
fn design_type_by_extension(ext: &str) -> Result<Option<(String, String)>, (i32, String)> {
    let ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    if ext.is_empty() {
        return Ok(None);
    }
    let rows = db::query(
        db::DESIGN_DB,
        "SELECT uuid, type_name, extra FROM design_types ORDER BY id ASC",
    )?;
    for row in &rows {
        let extra = row_str(row, "extra");
        if extra
            .split(|c: char| c == ',' || c == ';' || c == '|' || c == ' ')
            .any(|part| part.trim().trim_start_matches('.').eq_ignore_ascii_case(&ext))
        {
            return Ok(Some((
                row_str(row, "uuid").to_string(),
                row_str(row, "type_name").to_string(),
            )));
        }
    }
    let software = software_name_for_extension(&ext);
    if !software.is_empty() {
        if let Some(row) = rows
            .iter()
            .find(|row| row_str(row, "type_name").eq_ignore_ascii_case(software))
        {
            return Ok(Some((
                row_str(row, "uuid").to_string(),
                row_str(row, "type_name").to_string(),
            )));
        }
    }
    Ok(None)
}

/// 解析设计类型：优先用传入的 type_uid / type_name，缺项时回查 design_types 补齐。
fn resolve_design_type(
    type_uid: Option<&str>,
    type_name: Option<&str>,
) -> Result<(String, String), (i32, String)> {
    let rows = db::query(db::DESIGN_DB, "SELECT uuid, type_name FROM design_types")?;
    let uid = type_uid.unwrap_or("").trim();
    let name = type_name.unwrap_or("").trim();
    if !uid.is_empty() {
        if let Some(row) = rows
            .iter()
            .find(|row| row_str(row, "uuid").eq_ignore_ascii_case(uid))
        {
            return Ok((
                row_str(row, "uuid").to_string(),
                row_str(row, "type_name").to_string(),
            ));
        }
        return Ok((uid.to_string(), name.to_string()));
    }
    if !name.is_empty() {
        if let Some(row) = rows
            .iter()
            .find(|row| row_str(row, "type_name").eq_ignore_ascii_case(name))
        {
            return Ok((
                row_str(row, "uuid").to_string(),
                row_str(row, "type_name").to_string(),
            ));
        }
        return Ok((String::new(), name.to_string()));
    }
    Ok((String::new(), String::new()))
}

struct DirMatch {
    type_uid: String,
    type_name: String,
    rule: Value,
}

fn normalize_dir_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

/// 单条目录规则是否命中（自定义规则表里的 rule_type / pattern）。
fn dir_rule_matches(rule_type: &str, pattern: &str, path: &Path) -> bool {
    let pattern = pattern.trim();
    if pattern.is_empty() {
        return false;
    }
    match rule_type.trim().to_ascii_lowercase().as_str() {
        "path" => normalize_dir_path(Path::new(pattern)) == normalize_dir_path(path),
        "suffix" => path
            .file_name()
            .map(|name| {
                name.to_string_lossy()
                    .to_ascii_lowercase()
                    .ends_with(&pattern.to_ascii_lowercase())
            })
            .unwrap_or(false),
        "has_file" => path.join(pattern).exists(),
        _ => false,
    }
}

/// 内置目录规则：screen 工作目录（含 screen.json 或目录名以 .screen 结尾）。
fn builtin_dir_match(path: &Path) -> Option<(String, String)> {
    let has_screen_json = path.join("screen.json").is_file();
    let suffix_screen = path
        .file_name()
        .map(|name| {
            name.to_string_lossy()
                .to_ascii_lowercase()
                .ends_with(".screen")
        })
        .unwrap_or(false);
    if has_screen_json || suffix_screen {
        let (rule_type, pattern) = if has_screen_json {
            ("has_file", "screen.json")
        } else {
            ("suffix", ".screen")
        };
        return Some((rule_type.to_string(), pattern.to_string()));
    }
    None
}

fn match_design_dir(path: &Path) -> Result<Option<DirMatch>, (i32, String)> {
    let rows = db::query(
        db::DESIGN_DB,
        "SELECT * FROM design_dir_rules ORDER BY id ASC",
    )
    .unwrap_or_default();

    // 1. 自定义规则（先配置先生效）
    for row in &rows {
        let rule_type = row_str(row, "rule_type");
        let pattern = row_str(row, "pattern");
        if !dir_rule_matches(rule_type, pattern, path) {
            continue;
        }
        let (type_uid, type_name) = resolve_design_type(
            Some(row_str(row, "type_uid")),
            Some(row_str(row, "type_name")),
        )?;
        return Ok(Some(DirMatch {
            type_uid,
            type_name,
            rule: json!({
                "rule_type": rule_type.to_ascii_lowercase(),
                "pattern": pattern,
                "builtin": false,
                "uuid": row_str(row, "uuid"),
            }),
        }));
    }

    // 2. 内置规则
    if let Some((rule_type, pattern)) = builtin_dir_match(path) {
        let (type_uid, type_name) = resolve_design_type(None, Some("screen"))?;
        return Ok(Some(DirMatch {
            type_uid,
            type_name,
            rule: json!({
                "rule_type": rule_type,
                "pattern": pattern,
                "builtin": true,
            }),
        }));
    }

    Ok(None)
}

#[derive(Deserialize, Default)]
struct DesignDirMatchReq {
    path: Option<String>,
}

/// 目录匹配：输入 `{ path }`，返回是否匹配以及命中的规则与设计类型。
#[no_mangle]
pub extern "C" fn post_design_dir_match(
    json_in: *const c_char,
    json_out: *mut c_char,
) -> c_int {
    handle(json_in, json_out, || {
        let req: DesignDirMatchReq = parse_optional(json_in)?;
        let path_text = non_empty(&req.path)
            .ok_or_else(|| (400103, "path is required".to_string()))?;
        ensure_design_version_tables()?;
        let path = Path::new(&path_text);
        let is_dir = path.is_dir();
        if !is_dir {
            return Ok(json!({
                "path": path_text,
                "is_dir": false,
                "matched": false,
                "type_uid": Value::Null,
                "type_name": Value::Null,
                "rule": Value::Null,
            }));
        }
        match match_design_dir(path)? {
            Some(found) => Ok(json!({
                "path": path_text,
                "is_dir": true,
                "matched": true,
                "type_uid": found.type_uid,
                "type_name": found.type_name,
                "rule": found.rule,
            })),
            None => Ok(json!({
                "path": path_text,
                "is_dir": true,
                "matched": false,
                "type_uid": Value::Null,
                "type_name": Value::Null,
                "rule": Value::Null,
            })),
        }
    })
}

#[derive(Deserialize, Default)]
struct ImportDesignReq {
    project_uid: Option<String>,
    path: Option<String>,
    type_uid: Option<String>,
    type_name: Option<String>,
    name: Option<String>,
    description: Option<String>,
    create_by: Option<String>,
    save_rule: Option<bool>,
    rule_type: Option<String>,
    pattern: Option<String>,
}

fn import_design_file(
    project_uid: &str,
    path: &Path,
    type_uid: &str,
    type_name: &str,
    name_override: &str,
    description: &str,
    create_by: &str,
) -> Result<Value, (i32, String)> {
    let file_name = path
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_default();
    if file_name.is_empty() {
        return Err((400103, "file name is empty".to_string()));
    }
    let display_name = if name_override.trim().is_empty() {
        file_name.clone()
    } else {
        name_override.trim().to_string()
    };
    let ext = path
        .extension()
        .map(|value| value.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let source_path = path.to_string_lossy().to_string();

    // 经 libostfil 把源文件复制进 storage/<uuid>/original，完成「迁移到本系统」。
    let stored = db::ostfil(b"post_storage", json!({ "file_path": source_path }))
        .map_err(|(c, m)| (500400, format!("ostfil storage failed: {} ({})", m, c)))?;
    let stored_data = stored.get("data").cloned().unwrap_or(Value::Null);
    let storage_uuid = stored_data
        .get("uuid")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if storage_uuid.is_empty() {
        return Err((500400, "ostfil returned empty uuid".to_string()));
    }
    let storage_size = stored_data
        .get("size")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let sha256 = stored_data
        .get("sha256")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let design_uuid = uuid::Uuid::new_v4().to_string();
    let version_uuid = uuid::Uuid::new_v4().to_string();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let version_name = format!("v{}", stamp);
    let version_logs = "导入设计文件";

    let type_uid_sql = if type_uid.trim().is_empty() {
        "NULL".to_string()
    } else {
        db::esc(type_uid.trim())
    };

    db::insert(
        db::DESIGN_DB,
        &format!(
            "INSERT INTO design_files (uuid, project_uid, type_uid, name, description, create_by, cover, fuid, latest_version_uuid, latest_version_name, created_at, updated_at) VALUES ({}, {}, {}, {}, {}, {}, '', {}, {}, {}, {}, {})",
            db::esc(&design_uuid),
            db::esc(project_uid),
            type_uid_sql,
            db::esc(&display_name),
            db::esc(description),
            db::esc(create_by),
            db::esc(&storage_uuid),
            db::esc(&version_uuid),
            db::esc(&version_name),
            db::now_sql(),
            db::now_sql(),
        ),
    )
    .map_err(|(c, m)| (500400, format!("insert design file failed: {} ({})", m, c)))?;

    db::insert(
        db::DESIGN_DB,
        &format!(
            "INSERT INTO design_versions (uuid, cover, design_uid, child_uid, soft_ver, name, logs, fuid, create_by, created_at, updated_at) VALUES ({}, '', {}, '', '', {}, {}, {}, {}, {}, {})",
            db::esc(&version_uuid),
            db::esc(&design_uuid),
            db::esc(&version_name),
            db::esc(version_logs),
            db::esc(&storage_uuid),
            db::esc(create_by),
            db::now_sql(),
            db::now_sql(),
        ),
    )
    .map_err(|(c, m)| (500400, format!("insert design version failed: {} ({})", m, c)))?;

    let object_info = json!({
        "kind": "import",
        "design_uid": design_uuid,
        "project_uid": project_uid,
        "version_uuid": version_uuid,
        "name": version_name,
        "file_name": display_name,
        "extension": ext,
        "type_uid": type_uid,
        "type_name": type_name,
        "source_path": source_path,
        "storage_uuid": storage_uuid,
        "size": storage_size,
        "sha256": sha256,
        "logs": version_logs,
    });
    let object_record_uuid = uuid::Uuid::new_v4().to_string();
    db::insert(
        db::DESIGN_DB,
        &format!(
            "INSERT INTO design_version_objects (uuid, design_uid, version_uuid, project_uid, db_name, collection, object_uid, object_info, created_at, updated_at) VALUES ({}, {}, {}, {}, {}, 'objects', {}, {}, {}, {})",
            db::esc(&object_record_uuid),
            db::esc(&design_uuid),
            db::esc(&version_uuid),
            db::esc(project_uid),
            db::esc(&design_uuid),
            db::esc(&version_uuid),
            db::esc(&object_info.to_string()),
            db::now_sql(),
            db::now_sql(),
        ),
    )
    .map_err(|(c, m)| {
        (
            500400,
            format!("insert design version object failed: {} ({})", m, c),
        )
    })?;

    let log_uuid = uuid::Uuid::new_v4().to_string();
    let log_content = format!("导入设计文件 {}，版本 {}", display_name, version_name);
    db::insert(
        db::DESIGN_DB,
        &format!(
            "INSERT INTO design_file_logs (uuid, design_uid, project_uid, version_uuid, action, content, remark, create_by, created_at) VALUES ({}, {}, {}, {}, 'create', {}, '', {}, {})",
            db::esc(&log_uuid),
            db::esc(&design_uuid),
            db::esc(project_uid),
            db::esc(&version_uuid),
            db::esc(&log_content),
            db::esc(create_by),
            db::now_sql(),
        ),
    )
    .map_err(|(c, m)| (500400, format!("insert design file log failed: {} ({})", m, c)))?;

    Ok(json!({
        "kind": "file",
        "uuid": design_uuid,
        "name": display_name,
        "type_uid": type_uid,
        "type_name": type_name,
        "fuid": storage_uuid,
        "storage_uuid": storage_uuid,
        "storage_size": storage_size,
        "sha256": sha256,
        "version_uuid": version_uuid,
        "version_name": version_name,
        "latest_version_uuid": version_uuid,
        "latest_version_name": version_name,
        "object_uuid": object_record_uuid,
        "log_uuid": log_uuid,
    }))
}

/// 导入本机文件或目录为设计文件：
/// - 文件：可编辑的设计文件迁移进 ostfil 并创建 design_files / 版本 / 映射 / 日志；
/// - 目录：按目录规则匹配设计类型，screen 目录走 register 注册；可用 save_rule 保存匹配规则。
#[no_mangle]
pub extern "C" fn post_import_design(
    json_in: *const c_char,
    json_out: *mut c_char,
) -> c_int {
    handle(json_in, json_out, || {
        let req: ImportDesignReq = parse_optional(json_in)?;
        let project_uid = non_empty(&req.project_uid)
            .ok_or_else(|| (400103, "project_uid is required".to_string()))?;
        let raw_path =
            non_empty(&req.path).ok_or_else(|| (400103, "path is required".to_string()))?;
        ensure_design_file_columns()?;
        ensure_design_version_tables()?;

        let path = PathBuf::from(&raw_path);
        let normalized = raw_path
            .trim()
            .trim_end_matches(['\\', '/'])
            .to_string();
        if !path.exists() {
            return Err((404100, format!("路径不存在: {normalized}")));
        }

        // 可选：把本次目录的匹配规则保存下来（例如选择了一次 screen 目录）
        if req.save_rule.unwrap_or(false) {
            let rule_type = non_empty(&req.rule_type)
                .ok_or_else(|| (400103, "rule_type is required when save_rule=true".to_string()))?;
            let pattern = non_empty(&req.pattern)
                .ok_or_else(|| (400103, "pattern is required when save_rule=true".to_string()))?;
            let (type_uid, type_name) =
                resolve_design_type(req.type_uid.as_deref(), req.type_name.as_deref())?;
            if type_uid.is_empty() && type_name.is_empty() {
                return Err((
                    400103,
                    "type_name or type_uid is required when save_rule=true".to_string(),
                ));
            }
            let exists = db::query(
                db::DESIGN_DB,
                &format!(
                    "SELECT uuid FROM design_dir_rules WHERE lower(rule_type) = lower({}) AND lower(pattern) = lower({}) LIMIT 1",
                    db::esc(&rule_type),
                    db::esc(&pattern),
                ),
            )?;
            if exists.is_empty() {
                let rule_uuid = uuid::Uuid::new_v4().to_string();
                db::insert(
                    db::DESIGN_DB,
                    &format!(
                        "INSERT INTO design_dir_rules (uuid, type_uid, type_name, rule_type, pattern, created_at, updated_at) VALUES ({}, {}, {}, {}, {}, {}, {})",
                        db::esc(&rule_uuid),
                        db::esc(&type_uid),
                        db::esc(&type_name),
                        db::esc(&rule_type),
                        db::esc(&pattern),
                        db::now_sql(),
                        db::now_sql(),
                    ),
                )
                .map_err(|(c, m)| {
                    (500400, format!("save design dir rule failed: {} ({})", m, c))
                })?;
            }
        }

        if path.is_dir() {
            let screen_uid = screen_type_uid().unwrap_or_default();
            let (type_uid, type_name, rule) = match match_design_dir(&path)? {
                Some(found) => (found.type_uid, found.type_name, Some(found.rule)),
                None => {
                    let uid = non_empty(&req.type_uid).unwrap_or_default();
                    let name = non_empty(&req.type_name).unwrap_or_default();
                    if uid.is_empty() && name.is_empty() {
                        return Err((
                            400104,
                            "目录未匹配到设计类型规则（可为该目录设置匹配规则后重试）".to_string(),
                        ));
                    }
                    let (uid, name) =
                        resolve_design_type(req.type_uid.as_deref(), req.type_name.as_deref())?;
                    (uid, name, None)
                }
            };
            let is_screen = type_name.eq_ignore_ascii_case("screen")
                || (!screen_uid.is_empty() && type_uid.eq_ignore_ascii_case(&screen_uid));
            if !is_screen {
                return Err((
                    400105,
                    format!("暂不支持导入 {} 类型的目录: {}", type_name, normalized),
                ));
            }
            let mut screen_req = UpgradeScreenReq::default();
            screen_req.work_dir = Some(normalized.clone());
            screen_req.project_uid = Some(project_uid);
            screen_req.register = Some(true);
            screen_req.action = Some("register".to_string());
            screen_req.name = non_empty(&req.name);
            screen_req.description = non_empty(&req.description);
            screen_req.create_by = non_empty(&req.create_by);
            screen_req.logs = Some("注册 screen 设计文件".to_string());
            let mut value = upgrade_screen_design(screen_req)?;
            if let Some(obj) = value.as_object_mut() {
                obj.insert("kind".to_string(), json!("screen"));
                obj.insert("path".to_string(), json!(normalized));
                if let Some(rule) = rule {
                    obj.insert("rule".to_string(), rule);
                }
            }
            return Ok(value);
        }

        // 文件：按扩展名匹配设计类型并迁移到本系统
        let file_name = path
            .file_name()
            .map(|value| value.to_string_lossy().to_string())
            .unwrap_or_default();
        let ext = path
            .extension()
            .map(|value| value.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        let has_type = non_empty(&req.type_uid).is_some() || non_empty(&req.type_name).is_some();
        let (type_uid, type_name) = if has_type {
            resolve_design_type(req.type_uid.as_deref(), req.type_name.as_deref())?
        } else {
            match design_type_by_extension(&ext)? {
                Some(found) => found,
                None => {
                    if !is_editable_extension(&ext) {
                        return Err((
                            400104,
                            format!("不是可编辑的设计文件: {}", file_name),
                        ));
                    }
                    (
                        String::new(),
                        software_name_for_extension(&ext).to_string(),
                    )
                }
            }
        };
        if type_uid.is_empty() && type_name.is_empty() && !is_editable_extension(&ext) {
            return Err((400104, format!("不是可编辑的设计文件: {}", file_name)));
        }

        import_design_file(
            &project_uid,
            &path,
            &type_uid,
            &type_name,
            req.name.as_deref().unwrap_or(""),
            req.description.as_deref().unwrap_or(""),
            req.create_by.as_deref().unwrap_or(""),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_file_name_strips_directory() {
        assert_eq!(safe_file_name("x/y/263.cdr"), "263.cdr");
        assert_eq!(safe_file_name("D:\\a\\b.psd"), "b.psd");
    }

    #[test]
    fn parse_name_splits_puid_and_uuid() {
        let (p, u) = parse_name("D:\\a\\p_123.cdr");
        assert_eq!(p, "p");
        assert_eq!(u, "123");
    }

    #[test]
    fn parse_name_without_separator() {
        let (p, u) = parse_name("D:\\a\\plain.cdr");
        assert_eq!(p, "plain");
        assert_eq!(u, "");
    }

    #[test]
    fn join_uses_separator() {
        assert!(join("a", "b").contains(MAIN_SEPARATOR));
    }

    #[test]
    fn find_screen_work_dir_matches_uuid_name_and_project() {
        let root = std::env::temp_dir().join(format!(
            "workspace_lib_screen_test_{}",
            uuid::Uuid::new_v4()
        ));
        let work = root.join("screen").join("yumen98.screen");
        std::fs::create_dir_all(&work).unwrap();
        std::fs::write(
            work.join("screen.json"),
            r#"{"version":1,"port":45001,"project":"yumen98_screen_web","file_uuid":"file-uuid-98"}"#,
        )
        .unwrap();
        let root_text = root.to_string_lossy().to_string();

        assert_eq!(
            find_screen_work_dir(&root_text, "file-uuid-98", "whatever").unwrap(),
            work
        );
        assert_eq!(
            find_screen_work_dir(&root_text, "", "yumen_screen98").unwrap(),
            work
        );
        assert_eq!(
            find_screen_work_dir(&root_text, "", "yumen98").unwrap(),
            work
        );
        assert_eq!(
            find_screen_work_dir(&root_text, "", "yumen98_screen_web").unwrap(),
            work
        );
        assert!(find_screen_work_dir(&root_text, "missing", "missing").is_none());
        assert_eq!(screen_work_dir_stem(&work), "yumen98");

        let scanned = scan_screen_work_dirs(&root_text);
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].0, "yumen98.screen");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn editable_extension_and_software_mapping() {
        assert!(is_editable_extension("dxf"));
        assert!(is_editable_extension(".CDR"));
        assert!(!is_editable_extension("txt"));
        assert_eq!(software_name_for_extension("dxf"), "cadcraft");
        assert_eq!(software_name_for_extension("svg"), "vectorcraft");
        assert_eq!(software_name_for_extension("psd"), "photoshop");
    }

    #[test]
    fn dir_rule_matches_kinds() {
        let root = std::env::temp_dir().join(format!(
            "workspace_lib_dir_rule_test_{}",
            uuid::Uuid::new_v4()
        ));
        let screen_dir = root.join("yumen98.screen");
        let other_dir = root.join("foo");
        std::fs::create_dir_all(&screen_dir).unwrap();
        std::fs::create_dir_all(&other_dir).unwrap();
        std::fs::write(other_dir.join("screen.json"), "{}").unwrap();
        std::fs::write(screen_dir.join("index.html"), "<html></html>").unwrap();

        assert!(dir_rule_matches("suffix", ".screen", &screen_dir));
        assert!(!dir_rule_matches("suffix", ".screen", &other_dir));
        assert!(dir_rule_matches("has_file", "screen.json", &other_dir));
        assert!(!dir_rule_matches("has_file", "screen.json", &screen_dir));
        assert!(dir_rule_matches(
            "path",
            &other_dir.to_string_lossy(),
            &other_dir
        ));
        assert!(!dir_rule_matches("path", &screen_dir.to_string_lossy(), &other_dir));
        assert!(!dir_rule_matches("unknown", "x", &other_dir));

        assert_eq!(
            builtin_dir_match(&screen_dir),
            Some(("suffix".to_string(), ".screen".to_string()))
        );
        assert_eq!(
            builtin_dir_match(&other_dir),
            Some(("has_file".to_string(), "screen.json".to_string()))
        );
        let plain = root.join("plain");
        std::fs::create_dir_all(&plain).unwrap();
        assert_eq!(builtin_dir_match(&plain), None);

        let _ = std::fs::remove_dir_all(&root);
    }
}
