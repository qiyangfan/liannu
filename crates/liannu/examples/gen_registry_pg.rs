//! PostgreSQL 内置函数登记表生成器（002 任务 2.2）。
//!
//! 读官方目录文件 `pg_proc.dat`（取自 postgres/postgres@ea39d58e4b8242ec5da211364b20ffd3d4000a51，
//! 2026-11-30），按波动性分类：`i`（缺省）→ pure，`s` → nondeterministic，`v` → 按
//! 人工分拣表分 `side_effecting` / `nondeterministic`。重新生成与已入库登记表必须
//! 逐字节相同（测试强制）。
//!
//! 运行：`cargo run -p liannu --example gen_registry_pg`

// 生成器读目录文件、写登记表源文件：构建期工具的文件访问与时钟（零 IO 禁令针对核心库本体）。
#![allow(clippy::disallowed_methods)]

use std::fmt::Write as _;

const DAT: &str = "openspec/changes/002-dialect-matrix/vendor/pg_proc.dat";
const SOURCE_TAG: &str = "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51";

/// 人工分拣表（002 任务 2.3）：易变函数（provolatile `v`）里官方文档写明改状态 / 读写
/// 文件 / 访问网络的，归 `side_effecting`；理由见各注释行。未列入的易变函数归
/// `nondeterministic`（fail-closed 方向：严格模式默认不放行，拒绝模式只拦这里登记的）。
const SIDE_EFFECTING_VOLATILE: &[&str] = &[
    // 序列（改变序列状态，不随事务回滚）
    "nextval",
    "setval",
    // 服务器文件读与目录列举
    "pg_read_file",
    "pg_read_binary_file",
    "pg_stat_file",
    "pg_ls_dir",
    "pg_read_server_files",
    // 服务器信号与日志
    "pg_cancel_backend",
    "pg_terminate_backend",
    "pg_reload_conf",
    "pg_rotate_logfile",
    "pg_log_backend_memory_contexts",
    // 备份、恢复与复制控制
    "pg_create_restore_point",
    "pg_backup_start",
    "pg_backup_stop",
    "pg_start_backup",
    "pg_stop_backup",
    "pg_switch_wal",
    "pg_switch_walfile",
    "pg_promote",
    "pg_wal_replay_pause",
    "pg_wal_replay_resume",
    "pg_export_snapshot",
    "pg_log_standby_snapshot",
    "pg_create_physical_replication_slot",
    "pg_create_logical_replication_slot",
    "pg_copy_physical_replication_slot",
    "pg_copy_logical_replication_slot",
    "pg_drop_replication_slot",
    "pg_replication_slot_advance",
    "pg_replication_origin_create",
    "pg_replication_origin_drop",
    "pg_replication_origin_oid",
    "pg_replication_origin_session_setup",
    "pg_replication_origin_session_reset",
    "pg_replication_origin_session_is_setup",
    "pg_replication_origin_session_progress",
    "pg_replication_origin_xact_setup",
    "pg_replication_origin_xact_reset",
    "pg_replication_origin_xact_rewind",
    "pg_replication_origin_advance",
    "pg_replication_origin_progress",
    "pg_logical_emit_message",
    "pg_logical_slot_get_changes",
    "pg_logical_slot_peek_changes",
    "pg_logical_slot_get_binary_changes",
    "pg_logical_slot_peek_binary_changes",
    "pg_sync_replication_slots",
    // 统计信息篡改
    "pg_restore_relation_stats",
    "pg_clear_relation_stats",
    "pg_restore_attribute_stats",
    "pg_clear_attribute_stats",
    "pg_restore_extended_stats",
    "pg_clear_extended_stats",
    // 索引维护
    "brin_summarize_new_values",
    "brin_summarize_range",
    "brin_desummarize_range",
    "gin_clean_pending_list",
    // 配置、延时与通知（pg_sleep 官方标 stable，但改变服务器行为——分拣到副作用）
    "set_config",
    "pg_sleep",
    "pg_sleep_for",
    "pg_sleep_until",
    // 咨询锁整族（会话/事务共享锁状态）
    "pg_advisory_lock",
    "pg_advisory_lock_shared",
    "pg_advisory_unlock",
    "pg_advisory_unlock_all",
    "pg_advisory_unlock_shared",
    "pg_advisory_xact_lock",
    "pg_advisory_xact_lock_shared",
    // 大对象写入与文件互通
    "lo_creat",
    "lo_create",
    "lo_from_bytea",
    "lo_import",
    "lo_export",
    "lo_unlink",
    "lo_put",
    "lowrite",
    "lo_truncate",
    "lo_truncate64",
    // 跨库访问（dblink 扩展整族；家族含未登记成员，按名覆盖 + 前缀兜底见清单）
    "dblink",
    "dblink_connect",
    "dblink_connect_u",
    "dblink_disconnect",
    "dblink_exec",
    "dblink_open",
    "dblink_close",
    "dblink_fetch",
    "dblink_send_query",
    "dblink_is_busy",
    "dblink_get_result",
    "dblink_get_notify",
    "dblink_error_message",
    "dblink_get_connections",
    "dblink_cancel_query",
    // 触发器与通知
    "pg_notify",
    "pg_trigger_depth",
    "pg_create_trigger",
];

fn main() {
    let text = std::fs::read_to_string(DAT).expect("pg_proc.dat");
    let mut out = String::new();
    out.push_str("//! PostgreSQL 内置函数登记表（生成产物，勿手改；002 任务 2.2）。\n");
    out.push_str("//! 来源：");
    out.push_str(SOURCE_TAG);
    out.push_str("（3442 条）。波动性：i（缺省）→ pure，s → nondeterministic，\n");
    out.push_str("//! v → 人工分拣表（gen_registry_pg.rs 的 SIDE_EFFECTING_VOLATILE）分两类。\n\n");
    out.push_str("use crate::registry::{FunctionCategory, FunctionEntry, Registry};\n\n");
    out.push_str("/// 登记表版本：数据文件与分拣表任一更新时递增。\n");
    out.push_str("pub static REGISTRY: Registry = Registry {\n");
    out.push_str("    version: \"1.0.0\",\n");
    out.push_str("    entries: &[\n");

    let mut count = 0usize;
    let mut side = 0usize;
    // 逐条解析：proname 与可选 provolatile
    let mut lines = text.lines();
    let mut current_name: Option<String> = None;
    let mut current_vol: Option<char> = None;
    for line in lines.by_ref() {
        if let Some(idx) = line.find("proname => '") {
            let rest = &line[idx + "proname => '".len()..];
            let name = rest.split('\'').next().unwrap_or("").to_string();
            current_name = Some(name);
        }
        if let Some(idx) = line.find("provolatile => '") {
            let rest = &line[idx + "provolatile => '".len()..];
            current_vol = rest.chars().next();
        }
        if line.trim_start().starts_with("},") || line.trim_end().ends_with("},") {
            if let Some(name) = current_name.take() {
                let vol = current_vol.take().unwrap_or('i');
                // 官方波动性与「有没有副作用」是两个维度：pg_sleep 官方标 stable
                //（它不改系统表），但它改变服务器行为（会话延时）——人工分拣表对
                // s 与 v 都生效（002 任务 2.3）。
                let category = match vol {
                    'i' => "Pure",
                    _ => {
                        if SIDE_EFFECTING_VOLATILE.contains(&name.as_str()) {
                            side += 1;
                            "SideEffecting"
                        } else if vol == 's' {
                            "Nondeterministic"
                        } else {
                            "Nondeterministic"
                        }
                    }
                };
                let _ = writeln!(
                    out,
                    "    FunctionEntry {{ name: \"{name}\", category: FunctionCategory::{category}, source: \"{SOURCE_TAG}\" }},"
                );
                count += 1;
            }
        }
    }

    out.push_str("    ],\n};\n");
    let path = "crates/liannu/src/dialect/data/registry_pg.rs";
    std::fs::write(path, &out).expect("write registry");
    println!("wrote {path}: {count} entries, {side} side-effecting volatiles");
}
