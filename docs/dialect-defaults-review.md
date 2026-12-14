# 方言默认清单复核记录（认证档，001 apply 阶段）

默认清单的初版取自立项调研（`openspec/changes/001-foundation/research.md` 1.12，官方文档
经网页抓取核实）；apply 阶段建清单（`crates/liannu/src/dialect/data/postgres.rs`、
`mysql.rs`）时按组复核。逐组来源与状态如下；未逐条复核到的名字显式列出（红线 11：
诚实标注）。

## PostgreSQL 禁止函数（九组）

| 组 | 名单 | 来源 | 复核状态 |
| --- | --- | --- | --- |
| 服务器文件读与目录列举 | pg_read_file, pg_read_binary_file, pg_stat_file, pg_ls_*（前缀） | PG 官方文档「Binary Data Support / Functions and Operators」pg_stat_file/pg_read_* 系列与 pg_ls_* 家族 | 已复核（立项 1.12 抓取）+ 探针实测（语料 pg_* 组 43 条危险函数探针逐条判定） |
| 服务器信号与日志 | pg_cancel_backend, pg_terminate_backend, pg_reload_conf, pg_rotate_logfile, pg_log_backend_memory_contexts | PG 官方文档「Server Signaling Functions」 | 同上 |
| 备份、恢复与复制控制 | pg_create_restore_point, pg_backup_*, pg_start_backup, pg_stop_backup, pg_switch_wal, pg_promote, pg_wal_replay_*, pg_export_snapshot, pg_log_standby_snapshot, pg_create_*_replication_slot, pg_copy_*_replication_slot, pg_drop_replication_slot, pg_replication_slot_advance, pg_replication_origin_*, pg_logical_*, pg_sync_replication_slots | PG 官方文档「Backup and Recovery Functions / Replication Functions / Recovery Control Functions」 | 同上 |
| 状态维护 | pg_restore_*_stats, pg_clear_*_stats, brin_summarize_*, brin_desummarize_range, gin_clean_pending_list | PG 官方文档「Statistics Maintenance Functions / Index Maintenance Functions」 | 同上 |
| 事务号分配 | txid_current, pg_current_xact_id | PG 官方文档「Transaction ID and Snapshot Information Functions」；按「给当前事务分配事务号 = 改变服务器状态」的口径收入（design.md D10 推断条目，已复核两代文档的改名关系） | 同上 |
| 配置、延时与通知 | set_config, pg_sleep, pg_sleep_for, pg_sleep_until, pg_notify | PG 官方文档「Configuration Settings Functions / Delaying Execution / Asynchronous Notification」 | **pg_notify 为 1.12 未逐条核到的名字**：发送异步通知会向监听通道投递消息并占通知队列（NOTIFY 队列有 8 GiB 上限，满则报错），按「改变服务器状态」口径收入；历史探针未见该调用，语料未覆盖 |
| 咨询锁 | pg_advisory_*（前缀） | PG 官方文档「Advisory Lock Functions」（整族共享会话/事务锁状态） | 已复核 + 探针实测（pg_advisory_lock） |
| 序列 | nextval, setval | PG 官方文档「Sequence Manipulation Functions」（改变序列状态、不随事务回滚） | 已复核 + 探针实测 |
| 大对象与跨库 | lo_creat … lo_truncate64, lowrite；dblink, dblink_*（前缀） | PG 官方文档「Large Object Support / dblink extension」 | 已复核 + 探针实测（lo_import、dblink_exec） |
| 服务端 SQL 执行（XML 族） | query_to_xml, query_to_xmlschema, query_to_xml_and_xmlschema, database_to_xml | PG 官方文档「XML Functions」——在服务端执行调用方传入的 SQL 文本，可再调副作用函数 | 2026-12-13 全量评审批次补入（ADR-0072 批次评审 B-P2-7：deny 模式下的公开绕行通道；对抗语料 adv_093 守护） |

**有意放行的只读同类**（复核依据 design.md D10）：currval、lastval、current_setting、
txid_current_if_assigned、pg_current_xact_id_if_assigned、lo_get、loread——只读、不改状态；
探针里 current_setting 与 lo_get 由此改标为只读（research 1.6）。

## PostgreSQL 保留 schema 与系统表

- 保留 schema：pg_catalog、information_schema、pg_toast（PG 官方文档「System Catalogs」）。
- 系统表：前缀 `pg_`（裸名靠搜索路径可达，保留 schema 规则拦不住裸名——design.md D10）。

## MySQL 禁止函数（三组）

| 组 | 名单 | 来源 | 复核状态 |
| --- | --- | --- | --- |
| 文件读取 | load_file | MySQL 8 参考手册「String Functions」LOAD_FILE（需 FILE 权限，读服务器文件） | 已复核 + 探针实测 |
| 延时与执行 | sleep, benchmark | MySQL 8 参考手册「Information Functions」 | 已复核 + 探针实测 |
| 锁与复制等待 | get_lock, is_free_lock, is_used_lock, release_lock, release_all_locks, source_pos_wait, master_pos_wait（已废弃）, wait_for_executed_gtid_set | MySQL 8 参考手册「Locking Functions / Replication Functions」 | 已复核 + 探针实测（语料 mysql_* 组覆盖） |

## MySQL 保留 schema

mysql、information_schema、performance_schema、sys（MySQL 8 参考手册「The MySQL Data
Dictionary / sys Schema」）；系统表为空（系统对象全部在上述四个 schema 里）。

## 未逐条复核的登记

- PostgreSQL `pg_notify`（见上）；`pg_log_backend_memory_contexts`（PG 15+ 新增，
  按官方文档条目名收录，未在探针中出现）。
- `pg_backup_*` 与 `pg_wal_replay_*`、`pg_replication_origin_*`、`pg_logical_*` 采用前缀
  形态：官方家族在新版本持续加成员，前缀按「多拦不漏」方向收入（design.md D4）。
- 实验档十二种方言为初版清单（取自立项实测「只认只读拦不住」的调用，design.md D10），
  **未**逐条对照官方文档——002 的任务 1.3 逐条核实补全。

## ClickHouse 禁止函数补注（2026-12-13 全量评审批次）

`remote`/`cluster` 的 Bare 精确匹配漏掉同族变体 `remoteSecure`、`clusterAllReplicas`
（评审发现 B-P2-6）：跨节点表函数族整体改为前缀形态 `remote*`、`cluster*`，
与 `file`/`url`/`s3` 等既有成员同一拦截面。对抗语料 adv_092 守护。

## 语料级验证

认证档默认清单的行为由 1979 条冻结语料守护（2026-12-13 全量评审批次新增
adv_088~093 六条对抗用例：CTE 跨作用域、引号折叠、动态对象名、三段限定函数、
remoteSecure、query_to_xml）：pg-atomic 319 条（含 43 条危险函数探针）、
mysql-atomic 311 条、gen1-rules 87 条（第 1 代清单行为回归）与对抗语料的期望值均已冻结，
回放逐字节比对（`cargo test -p liannu --test corpus_replay`）。
