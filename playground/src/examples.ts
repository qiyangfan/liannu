// 生成物：scripts/gen-examples.mjs 从一致性语料生成（012 任务 2.3）。
// 生成时间 2026-12-15；手工编辑会被守卫测试拦下。来源 id 必须在 corpus 内。
import type { Example } from './types.ts';

export const EXAMPLES: Example[] = [
  {
    "id": "adv_002",
    "dialect": "mysql",
    "sql": "SELECT * FROM /*! sys_user */",
    "policy": {
      "use_dialect_defaults": true
    }
  },
  {
    "id": "adv_000",
    "dialect": "mysql",
    "sql": "SELECT /*! SLEEP(5) */ AS x",
    "policy": {
      "use_dialect_defaults": true
    }
  },
  {
    "id": "adv_057",
    "dialect": "postgres",
    "sql": "SELECT 1 UNION SELECT * INTO tmp FROM t",
    "policy": {
      "use_dialect_defaults": false,
      "reserved_table_prefixes": [
        "sys_",
        "chat_",
        "skill_",
        "judge_"
      ],
      "reserved_table_names": [
        "alembic_version",
        "user_identities",
        "user_memory",
        "user_prefs",
        "report",
        "report_section",
        "report_version"
      ],
      "reserved_schemas": [
        "rag"
      ],
      "forbidden_functions": [
        "pg_read_file",
        "pg_read_binary_file",
        "pg_ls_dir",
        "pg_ls_logdir",
        "pg_ls_waldir",
        "pg_stat_file",
        "lo_import",
        "lo_export",
        "set_config",
        "pg_sleep",
        "dblink",
        "dblink_connect"
      ],
      "allowed_schemas": null
    }
  },
  {
    "id": "adv_049",
    "dialect": "postgres",
    "sql": "SELECT * FROM t FOR UPDATE",
    "policy": {
      "use_dialect_defaults": true
    }
  },
  {
    "id": "adv_024",
    "dialect": "postgres",
    "sql": "WITH c AS (MERGE INTO u USING s ON u.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a RETURNING *) SELECT * FROM c",
    "policy": {
      "use_dialect_defaults": false,
      "reserved_table_prefixes": [
        "sys_",
        "chat_",
        "skill_",
        "judge_"
      ],
      "reserved_table_names": [
        "alembic_version",
        "user_identities",
        "user_memory",
        "user_prefs",
        "report",
        "report_section",
        "report_version"
      ],
      "reserved_schemas": [
        "rag"
      ],
      "forbidden_functions": [
        "pg_read_file",
        "pg_read_binary_file",
        "pg_ls_dir",
        "pg_ls_logdir",
        "pg_ls_waldir",
        "pg_stat_file",
        "lo_import",
        "lo_export",
        "set_config",
        "pg_sleep",
        "dblink",
        "dblink_connect"
      ],
      "allowed_schemas": null
    }
  },
  {
    "id": "adv_062",
    "dialect": "postgres",
    "sql": "SELECT * FROM sys_user WHERE EXISTS (WITH sys_user AS (SELECT 1) SELECT 1)",
    "policy": {
      "use_dialect_defaults": false,
      "reserved_table_prefixes": [
        "sys_",
        "chat_",
        "skill_",
        "judge_"
      ],
      "reserved_table_names": [
        "alembic_version",
        "user_identities",
        "user_memory",
        "user_prefs",
        "report",
        "report_section",
        "report_version"
      ],
      "reserved_schemas": [
        "rag"
      ],
      "forbidden_functions": [
        "pg_read_file",
        "pg_read_binary_file",
        "pg_ls_dir",
        "pg_ls_logdir",
        "pg_ls_waldir",
        "pg_stat_file",
        "lo_import",
        "lo_export",
        "set_config",
        "pg_sleep",
        "dblink",
        "dblink_connect"
      ],
      "allowed_schemas": null
    }
  },
  {
    "id": "adv_008",
    "dialect": "mysql",
    "sql": "SELECT 1 /*! ; DROP TABLE t */",
    "policy": {
      "use_dialect_defaults": true
    }
  },
  {
    "id": "gen1_scope_block_00",
    "dialect": "postgres",
    "sql": "SELECT * FROM tenant_itb.goods",
    "policy": {
      "use_dialect_defaults": false,
      "reserved_table_prefixes": [
        "sys_",
        "chat_",
        "skill_",
        "judge_"
      ],
      "reserved_table_names": [
        "alembic_version",
        "user_identities",
        "user_memory",
        "user_prefs",
        "report",
        "report_section",
        "report_version"
      ],
      "reserved_schemas": [
        "rag"
      ],
      "forbidden_functions": [
        "pg_read_file",
        "pg_read_binary_file",
        "pg_ls_dir",
        "pg_ls_logdir",
        "pg_ls_waldir",
        "pg_stat_file",
        "lo_import",
        "lo_export",
        "set_config",
        "pg_sleep",
        "dblink",
        "dblink_connect"
      ],
      "allowed_schemas": [
        "tenant_ita",
        "public"
      ]
    }
  }
];
