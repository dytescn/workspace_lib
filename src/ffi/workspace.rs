use crate::ffi::crud::{self, Resource};
use crate::utils::cjson::{handle, parse_input, parse_optional};
use crate::utils::db;
use serde::Deserialize;
use serde_json::{json, Value};
use std::ffi::{c_char, c_int};
use std::path::MAIN_SEPARATOR;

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

        db::create_table(db::DESIGN_DB, "design_files", "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, project_uid TEXT, organ_uid TEXT, flow_uid TEXT, type_uid TEXT, name TEXT, description TEXT, create_by TEXT, cover TEXT, fuid TEXT, created_at TEXT DEFAULT (datetime('now','localtime')), updated_at TEXT DEFAULT (datetime('now','localtime'))")?;
        ensure_design_file_fuid()?;
        db::create_table(db::DESIGN_DB, "design_types", "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, type_name TEXT, icon TEXT, extra TEXT, created_at TEXT DEFAULT (datetime('now','localtime')), updated_at TEXT DEFAULT (datetime('now','localtime'))")?;
        db::create_table(db::DESIGN_DB, "design_versions", "id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE, cover TEXT, design_uid TEXT, child_uid TEXT, soft_ver TEXT, name TEXT, logs TEXT, fuid TEXT, create_by TEXT, created_at TEXT DEFAULT (datetime('now','localtime')), updated_at TEXT DEFAULT (datetime('now','localtime'))")?;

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
        ];
        for sql in design_indexes {
            db::update(db::DESIGN_DB, sql)?;
        }

        Ok(json!({
            "tables": 8,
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

fn ensure_design_file_fuid() -> Result<(), (i32, String)> {
    match db::update(
        db::DESIGN_DB,
        "ALTER TABLE design_files ADD COLUMN fuid TEXT",
    ) {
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

#[no_mangle]
pub extern "C" fn post_save_design(json_in: *const c_char, json_out: *mut c_char) -> c_int {
    handle(json_in, json_out, || {
        let req: SaveDesignReq = parse_input(json_in)?;
        let project_uid = req
            .project_uid
            .filter(|s| !s.is_empty())
            .ok_or_else(|| (400103, "project_uid is required".to_string()))?;
        let ver = req.ver.unwrap_or_else(|| "26".to_string());

        ensure_design_file_fuid()?;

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

        let existing = db::query(
            db::DESIGN_DB,
            &format!(
                "SELECT * FROM design_files WHERE uuid = {} LIMIT 1",
                db::esc(&uuid)
            ),
        )?;
        if let Some(row) = existing.first() {
            let id = row.get("id").and_then(Value::as_i64).unwrap_or(0);
            if id > 0 {
                let mut sets = vec![
                    format!("fuid = {}", db::esc(&storage_uuid)),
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
                    "INSERT INTO design_files (uuid, project_uid, name, cover, fuid, created_at, updated_at) VALUES ({}, {}, {}, {}, {}, {}, {})",
                    db::esc(&uuid),
                    db::esc(&project_uid),
                    db::esc(&file_name),
                    db::esc(&cover),
                    db::esc(&storage_uuid),
                    db::now_sql(),
                    db::now_sql(),
                ),
            )?;
        }

        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let version_uuid = uuid::Uuid::new_v4().to_string();
        db::insert(
            db::DESIGN_DB,
            &format!(
                "INSERT INTO design_versions (uuid, cover, design_uid, child_uid, soft_ver, name, logs, fuid, create_by, created_at, updated_at) \
                 VALUES ({}, {}, {}, '', {}, {}, '自动保存', {}, '', {}, {})",
                db::esc(&version_uuid),
                db::esc(&cover),
                db::esc(&uuid),
                db::esc(&ver),
                db::esc(&format!("v{}", stamp)),
                db::esc(&storage_uuid),
                db::now_sql(),
                db::now_sql(),
            ),
        )
        .map_err(|(c, m)| (500400, format!("insert design version failed: {} ({})", m, c)))?;

        Ok(json!({
            "uuid": uuid,
            "puid": puid,
            "file_name": file_name,
            "fuid": storage_uuid,
            "storage_uuid": storage_uuid,
            "storage_size": storage_size,
            "sha256": sha256,
            "version_uuid": version_uuid,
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

/// 按设计文件 uuid 查找对应的 `.screen` 工作目录。
///
/// 优先读取各 `*.screen/screen.json` 中的 `file_uuid` / `file_name` 字段；
/// 找不到时按文件名回退（`yumen_screen65` → `yumen65.screen`）。
fn find_screen_work_dir(run_dir: &str, uuid: &str, name: &str) -> Option<std::path::PathBuf> {
    let root = std::path::PathBuf::from(join(run_dir, "screen"));
    if root.is_dir() {
        if let Ok(entries) = std::fs::read_dir(&root) {
            for entry in entries.flatten() {
                let dir = entry.path();
                if !dir.is_dir() {
                    continue;
                }
                let config = dir.join("screen.json");
                if let Ok(text) = std::fs::read_to_string(&config) {
                    if let Ok(value) = serde_json::from_str::<Value>(&text) {
                        if value.get("file_uuid").and_then(Value::as_str) == Some(uuid) {
                            return Some(dir);
                        }
                        if value.get("file_name").and_then(Value::as_str) == Some(name) {
                            return Some(dir);
                        }
                    }
                }
            }
        }
    }

    let mut candidates: Vec<String> = Vec::new();
    let stripped = name.replace("_screen", "");
    if !stripped.is_empty() && stripped != name {
        candidates.push(format!("{stripped}.screen"));
    }
    candidates.push(format!("{name}.screen"));
    candidates
        .into_iter()
        .map(|dir_name| root.join(dir_name))
        .find(|path| path.is_dir())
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

    Ok(json!({
        "uuid": uuid,
        "name": name,
        "path": work_dir_text,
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
        if design_file_type_name(&type_uid)?.eq_ignore_ascii_case("screen") {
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

        // 打开文件统一委托 designsoft_lib 的 COM 接口（post_open），
        // 不使用子进程 / 系统默认关联程序。
        let opened = db::designsoft(b"post_open", json!({ "path": local_path }))
            .map_err(|(c, m)| (500300, format!("open document failed: {} ({})", m, c)))?;
        let data = opened.get("data").cloned().unwrap_or(Value::Null);
        let software = data
            .get("keyword")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        Ok(json!({
            "uuid": uuid,
            "name": name,
            "path": local_path,
            "fuid": fuid,
            "software": software,
            "version": data.get("version").cloned().unwrap_or(Value::Null),
        }))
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
}
