# 018 Tasks

- [x] 1.1 mapper_report.rs 增 DUPLICATE_ID 与 VARIANT_BUDGET_EXCEEDED 两码（error 级、英文文案、word 表）
- [x] 1.2 liannu-mapper：语句级重复检测（(ns,id,databaseId) 分组，第二个出现报）与片段级重复检测（Fragments 变体去重后置检查）
- [x] 1.3 liannu-mapper：变体预算 64——超界语句只算前 64 变体、报 finding、analyzed=false
- [x] 1.4 单测：重复语句/重复片段/同 id 异 databaseId 放行/超预算四路径
- [x] 1.5 语料四案 + expected 重生成 + 甄别后冻结
- [x] 1.6 contracts/mapper.schema.json 重生成（gen_contracts）与 ts_types_sync 校验
- [x] 1.7 门禁全绿后 archive 归档
