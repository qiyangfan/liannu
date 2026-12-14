//! PostgreSQL 内置函数登记表（生成产物，勿手改；002 任务 2.2）。
//! 来源：pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51（3442 条）。波动性：i（缺省）→ pure，s → nondeterministic，
//! v → 人工分拣表（gen_registry_pg.rs 的 SIDE_EFFECTING_VOLATILE）分两类。

use crate::registry::{FunctionCategory, FunctionEntry, Registry};

/// 登记表版本：数据文件与分拣表任一更新时递增。
pub static REGISTRY: Registry = Registry {
    version: "1.0.0",
    entries: &[
        FunctionEntry {
            name: "boolin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "boolout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "byteain",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "byteaout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "charin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "charout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namein",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nameout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2vectorin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2vectorout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regprocin",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regprocout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_regproc",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_regprocedure",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tidin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tidout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xidin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xidout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cidin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cidout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidvectorin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidvectorout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "boollt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "boolgt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "booleq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "chareq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nameeq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "texteq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "starts_with",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text_starts_with_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xideq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xidneq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xid8_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cideq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "charne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "charlt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "charle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "chargt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "charge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "char",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nameregexeq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nameregexne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textregexeq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textregexne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textregexeq_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textlen",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textcat",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "boolne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "version",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ddl_command_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ddl_command_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ddl_command_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ddl_command_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "eqsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "neqsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "scalarltsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "scalargtsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "eqjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "neqjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "scalarltjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "scalargtjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "scalarlesel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "scalargesel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "scalarlejoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "scalargejoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "unknownin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "unknownout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_above_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_below_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_overlap",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_above",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_left",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_right",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_below",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "on_pb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "on_ppath",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_center",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "areasel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "areajoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2mod",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4mod",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int24eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int42eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int24lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int42lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int24gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int42gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int24ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int42ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int24le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int42le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int24ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int42ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int24mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int42mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int24div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int42div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int24pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int42pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int24mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int42mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oideq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_same",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_contain",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_left",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_overleft",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_overright",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_right",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_contained",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_contain_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_node_tree_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_node_tree_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_node_tree_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_node_tree_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4um",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4um",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2um",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8um",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_combine",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_center",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_center",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dround",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dtrunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ceiling",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sign",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dsqrt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dcbrt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dpow",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dexp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dlog1",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_distance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nameeqtext",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namelttext",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nameletext",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namegetext",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namegttext",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namenetext",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btnametextcmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "texteqname",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textltname",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textlename",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textgename",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textgtname",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textnename",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bttextnamecmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nameconcatoid",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timeofday",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inter_sl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inter_lb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float48mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float48div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float48pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float48mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float84mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float84div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float84pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float84mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float48eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float48ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float48lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float48le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float48gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float48ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float84eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float84ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float84lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float84le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float84gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float84ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "width_bucket",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "heap_tableam_handler",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bthandler",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashhandler",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gisthandler",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ginhandler",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spghandler",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brinhandler",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_summarize_new_values",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_summarize_range",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_desummarize_range",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "amvalidate",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_indexam_has_property",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_index_has_property",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_index_column_has_property",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_indexam_progress_phasename",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_same",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_contain",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_left",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_overleft",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_overright",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_right",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_contained",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_overlap",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint2cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint2sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint2skipsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint4cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint4sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint4skipsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint8cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint8sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint8skipsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btfloat4cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btfloat4sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btfloat8cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btfloat8sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btoidcmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btoidsortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btoidskipsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btoid8cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btoid8sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btoid8skipsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btoidvectorcmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btcharcmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btcharskipsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btnamecmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btnamesortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bttextcmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bttextsortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btvarstrequalimage",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btarraycmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_distance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_interpt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_ps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_sp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_pb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_bp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_sb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_bs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "close_ps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "close_pb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "close_sb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "on_ps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_distance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_ppath",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_pathp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "on_sb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inter_sb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "name",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchar",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "name",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytea",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytea",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytea",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytea",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashint2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashint2extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashint4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashint4extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashint8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashint8extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashfloat4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashfloat4extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashfloat8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashfloat8extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashoid",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashoidextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashchar",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashcharextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashname",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashnameextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashtext",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashtextextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashvarlena",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashvarlenaextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashbytea",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashbyteaextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashoidvector",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashoidvectorextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_aclitem",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_aclitem_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashmacaddr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashmacaddrextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashinet",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashinetextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_numeric",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_numeric_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashmacaddr8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashmacaddr8extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashdate",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashdateextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashbool",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashboolextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashxid",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashxidextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashxid8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashxid8extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashcid",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashcidextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "num_nulls",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "num_nonnulls",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytea_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytea_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8um",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int84eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int84ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int84lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int84gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int84le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int84ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_array",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_array_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namelt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namele",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namegt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namege",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namene",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchar",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varchar_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varchar",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidvectorne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidvectorlt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidvectorle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidvectoreq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidvectorge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidvectorgt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidlt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "octet_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "get_byte",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "set_byte",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "get_bit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "set_bit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlay",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlay",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_count",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "reverse",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_lp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_sl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_ls",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_cpoly",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_polyc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_distance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_ppoly",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_polyp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_cpoint",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "current_user",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "session_user",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "system_user",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_dims",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_ndims",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_lower",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_upper",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cardinality",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_append",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_append_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_prepend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_prepend_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_cat",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "string_to_array",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "string_to_array",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "string_to_table",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "string_to_table",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_to_string",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_to_string",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_position",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_position",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_positions",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_subscripts",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_subscripts",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_fill",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_fill",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "unnest",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_unnest_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_remove",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_replace",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg_transfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg_combine",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg_serialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg_deserialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg_finalfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg_array_transfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg_array_combine",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg_array_serialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg_array_deserialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg_array_finalfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_agg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "width_bucket",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "trim_array",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_shuffle",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_sample",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_reverse",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_sort",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_sort",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_sort",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_typanalyze",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "arraycontsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "arraycontjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_import",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_import",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_export",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4inc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_mul_flt4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_div_flt4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "flt4_mul_cash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "position",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textlike_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textnlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int48eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int48ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int48lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int48gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int48le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int48ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namelike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namenlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchar",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "current_database",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "current_query",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8_mul_cash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4_mul_cash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2_mul_cash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_mul_int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_div_int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_mul_int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_div_int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_mul_int2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_div_int2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_mul_flt8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_div_flt8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cashlarger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cashsmaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "flt8_mul_cash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_words",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_div_cash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "money",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "money",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "money",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "mod",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "mod",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8mod",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "mod",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gcd",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gcd",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lcm",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lcm",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "char",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_open",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_close",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "loread",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lowrite",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_lseek",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_lseek64",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_creat",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_create",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_tell",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_tell64",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_truncate",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_truncate64",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_from_bytea",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_get",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_get",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_put",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "on_pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "on_sl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "close_pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lo_unlink",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_inter",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "area",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "width",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "height",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_distance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "area",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_intersect",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bound_box",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "diagonal",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_n_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_n_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_n_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_n_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_n_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_vert",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_horiz",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_distance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "slope",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_intersect",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_parallel",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_perp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_vertical",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_horizontal",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timezone",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "aclitemin",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "aclitemout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "aclinsert",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "aclremove",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "aclcontains",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "aclitemeq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "makeaclitem",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "acldefault",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "aclexplode",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchartypmodin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchartypmodout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varcharin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varcharout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varchartypmodin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varchartypmodout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchareq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharlt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchargt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchar_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchar_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharcmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchar_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashbpchar",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashbpcharextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "format_type",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_skipsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_pli",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_mii",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetypmodin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetypmodout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_add_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_sub_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_mul_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_div_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptztypmodin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptztypmodout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timezone",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timezone",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "intervaltypmodin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "intervaltypmodout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_um",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_part",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_part",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "justify_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "justify_hours",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "justify_days",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "age",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "mxid_age",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_pl_interval",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_add",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_add",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_mi_interval",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_subtract",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_subtract",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "age",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "obj_description",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "col_description",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "shobj_description",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_trunc",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_trunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_trunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8inc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8dec",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8inc_any",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8dec_any",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "texticregexeq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "texticregexeq_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "texticregexne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nameicregexeq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nameicregexne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "datetime_pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_part",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int84pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int84mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int84mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int84div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int48pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int48mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int48mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int48div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int82pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int82mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int82mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int82div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int28pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int28mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int28mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int28div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "suppress_redundant_updates_trigger",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tideq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "currtid2",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tidne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tidgt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tidlt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tidge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tidle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bttidcmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tidlarger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tidsmaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tid_block",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tid_offset",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashtid",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashtidextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timedate_pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "datetimetz_pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetzdate_pl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "now",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "transaction_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "statement_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "clock_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "positionsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "positionjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "contsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "contjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptypmodin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptypmodout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xideqint4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xidneqint4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dlog10",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "log10",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ln",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "trunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cbrt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pow",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "obj_description",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidvectortypes",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetztypmodin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetztypmodout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "character_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "character_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "char_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "octet_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "octet_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "char_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_part",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_part",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "age",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isfinite",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isfinite",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isfinite",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "factorial",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "name",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varchar",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "current_schema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "current_schemas",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlay",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlay",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isvertical",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ishorizontal",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isparallel",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isperp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isvertical",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ishorizontal",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isparallel",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isperp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isvertical",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ishorizontal",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_add",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_sub",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_contain_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_contain_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pt_contained_poly",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isclosed",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isopen",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_npoints",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pclose",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "popen",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_add",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_add_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_sub_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_mul_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_div_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_add",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_sub",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_npoints",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "polygon",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "polygon",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_same",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_contain",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_left",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_overleft",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_overright",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_right",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_contained",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_overlap",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_below",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_above",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "area",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "diameter",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "radius",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_distance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_center",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "polygon",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dist_pc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_contain_pt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pt_contained_circle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "close_ls",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "close_lseg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_interpt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_intersect",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_parallel",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_perp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_vertical",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_horizontal",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "center",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "center",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "polygon",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "npoints",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "npoints",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bittypmodin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bittypmodout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "like",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "notlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "like",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "notlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nextval",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "currval",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "setval",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "setval",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_sequence_parameters",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_sequence_last_value",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_sequence_data",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_nextoid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stop_making_pinned_objects",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbit_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbit_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbittypmodin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbittypmodout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "biteq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitgt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitlt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitcmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "random",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "random_normal",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "random",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "random",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "random",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "random",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "random",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "random",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "setseed",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "asin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "acos",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "atan",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "atan2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cos",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tan",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cot",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "asind",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "acosd",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "atand",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "atan2d",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sind",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cosd",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tand",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cotd",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "degrees",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "radians",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sinh",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cosh",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tanh",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "asinh",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "acosh",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "atanh",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "erf",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "erfc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gamma",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lgamma",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ascii",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "chr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "repeat",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "similar_escape",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "similar_to_escape",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "similar_to_escape",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "mul_d_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharnlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "texticlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "texticlike_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "texticnlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nameiclike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nameicnlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "like_escape",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharicregexeq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharicregexne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharregexeq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharregexne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchariclike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharicnlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "strpos",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "initcap",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "casefold",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lpad",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "rpad",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "translate",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lpad",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "rpad",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btrim",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btrim",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_match",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_match",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_matches",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_matches",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_count",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_count",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_count",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_instr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_instr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_instr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_instr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_instr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_instr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_like",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_like",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_substr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_substr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_substr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_substr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_substr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "split_part",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_split_to_table",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_split_to_table",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_split_to_array",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexp_split_to_array",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_bin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_bin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_oct",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_oct",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_hex",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_hex",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "getdatabaseencoding",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_client_encoding",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "convert_from",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "convert_to",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "convert",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_char_to_encoding",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_encoding_to_char",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_encoding_max_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidgt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_ruledef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_viewdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_viewdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_userbyid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_indexdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_statisticsobjdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_statisticsobjdef_columns",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_statisticsobjdef_expressions",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_partkeydef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_partition_constraintdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_triggerdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_constraintdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_expr",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_serial_sequence",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_functiondef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_function_arguments",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_function_identity_arguments",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_function_result",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_function_arg_default",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_function_sqlbody",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_keywords",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_catalog_foreign_keys",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_options_to_table",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_typeof",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_basetype",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_collation_for",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_relation_is_updatable",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_column_is_updatable",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_replica_identity_index",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "unique_key_recheck",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_check_ins",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_check_upd",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_cascade_del",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_cascade_upd",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_restrict_del",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_restrict_upd",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_setnull_del",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_setnull_upd",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_setdefault_del",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_setdefault_upd",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_noaction_del",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "RI_FKey_noaction_upd",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbiteq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbitne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbitge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbitgt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbitle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbitlt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbitcmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitand",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitxor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitnot",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitshiftleft",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitshiftright",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bitcat",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "octet_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbit_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "position",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlay",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlay",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "get_bit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "set_bit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_count",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "trunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_not",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_and",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_or",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "trunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_not",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_and",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_or",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_set7bit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cidr_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cidr_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_sub",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_subeq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_sup",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_supeq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_subset_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_overlap",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "abbrev",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "abbrev",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "set_masklen",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "set_masklen",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "family",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "network",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "netmask",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "masklen",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "broadcast",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "host",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hostmask",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cidr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_client_addr",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_client_port",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_server_addr",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_server_port",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inetnot",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inetand",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inetor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inetpl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8pl_inet",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inetmi_int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inetmi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_same_family",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_merge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_gist_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_gist_union",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_gist_compress",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_gist_fetch",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_gist_penalty",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_gist_picksplit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_gist_same",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_spg_config",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_spg_choose",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_spg_picksplit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_spg_inner_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_spg_leaf_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "networksel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "networkjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_mi_time",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "boolle",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "boolge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btboolcmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btboolskipsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_hash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_hash_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_hash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_hash_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_hash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_hash_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numerictypmodin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numerictypmodout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sign",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "trunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "trunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ceiling",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_add",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_sub",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_mul",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "mod",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_mod",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gcd",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lcm",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_sqrt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_exp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ln",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_ln",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_log",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pow",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_power",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "scale",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min_scale",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "trim_scale",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "log10",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "div",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_div_trunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "width_bucket",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_pl_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_mi_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_pl_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_mi_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_inc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_uminus",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bool",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_number",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_date",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "quote_ident",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "quote_literal",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "quote_literal",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "quote_nullable",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "quote_nullable",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "concat_ws",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "left",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "right",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "reverse",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "format",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "format",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "iclikesel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "icnlikesel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "iclikejoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "icnlikejoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexeqsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "likesel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "icregexeqsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexnesel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nlikesel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "icregexnesel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexeqjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "likejoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "icregexeqjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regexnejoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nlikejoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "icregexnejoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "prefixsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "prefixjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_var_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_var_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_stddev_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_stddev_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_combine",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_avg_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_avg_combine",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_avg_serialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_avg_deserialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_serialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_deserialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_accum_inv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_poly_combine",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_poly_serialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_poly_deserialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8_avg_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2_accum_inv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4_accum_inv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8_accum_inv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8_avg_accum_inv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8_avg_combine",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8_avg_serialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8_avg_deserialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4_avg_combine",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_var_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_var_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_stddev_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_stddev_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2_sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4_sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8_sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_poly_sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_poly_avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_poly_var_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_poly_var_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_poly_stddev_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_poly_stddev_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_avg_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_avg_combine",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_avg_accum_inv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_avg_serialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_avg_deserialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2_avg_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4_avg_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2_avg_accum_inv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4_avg_accum_inv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8_avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2int4_sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8inc_float8_float8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_regr_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_regr_combine",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_regr_sxx",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_regr_syy",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_regr_sxy",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_regr_avgx",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_regr_avgy",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_regr_r2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_regr_slope",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_regr_intercept",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_covar_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_covar_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8_corr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "string_agg_transfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "string_agg_combine",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "string_agg_serialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "string_agg_deserialize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "string_agg_finalfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "string_agg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytea_string_agg_transfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytea_string_agg_finalfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "string_agg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_ascii",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_ascii",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_ascii",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_pl_time",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int28eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int28ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int28lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int28gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int28le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int28ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int82eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int82ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int82lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int82gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int82le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int82ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2and",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2or",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2xor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2not",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2shl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2shr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4and",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4or",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4xor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4not",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4shl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4shr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8and",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8or",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8xor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8not",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8shl",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8shr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8up",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2up",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4up",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4up",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8up",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_uplus",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_table_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_table_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_table_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_table_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_table_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_table_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_sequence_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_sequence_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_sequence_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_sequence_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_sequence_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_sequence_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_any_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_any_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_any_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_any_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_any_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_any_column_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_largeobject_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_largeobject_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_largeobject_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ndistinct_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ndistinct_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ndistinct_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ndistinct_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_dependencies_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_dependencies_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_dependencies_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_dependencies_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_mcv_list_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_mcv_list_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_mcv_list_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_mcv_list_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_mcv_list_items",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_numscans",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_lastscan",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_stat_reset_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_tuples_returned",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_tuples_fetched",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_tuples_inserted",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_tuples_updated",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_tuples_deleted",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_tuples_hot_updated",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_tuples_newpage_updated",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_live_tuples",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_dead_tuples",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_mod_since_analyze",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_ins_since_vacuum",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_blocks_fetched",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_blocks_hit",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_last_vacuum_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_last_autovacuum_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_last_analyze_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_last_autoanalyze_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_vacuum_count",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_autovacuum_count",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_analyze_count",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_autoanalyze_count",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_total_vacuum_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_total_autovacuum_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_total_analyze_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_total_autoanalyze_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_autovacuum_scores",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_idset",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_activity",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_wait_events",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_progress_info",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_wal_senders",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_wal_receiver",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_recovery",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_replication_slot",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_have_stats",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_subscription_stats",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_subscription",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_backend_pid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_pid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_dbid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_subxact",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_userid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_activity",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_wait_event_type",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_wait_event",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_activity_start",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_xact_start",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_start",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_client_addr",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_client_port",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_numbackends",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_xact_commit",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_xact_rollback",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_blocks_fetched",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_blocks_hit",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_tuples_returned",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_tuples_fetched",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_tuples_inserted",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_tuples_updated",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_tuples_deleted",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_conflict_tablespace",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_conflict_lock",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_conflict_snapshot",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_conflict_logicalslot",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_conflict_bufferpin",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_conflict_startup_deadlock",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_conflict_all",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_deadlocks",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_checksum_failures",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_checksum_last_failure",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_stat_reset_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_temp_files",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_temp_bytes",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_blk_read_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_blk_write_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_session_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_active_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_idle_in_transaction_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_sessions",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_sessions_abandoned",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_sessions_fatal",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_sessions_killed",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_parallel_workers_to_launch",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_db_parallel_workers_launched",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_archiver",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_checkpointer_num_timed",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_checkpointer_num_requested",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_checkpointer_num_performed",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_checkpointer_restartpoints_timed",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_checkpointer_restartpoints_requested",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_checkpointer_restartpoints_performed",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_checkpointer_buffers_written",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_checkpointer_slru_written",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_checkpointer_stat_reset_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_bgwriter_buf_written_clean",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_bgwriter_maxwritten_clean",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_bgwriter_stat_reset_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_checkpointer_write_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_checkpointer_sync_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_buf_alloc",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_io",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_lock",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_io",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_kind_info",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_wal",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_wal",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_backend_lock",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_recovery_prefetch",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_slru",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_function_calls",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_function_total_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_function_self_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_function_stat_reset_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_numscans",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_tuples_returned",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_tuples_fetched",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_tuples_inserted",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_tuples_updated",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_tuples_deleted",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_tuples_hot_updated",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_tuples_newpage_updated",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_blocks_fetched",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_blocks_hit",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_function_calls",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_function_total_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_function_self_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_snapshot_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_clear_snapshot",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_force_next_flush",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_reset",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_reset_shared",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_reset_single_table_counters",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_reset_single_index_counters",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_idx_numscans",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_idx_tuples_returned",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_idx_tuples_fetched",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_idx_blocks_fetched",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_idx_blocks_hit",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_idx_lastscan",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_idx_stat_reset_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_idx_numscans",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_idx_tuples_returned",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_idx_tuples_fetched",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_idx_blocks_fetched",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_get_xact_idx_blocks_hit",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_reset_single_function_counters",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_reset_backend_stats",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_reset_slru",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_reset_replication_slot",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_reset_subscription_stats",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_trigger_depth",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_tablespace_location",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "encode",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "decode",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "byteaeq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytealt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "byteale",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "byteagt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "byteage",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "byteane",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "byteacmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytea_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidlarger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidsmaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textanycat",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anytextcat",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytealike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "byteanlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "like",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "notlike",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "like_escape",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "byteacat",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "position",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btrim",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_trunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_bin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_bin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_part",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_pl_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_mi_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timezone",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timezone",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timezone",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_hash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_hash_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_hash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_hash_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "overlaps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_skipsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "in_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isfinite",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "age",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "age",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timezone",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timezone",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timezone",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_pl_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_mi_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "current_setting",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "current_setting",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "set_config",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_show_all_settings",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_settings_get_flags",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_show_all_file_settings",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_hba_file_rules",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ident_file_mappings",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lock_status",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_blocking_pids",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_safe_snapshot_blocking_pids",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_isolation_test_session_is_blocked",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_prepared_xact",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_multixact_members",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_multixact_stats",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_xact_commit_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_xact_commit_timestamp_origin",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_last_committed_xact",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_describe_object",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_acl",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_identify_object",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_identify_object_as_address",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_object_address",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_table_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_type_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_function_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_operator_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_opclass_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_opfamily_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_conversion_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_statistics_obj_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ts_parser_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ts_dict_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ts_template_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ts_config_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_collation_is_visible",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_my_temp_schema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_is_other_temp_schema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_cancel_backend",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_terminate_backend",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_backup_start",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_backup_stop",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_promote",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_switch_wal",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_log_standby_snapshot",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_create_restore_point",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_current_wal_lsn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_current_wal_insert_lsn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_current_wal_flush_lsn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_walfile_name_offset",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_walfile_name",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_split_walfile_name",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_wal_lsn_diff",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_export_snapshot",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_is_in_recovery",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_last_wal_receive_lsn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_last_wal_replay_lsn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_last_xact_replay_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_wal_replay_pause",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_wal_replay_resume",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_is_wal_replay_paused",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_wal_replay_pause_state",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_wal_resource_managers",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_loaded_modules",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_reload_conf",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_rotate_logfile",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_current_logfile",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_current_logfile",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_file",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_stat_file",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_read_file",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_read_file",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_read_file",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_read_file",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_read_binary_file",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_read_binary_file",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_read_binary_file",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_read_binary_file",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ls_dir",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ls_dir",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_sleep",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_sleep_for",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_sleep_until",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_jit_available",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "count",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "count",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8inc_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "var_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "variance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "variance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "variance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "variance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "variance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "variance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "stddev",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regr_count",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regr_sxx",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regr_syy",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regr_sxy",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regr_avgx",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regr_avgy",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regr_r2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regr_slope",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regr_intercept",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "covar_pop",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "covar_samp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "corr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text_pattern_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text_pattern_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text_pattern_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text_pattern_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bttext_pattern_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bttext_pattern_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchar_pattern_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchar_pattern_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchar_pattern_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpchar_pattern_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btbpchar_pattern_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btbpchar_pattern_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint48cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint84cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint24cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint42cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint28cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btint82cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btfloat48cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btfloat84cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regprocedurein",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regprocedureout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regoperin",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regoperout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_regoper",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_regoperator",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regoperatorin",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regoperatorout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regclassin",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regclassout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_regclass",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regcollationin",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regcollationout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_regcollation",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regtypein",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regtypeout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_regtype",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_regtypemod",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regclass",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regrolein",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regroleout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_regrole",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regnamespacein",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regnamespaceout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_regnamespace",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regdatabasein",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regdatabaseout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_regdatabase",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_input_is_valid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_input_error_info",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "parse_ident",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "fmgr_internal_validator",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "fmgr_c_validator",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "fmgr_sql_validator",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_database_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_database_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_database_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_database_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_database_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_database_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_function_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_function_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_function_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_function_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_function_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_function_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_language_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_language_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_language_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_language_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_language_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_language_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_schema_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_schema_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_schema_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_schema_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_schema_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_schema_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_tablespace_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_tablespace_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_tablespace_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_tablespace_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_tablespace_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_tablespace_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_foreign_data_wrapper_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_foreign_data_wrapper_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_foreign_data_wrapper_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_foreign_data_wrapper_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_foreign_data_wrapper_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_foreign_data_wrapper_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_server_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_server_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_server_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_server_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_server_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_server_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_type_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_type_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_type_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_type_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_type_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_type_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_parameter_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_parameter_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "has_parameter_privilege",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_has_role",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_has_role",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_has_role",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_has_role",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_has_role",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_has_role",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_column_size",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_column_compression",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_column_toast_chunk_id",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_tablespace_size",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_tablespace_size",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_database_size",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_database_size",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_relation_size",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_relation_size",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_total_relation_size",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_size_pretty",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_size_pretty",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_size_bytes",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_table_size",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_indexes_size",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_relation_filenode",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_filenode_relation",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_relation_filepath",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "postgresql_fdw_validator",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cstring_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cstring_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "any_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "any_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anyarray_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anyarray_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "void_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "void_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "trigger_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "trigger_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "event_trigger_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "event_trigger_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "language_handler_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "language_handler_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "internal_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "internal_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anyelement_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anyelement_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "shell_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "shell_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "domain_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "domain_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anynonarray_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anynonarray_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "fdw_handler_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "fdw_handler_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "index_am_handler_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "index_am_handler_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsm_handler_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsm_handler_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "table_am_handler_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "table_am_handler_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatible_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatible_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatiblearray_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatiblearray_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatiblearray_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatiblearray_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatiblenonarray_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatiblenonarray_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatiblerange_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatiblerange_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatiblemultirange_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anycompatiblemultirange_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bernoulli",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "system",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "crc32",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "crc32c",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sha224",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sha256",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sha384",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sha512",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_lt_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_le_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_eq_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_gt_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_ge_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_ne_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_cmp_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_lt_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_le_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_eq_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_gt_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_ge_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_ne_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_cmp_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_lt_date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_le_date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_eq_date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_gt_date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_ge_date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_ne_date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_cmp_date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_lt_date",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_le_date",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_eq_date",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_gt_date",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_ge_date",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_ne_date",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_cmp_date",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_lt_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_le_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_eq_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_gt_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_ge_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_ne_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_cmp_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_lt_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_le_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_eq_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_gt_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_ge_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_ne_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_cmp_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2vectorrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int2vectorsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bytearecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "byteasend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textrecv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "textsend",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "unknownrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "unknownsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidvectorrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oidvectorsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namerecv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "namesend",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float4send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "float8send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "point_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharrecv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bpcharsend",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varcharrecv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varcharsend",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "charrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "charsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "boolrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "boolsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tidrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tidsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xidrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xidsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cidrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cidsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regprocrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regprocsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regprocedurerecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regproceduresend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regoperrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regopersend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regoperatorrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regoperatorsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regclassrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regclasssend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regcollationrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regcollationsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regtyperecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regtypesend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regrolerecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regrolesend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regnamespacerecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regnamespacesend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regdatabaserecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regdatabasesend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbit_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "varbit_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "date_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "time_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timetz_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamp_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "timestamptz_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lseg_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "path_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "line_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cash_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "inet_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cidr_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cidr_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cstring_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cstring_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anyarray_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anyarray_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "void_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "void_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "macaddr8_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_ruledef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_viewdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_viewdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_viewdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_indexdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_constraintdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_role_ddl",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_tablespace_ddl",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_tablespace_ddl",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_database_ddl",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_expr",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_prepared_statement",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_cursor",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_timezone_abbrevs_zone",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_timezone_abbrevs_abbrevs",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_timezone_names",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_triggerdef",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_listening_channels",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_notify",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_notification_queue_usage",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_shmem_allocations",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_numa_available",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_shmem_allocations_numa",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_dsm_registry_allocations",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_backend_memory_contexts",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_log_backend_memory_contexts",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series_int4_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series_int8_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series_numeric_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "generate_series_timestamp_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "booland_statefunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "boolor_statefunc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bool_accum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bool_accum_inv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bool_alltrue",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bool_anytrue",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bool_and",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bool_or",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "every",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_and",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_or",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_xor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_and",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_or",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_xor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_and",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_or",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_xor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_and",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_or",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bit_xor",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_pl_date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_pl_timetz",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_pl_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "interval_pl_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "integer_pl_date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_tablespace_databases",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "bool",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lastval",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_postmaster_start_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_conf_load_time",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_below",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_overbelow",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_overabove",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "box_above",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_below",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_overbelow",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_overabove",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "poly_above",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_overbelow",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "circle_overabove",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_box_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_box_penalty",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_box_picksplit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_box_union",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_box_same",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_box_distance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_poly_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_poly_compress",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_circle_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_circle_compress",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_point_compress",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_point_fetch",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_point_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_point_distance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_circle_distance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_poly_distance",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_point_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ginarrayextract",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ginqueryarrayextract",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ginarrayconsistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ginarraytriconsistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ginarrayextract",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "arrayoverlap",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "arraycontains",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "arraycontained",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_opcinfo",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_add_value",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_union",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_opcinfo",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_add_value",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_union",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_options",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_int2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_int4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_int8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_float4",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_float8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_numeric",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_oid",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_tid",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_uuid",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_time",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_timetz",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_pg_lsn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_macaddr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_macaddr8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_inet",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_distance_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_inclusion_opcinfo",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_inclusion_add_value",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_inclusion_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_inclusion_union",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_bloom_opcinfo",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_bloom_add_value",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_bloom_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_bloom_union",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_bloom_options",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_lock",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_xact_lock",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_lock_shared",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_xact_lock_shared",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_try_advisory_lock",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_try_advisory_xact_lock",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_try_advisory_lock_shared",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_try_advisory_xact_lock_shared",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_unlock",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_unlock_shared",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_lock",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_xact_lock",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_lock_shared",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_xact_lock_shared",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_try_advisory_lock",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_try_advisory_xact_lock",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_try_advisory_lock_shared",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_try_advisory_xact_lock_shared",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_unlock",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_unlock_shared",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_advisory_unlock_all",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xml_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xml_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xmlcomment",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xml",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xmlvalidate",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xml_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xml_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xmlconcat2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xmlagg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xmltext",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "table_to_xml",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "query_to_xml",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cursor_to_xml",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "table_to_xmlschema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "query_to_xmlschema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cursor_to_xmlschema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "table_to_xml_and_xmlschema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "query_to_xml_and_xmlschema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "schema_to_xml",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "schema_to_xmlschema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "schema_to_xml_and_xmlschema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "database_to_xml",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "database_to_xmlschema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "database_to_xml_and_xmlschema",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xpath",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xpath",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xmlexists",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xpath_exists",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xpath_exists",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xml_is_well_formed",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xml_is_well_formed_document",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "xml_is_well_formed_content",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_to_json",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_to_json",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "row_to_json",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "row_to_json",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_agg_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_agg_strict_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_agg_finalfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_agg",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_agg_strict",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_agg_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_agg_strict_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_agg_unique_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_agg_unique_strict_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_agg_finalfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_agg",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_agg_strict",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_agg_unique",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_agg_unique_strict",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_build_array",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_build_array",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_build_object",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_build_object",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_json",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_strip_nulls",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_field",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_field_text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_array_element",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_array_element_text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_extract_path",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_extract_path_text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_array_elements",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_array_elements_text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_array_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_object_keys",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_each",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_each_text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_populate_record",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_populate_recordset",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_to_record",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_to_recordset",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_typeof",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_skipsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_hash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_hash_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gen_random_uuid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuidv4",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuidv7",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuidv7",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_extract_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uuid_extract_version",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_mi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_hash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_hash_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_pli",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numeric_pl_pg_lsn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_lsn_mii",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anyenum_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anyenum_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashenum",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashenumextended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_first",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_last",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_range",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_range",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "enum_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvectorin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvectorrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvectorout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvectorsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsqueryin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsqueryrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsqueryout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquerysend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsvectorin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsvectorout",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvector_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvector_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvector_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvector_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvector_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvector_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvector_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "strip",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "setweight",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "setweight",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvector_concat",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_delete",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_delete",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "unnest",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvector_to_array",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_to_tsvector",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_filter",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_match_vq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_match_qv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_match_tt",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_match_tq",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsvector_compress",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsvector_decompress",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsvector_picksplit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsvector_union",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsvector_same",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsvector_penalty",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsvector_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsvector_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsvector_options",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_extract_tsvector",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_extract_tsquery",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_tsquery_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_tsquery_triconsistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_cmp_tslexeme",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_cmp_prefix",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_extract_tsvector",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_extract_tsquery",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_tsquery_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_extract_tsquery",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_tsquery_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_clean_pending_list",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_and",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_or",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_phrase",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_phrase",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsquery_not",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsq_mcontains",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsq_mcontained",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numnode",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "querytree",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_rewrite",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_rewrite",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsquery_compress",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsquery_picksplit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsquery_union",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsquery_same",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsquery_penalty",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsquery_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gtsquery_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsmatchsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsmatchjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_typanalyze",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_stat",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_stat",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_rank",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_rank",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_rank",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_rank",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_rank_cd",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_rank_cd",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_rank_cd",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_rank_cd",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_token_type",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_token_type",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_parse",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_parse",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "prsd_start",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "prsd_nexttoken",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "prsd_end",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "prsd_headline",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "prsd_lextype",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_lexize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_debug",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_debug",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dsimple_init",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dsimple_lexize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dsynonym_init",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dsynonym_lexize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dispell_init",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dispell_lexize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "thesaurus_init",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "thesaurus_lexize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ts_headline",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_tsvector",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_tsquery",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "plainto_tsquery",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "phraseto_tsquery",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "websearch_to_tsquery",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_tsvector",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_tsquery",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "plainto_tsquery",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "phraseto_tsquery",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "websearch_to_tsquery",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_tsvector",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_to_tsvector",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_tsvector",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_to_tsvector",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_tsvector",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_to_tsvector",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_tsvector",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "json_to_tsvector",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvector_update_trigger",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsvector_update_trigger_column",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "get_current_ts_config",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regconfigin",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regconfigout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regconfigrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regconfigsend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regdictionaryin",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regdictionaryout",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regdictionaryrecv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "regdictionarysend",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "to_jsonb",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_agg_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_agg_strict_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_agg_finalfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_agg",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_agg_strict",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_agg_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_agg_strict_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_agg_unique_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_agg_unique_strict_transfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_agg_finalfn",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_agg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_agg_strict",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_agg_unique",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_agg_unique_strict",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_build_array",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_build_array",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_build_object",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_build_object",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_strip_nulls",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_field",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_field_text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_array_element",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_array_element_text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_extract_path",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_extract_path_text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_array_elements",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_array_elements_text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_array_length",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_object_keys",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_each",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_each_text",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_populate_record",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_populate_record_valid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_populate_recordset",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_to_record",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_to_recordset",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_typeof",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_hash",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_hash_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_contains",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_exists",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_exists_any",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_exists_all",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_contained",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_compare_jsonb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_extract_jsonb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_extract_jsonb_query",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_consistent_jsonb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_triconsistent_jsonb",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_extract_jsonb_path",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_extract_jsonb_query_path",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_consistent_jsonb_path",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gin_triconsistent_jsonb_path",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_concat",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_delete",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_delete",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_delete",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_delete_path",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_set_lax",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_set",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_pretty",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_insert",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonpath_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonpath_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonpath_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonpath_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_exists",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_query",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_query_array",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_query_first",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_match",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_exists_tz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_query_tz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_query_array_tz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_query_first_tz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_match_tz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_exists_opr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_path_match_opr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_snapshot_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_snapshot_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_snapshot_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_snapshot_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_current",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_current_if_assigned",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_current_snapshot",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_snapshot_xmin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_snapshot_xmax",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_snapshot_xip",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_visible_in_snapshot",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "txid_status",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_snapshot_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_snapshot_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_snapshot_recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_snapshot_send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_current_snapshot",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_snapshot_xmin",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_snapshot_xmax",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_snapshot_xip",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_visible_in_snapshot",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_current_xact_id",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_current_xact_id_if_assigned",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_xact_status",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btrecordcmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_record",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_record_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_image_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_image_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_image_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_image_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_image_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "record_image_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btrecordimagecmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "btequalimage",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_available_extensions",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_available_extension_versions",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_extension_update_paths",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_extension_config_dump",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "row_number",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "window_row_number_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "window_rank_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dense_rank",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "window_dense_rank_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percent_rank",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "window_percent_rank_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cume_dist",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "window_cume_dist_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ntile",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "window_ntile_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lag",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lag",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lag",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lead",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lead",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lead",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "first_value",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "last_value",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nth_value",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anyrange_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anyrange_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isempty",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lower_inc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "upper_inc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lower_inf",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "upper_inf",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_overlaps",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_contains_elem",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_contains",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "elem_contained_by_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_contained_by",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_adjacent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_before",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_after",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_overleft",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_overright",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_union",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_contains_elem_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "elem_contained_by_range_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_merge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_merge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_intersect",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_minus",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_minus_multi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_sortsupport",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_gist_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_gist_union",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_gist_penalty",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_gist_picksplit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_gist_same",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_gist_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_gist_compress",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_range_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_typanalyze",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "rangesel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_intersect_agg_transfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_intersect_agg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4range_canonical",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8range_canonical",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "daterange_canonical",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4range_subdiff",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8range_subdiff",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numrange_subdiff",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "daterange_subdiff",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsrange_subdiff",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tstzrange_subdiff",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numrange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "numrange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsrange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsrange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tstzrange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tstzrange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "daterange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "daterange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anymultirange_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "anymultirange_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_in",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "isempty",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lower_inc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "upper_inc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "lower_inf",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "upper_inf",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_typanalyze",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirangesel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_overlaps_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_overlaps_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_overlaps_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_contains_elem",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_contains_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_contains_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "elem_contained_by_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_contained_by_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_contains_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_contained_by_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_contained_by_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_adjacent_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_adjacent_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_adjacent_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_before_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_before_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_before_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_after_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_after_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_after_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_overleft_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_overleft_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_overleft_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_overright_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_overright_range",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_overright_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_union",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_minus",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_minus_multi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_intersect",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_cmp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hash_multirange_extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int4multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nummultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nummultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "nummultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsmultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsmultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tsmultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tstzmultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tstzmultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "tstzmultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "datemultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "datemultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "datemultirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "int8multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_agg_transfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_agg_finalfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_agg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_agg_transfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_agg_finalfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_agg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "multirange_intersect_agg_transfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "range_intersect_agg",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "unnest",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "make_date",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "make_time",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "make_timestamp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "make_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "make_timestamptz",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "make_interval",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_quad_config",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_quad_choose",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_quad_picksplit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_quad_inner_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_quad_leaf_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_kd_config",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_kd_choose",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_kd_picksplit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_kd_inner_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_text_config",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_text_choose",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_text_picksplit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_text_inner_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_text_leaf_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_range_quad_config",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_range_quad_choose",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_range_quad_picksplit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_range_quad_inner_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_range_quad_leaf_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_box_quad_config",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_box_quad_choose",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_box_quad_picksplit",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_box_quad_inner_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_box_quad_leaf_consistent",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_bbox_quad_config",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "spg_poly_quad_compress",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_create_physical_replication_slot",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_copy_physical_replication_slot",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_copy_physical_replication_slot",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_drop_replication_slot",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_replication_slots",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_create_logical_replication_slot",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_copy_logical_replication_slot",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_copy_logical_replication_slot",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_copy_logical_replication_slot",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_logical_slot_get_changes",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_logical_slot_get_binary_changes",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_logical_slot_peek_changes",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_logical_slot_peek_binary_changes",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_slot_advance",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_logical_emit_message",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_logical_emit_message",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_sync_replication_slots",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_event_trigger_dropped_objects",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_event_trigger_table_rewrite_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_event_trigger_table_rewrite_reason",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_event_trigger_ddl_commands",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ordered_set_transition",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "ordered_set_transition_multi",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_disc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_disc_final",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_cont",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_cont_float8_final",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_cont",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_cont_interval_final",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_disc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_disc_multi_final",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_cont",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_cont_float8_multi_final",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_cont",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percentile_cont_interval_multi_final",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "mode",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "mode_final",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "rank_final",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percent_rank",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "percent_rank_final",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cume_dist",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "cume_dist_final",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dense_rank",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "dense_rank_final",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_pg_type_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_array_pg_type_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_multirange_pg_type_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_multirange_array_pg_type_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_heap_pg_class_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_index_pg_class_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_toast_pg_class_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_toast_chunk_id_typoid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_pg_enum_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_pg_authid_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_create_empty_extension",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_record_init_privs",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_missing_value",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_heap_relfilenode",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_index_relfilenode",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_toast_relfilenode",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_pg_tablespace_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_check_logical_slot_pending_wal",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_add_sub_rel_state",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_replorigin_advance",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_create_conflict_detection_slot",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_attribute_versions",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "binary_upgrade_set_next_pg_subscription_oid",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "koi8r_to_win1251",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "win1251_to_koi8r",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "koi8r_to_win866",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "win866_to_koi8r",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "win866_to_win1251",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "win1251_to_win866",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "iso_to_koi8r",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "koi8r_to_iso",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "iso_to_win1251",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "win1251_to_iso",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "iso_to_win866",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "win866_to_iso",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "euc_jp_to_sjis",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sjis_to_euc_jp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "euc_tw_to_big5",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "big5_to_euc_tw",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "latin2_to_win1250",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "win1250_to_latin2",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "big5_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_big5",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_koi8r",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "koi8r_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_koi8u",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "koi8u_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_win",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "win_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "euc_cn_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_euc_cn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "euc_jp_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_euc_jp",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "euc_kr_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_euc_kr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "euc_tw_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_euc_tw",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gb18030_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_gb18030",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gbk_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_gbk",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_iso8859",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "iso8859_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "iso8859_1_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_iso8859_1",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "johab_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_johab",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "sjis_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_sjis",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "uhc_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_uhc",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "euc_jis_2004_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_euc_jis_2004",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "shift_jis_2004_to_utf8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "utf8_to_shift_jis_2004",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "euc_jis_2004_to_shift_jis_2004",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "shift_jis_2004_to_euc_jis_2004",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "matchingsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "matchingjoinsel",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_origin_create",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_origin_drop",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_origin_oid",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_origin_session_setup",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_origin_session_reset",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_origin_session_is_setup",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_origin_session_progress",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_origin_xact_setup",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_origin_xact_reset",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_origin_advance",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_replication_origin_progress",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_show_replication_origin_status",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_publication_tables",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_publication_tables",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_publication_sequences",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_relation_is_publishable",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "row_security_active",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "row_security_active",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_config",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_control_system",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_control_checkpoint",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_control_recovery",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_control_init",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_subscript_handler",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "array_subscript_handler_support",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "raw_array_subscript_handler",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "jsonb_subscript_handler",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_disable_data_checksums",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_enable_data_checksums",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_import_system_collations",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_collation_actual_version",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_database_collation_actual_version",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ls_logdir",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ls_waldir",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ls_summariesdir",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ls_archive_statusdir",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ls_tmpdir",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ls_tmpdir",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ls_logicalsnapdir",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ls_logicalmapdir",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_ls_replslotdir",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "satisfies_hash_partition",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_partition_tree",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_partition_ancestors",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_partition_root",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "unicode_version",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "icu_unicode_version",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "unicode_assigned",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "normalize",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "is_normalized",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "unistr",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_bloom_summary_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_bloom_summary_out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_bloom_summary_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_bloom_summary_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_summary_in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_summary_out",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_summary_recv",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "brin_minmax_multi_summary_send",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "any_value",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "any_value_transfn",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "error_on_null",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_available_wal_summaries",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_wal_summary_contents",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_wal_summarizer_state",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_restore_relation_stats",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_clear_relation_stats",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_restore_attribute_stats",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_clear_attribute_stats",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "gist_translate_cmptype_common",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_restore_extended_stats",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_clear_extended_stats",
            category: FunctionCategory::SideEffecting,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "pg_get_aios",
            category: FunctionCategory::Nondeterministic,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8in",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8out",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8recv",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8send",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8eq",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8ne",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8lt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8le",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8gt",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8ge",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8larger",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "oid8smaller",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashoid8",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
        FunctionEntry {
            name: "hashoid8extended",
            category: FunctionCategory::Pure,
            source: "pg_proc.dat@ea39d58e4b8242ec5da211364b20ffd3d4000a51",
        },
    ],
};
