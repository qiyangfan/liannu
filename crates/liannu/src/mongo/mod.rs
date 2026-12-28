//! MongoDB 请求静态分析（032）：wire 命令文档（Extended JSON v2）→ 结构风险报告。
//!
//! 输入面冻结 MongoDB 9.0；规则证据与措辞口径见 change 032 research.md：
//! 「说的每一句都要有证据」——发现说明引用官方语义（limit 0 = 无 limit、
//! 空文档匹配全部、prefix expression 优化条件），不做实际扫描/索引断言；
//! 运算符键是正常词汇一律不上报（research 注入面结论 1），唯一注入相关
//! 上报面是官方安全清单点名的服务端 JavaScript 执行承载。
//!
//! `$` 词表封闭（类型标签 / 运算符 / 聚合阶段三张静态表）：未知 `$` 键一律
//! fail-closed 拒绝——9.0 冻结面外的词表扩展走 ADR 增补与登记管线重跑。

use crate::envelope::{build, EnvelopeBuild, EvidenceCategory, ModelEnvelope, ModelKind};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 负载契约版本（模型负载独立标识；外壳是 model-envelope/1）。
pub const CONTRACT_VERSION: &str = "mongodb-analysis/1";

/// 输入上限默认值（与 SQL 面的 64 KiB 同量级；调用方可调）。
pub const DEFAULT_MAX_INPUT_BYTES: usize = 64 * 1024;

/// 输入选项。
#[derive(Debug, Clone, Copy)]
pub struct MongoOptions {
    pub max_input_bytes: usize,
}

impl Default for MongoOptions {
    fn default() -> Self {
        Self {
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
        }
    }
}

/// 来源声明（外壳来源身份的原语；引擎承载不改写）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MongoDeclaration {
    pub product: String,
    pub declared_version: String,
}

/// 稳定输入错误码（跨入口一致；错误说明英文）。
/// 拦截码（负载 findings 的封闭码表；同主版本内不改义）。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MongoCode {
    // 错误级：外壳 verdict=ERROR。
    InputMalformed,
    InputTooLarge,
    UnknownTypeTag,
    // 拦截级。
    UnsupportedCommand,
    ServerSideJs,
    UnboundedFind,
    FullScanShape,
    FieldExposure,
    AggregationFanOut,
    UnboundedAggregation,
    AggregationWriteStage,
    PrivilegedMetaStage,
    WriteAllDocs,
}

/// 一条发现：code + 英文说明（官方口径措辞，含 hedging）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct MongoFinding {
    pub code: MongoCode,
    pub message: String,
}

fn contract_version_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    crate::envelope::fixed_contract_version_schema(generator, CONTRACT_VERSION)
}

/// 模型负载（整体挂载进外壳 payload；自带 kind 契约标识）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct MongoPayload {
    #[schemars(schema_with = "contract_version_schema")]
    pub contract_version: &'static str,
    /// wire 命令名；解析失败时为空串。
    pub command: String,
    /// 目标集合/视图；`aggregate: 1`（db 级）为 null。
    pub collection: Option<String>,
    pub findings: Vec<MongoFinding>,
}

/// 解析后的请求形态。所有失败都被捕获为变体（解析入口不返回 Result）：
/// 语义是「坏输入产出 ERROR 报告」，不是入口层用法错误（与 SQL 判定一致）。
#[derive(Debug, Clone, schemars::JsonSchema)]
pub enum MongoRequest {
    Command(MongoCommand),
    /// 形合法但命令键在支持面之外：fail-closed 拦截。
    Unsupported {
        name: String,
    },
    /// 无法解析：外壳产出 ERROR 报告并携带稳定错误码。
    Invalid {
        code: MongoInvalidCode,
        message: String,
    },
}

/// Invalid 通道的稳定码（封闭枚举）：analyze 边界的映射由编译器穷尽——
/// 曾经 `&'static str` 通道靠五处手写映射臂回接 code:: 串，通配兜底会把
/// 未来新码静默标成 INPUT_MALFORMED（方向安全但码错，评审 2026-12-27 A-3）。
#[derive(Debug, Clone, PartialEq, Eq, schemars::JsonSchema)]
pub enum MongoInvalidCode {
    Malformed,
    TooLarge,
    UnknownTypeTag,
}

/// 支持面内的 wire 命令（弱类型壳：规则需要的字段以 Value 承载，避免在
/// 契约层复制 BSON 文档树类型系统）。
#[derive(Debug, Clone, schemars::JsonSchema)]
pub enum MongoCommand {
    Find {
        collection: String,
        filter: Option<Value>,
        projection: Option<Value>,
        limit: Option<Value>,
    },
    Aggregate {
        collection: Option<String>,
        pipeline: Vec<Value>,
        bypass_document_validation: bool,
    },
    Count {
        collection: String,
        query: Option<Value>,
    },
    Distinct {
        collection: String,
        query: Option<Value>,
    },
    Update {
        collection: String,
        updates: Vec<Value>,
    },
    Delete {
        collection: String,
        deletes: Vec<Value>,
    },
    /// 官方点名的服务端 JS 承载面（5.0 起 deprecated 仍是合法 wire 命令）。
    MapReduce { collection: String },
}

/// 分析输入：来源声明 + 已解析请求。
#[derive(Debug, Clone, schemars::JsonSchema)]
pub struct MongoInput {
    pub product: String,
    pub declared_version: String,
    pub request: MongoRequest,
}

// ---------------------------------------------------------------------------
// $ 词表（MongoDB 9.0 冻结面；扩展走 ADR）
// ---------------------------------------------------------------------------

/// Extended JSON v2 类型标签（值位置单键对象）。
const TYPE_TAGS: &[&str] = &[
    "$numberInt",
    "$numberLong",
    "$numberDouble",
    "$numberDecimal",
    "$binary",
    "$oid",
    "$date",
    "$timestamp",
    "$regularExpression",
    "$code",
    "$symbol",
    "$dbPointer",
    "$undefined",
    "$minKey",
    "$maxKey",
];

/// 查询 / 更新 / 表达式运算符（官方 operator index 常用面；缺失即 fail-closed）。
const OPERATORS: &[&str] = &[
    // 查询比较与逻辑
    "$eq",
    "$ne",
    "$gt",
    "$gte",
    "$lt",
    "$lte",
    "$in",
    "$nin",
    "$and",
    "$or",
    "$not",
    "$nor",
    // 元素与数组
    "$exists",
    "$type",
    "$mod",
    "$size",
    "$all",
    "$elemMatch",
    "$slice",
    "$bitsAllSet",
    "$bitsAnySet",
    "$bitsAllClear",
    "$bitsAnyClear",
    // 正则与文本
    "$regex",
    "$options",
    "$text",
    "$search",
    "$language",
    "$caseSensitive",
    "$diacriticSensitive",
    // 表达式与杂项
    "$expr",
    "$where",
    "$jsonSchema",
    "$comment",
    "$rand",
    "$meta",
    // 地理
    "$near",
    "$nearSphere",
    "$center",
    "$centerSphere",
    "$geoIntersects",
    "$geoWithin",
    "$box",
    "$polygon",
    // 更新运算符
    "$set",
    "$unset",
    "$inc",
    "$mul",
    "$min",
    "$max",
    "$rename",
    "$setOnInsert",
    "$currentDate",
    "$bit",
    "$push",
    "$pop",
    "$pull",
    "$pullAll",
    "$addToSet",
    "$each",
    "$position",
    // 聚合表达式运算符（常用面）
    "$abs",
    "$add",
    "$subtract",
    "$multiply",
    "$divide",
    "$mod",
    "$pow",
    "$sqrt",
    "$exp",
    "$ln",
    "$log",
    "$log10",
    "$ceil",
    "$floor",
    "$round",
    "$trunc",
    "$avg",
    "$sum",
    "$min",
    "$max",
    "$stdDevPop",
    "$stdDevSamp",
    "$count",
    "$cmp",
    "$concat",
    "$strcasecmp",
    "$strLenCP",
    "$substr",
    "$substrBytes",
    "$substrCP",
    "$toLower",
    "$toUpper",
    "$trim",
    "$ltrim",
    "$rtrim",
    "$split",
    "$indexOfCP",
    "$replaceOne",
    "$replaceAll",
    "$regexMatch",
    "$regexFind",
    "$regexFindAll",
    "$cond",
    "$switch",
    "$ifNull",
    "$let",
    "$literal",
    "$map",
    "$filter",
    "$reduce",
    "$zip",
    "$range",
    "$size",
    "$isArray",
    "$arrayElemAt",
    "$arrayToObject",
    "$objectToArray",
    "$indexOfArray",
    "$reverseArray",
    "$setDifference",
    "$setEquals",
    "$setIntersection",
    "$setIsSubset",
    "$setUnion",
    "$first",
    "$last",
    "$firstN",
    "$lastN",
    "$top",
    "$topN",
    "$bottom",
    "$bottomN",
    "$maxN",
    "$minN",
    "$sortArray",
    "$getField",
    "$unsetField",
    "$dateAdd",
    "$dateSubtract",
    "$dateDiff",
    "$dateTrunc",
    "$dateFromString",
    "$dateToString",
    "$dateToParts",
    "$dateFromParts",
    "$dayOfMonth",
    "$dayOfWeek",
    "$dayOfYear",
    "$hour",
    "$minute",
    "$second",
    "$millisecond",
    "$month",
    "$week",
    "$year",
    "$isoDayOfWeek",
    "$isoWeek",
    "$isoWeekYear",
    "$toDate",
    "$toLong",
    "$toInt",
    "$toDouble",
    "$toDecimal",
    "$toBool",
    "$toString",
    "$toObjectId",
    "$convert",
    "$type",
    "$in",
    "$mergeObjects",
    "$binarySize",
    "$bsonSize",
    "$tsSecond",
    "$tsIncrement",
    // 服务端 JS 承载（在 $group/$project 表达式位置；032 规则的上报对象）
    "$function",
    "$accumulator",
];

/// 聚合管道阶段（9.0 阶段索引；Atlas 专用面一并登记为结构词表）。
const STAGES: &[&str] = &[
    "$addFields",
    "$set",
    "$bucket",
    "$bucketAuto",
    "$count",
    "$densify",
    "$documents",
    "$facet",
    "$fill",
    "$geoNear",
    "$graphLookup",
    "$group",
    "$limit",
    "$lookup",
    "$match",
    "$merge",
    "$out",
    "$project",
    "$redact",
    "$replaceRoot",
    "$replaceWith",
    "$sample",
    "$skip",
    "$sort",
    "$sortByCount",
    "$unionWith",
    "$unset",
    "$unwind",
    "$setWindowFields",
    "$changeStream",
    "$changeStreamSplitLargeEvent",
    "$rankFusion",
    "$scoreFusion",
    "$search",
    "$searchMeta",
    "$vectorSearch",
    "$listSearchIndexes",
    "$collStats",
    "$currentOp",
    "$indexStats",
    "$listClusterCatalog",
    "$listLocalSessions",
    "$listSampledQueries",
    "$listSessions",
    "$planCacheStats",
    "$querySettings",
    "$queryStats",
    "$shardedDataDistribution",
];

/// 服务端 JS 执行承载（官方安全清单点名面）。
const JS_KEYS: &[&str] = &["$where", "$function", "$accumulator"];

/// 元数据特权阶段（032 spec「元数据特权阶段」清单）。
const META_STAGES: &[&str] = &[
    "$currentOp",
    "$indexStats",
    "$collStats",
    "$planCacheStats",
    "$listSessions",
    "$listLocalSessions",
    "$listSampledQueries",
    "$queryStats",
    "$querySettings",
    "$shardedDataDistribution",
    "$listClusterCatalog",
];

const SUPPORTED_COMMANDS: &[&str] = &[
    "find",
    "aggregate",
    "count",
    "distinct",
    "update",
    "delete",
    "mapReduce",
];

// ---------------------------------------------------------------------------
// 解析入口（不返回 Result：坏输入进 ERROR 报告，不进入口层用法错误）
// ---------------------------------------------------------------------------

struct FirstObjectKey;

impl<'de> serde::de::Visitor<'de> for FirstObjectKey {
    type Value = Option<String>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a JSON object")
    }

    fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
    where
        M: serde::de::MapAccess<'de>,
    {
        let first = map.next_key::<String>()?;
        if first.is_some() {
            let _: serde::de::IgnoredAny = map.next_value()?;
        }
        while map.next_key::<serde::de::IgnoredAny>()?.is_some() {
            let _: serde::de::IgnoredAny = map.next_value()?;
        }
        Ok(first)
    }
}

/// 保留 Mongo 命令文档首键，serde_json::Value 的有序映射会丢失 wire 顺序。
fn first_object_key(raw: &str) -> Option<String> {
    let mut deserializer = serde_json::Deserializer::from_str(raw);
    serde::Deserializer::deserialize_map(&mut deserializer, FirstObjectKey)
        .ok()
        .flatten()
}

/// 解析请求文档（入口边界调用；核心拿到强类型输入）。
/// 校验顺序：大小 → JSON 合法 → 对象形态 → 命令键唯一且受支持 → `$` 词表封闭。
///
/// 来源声明为空是调用方用法错误层（Err，对齐「方言未登记」语义）；请求内容
/// 问题（大小 / JSON / 对象形态 / 命令键 / `$` 词表）捕获为 `Invalid`，产出
/// ERROR 报告而不是入口层错误。
pub fn parse_input(
    raw: &str,
    declaration: MongoDeclaration,
    options: &MongoOptions,
) -> Result<MongoInput, crate::envelope::EnvelopeError> {
    let MongoDeclaration {
        product,
        declared_version,
    } = declaration;
    crate::envelope::validate_declaration(&product, &declared_version)?;
    let invalid = |code: MongoInvalidCode, message: String| {
        Ok(MongoInput {
            product: product.clone(),
            declared_version: declared_version.clone(),
            request: MongoRequest::Invalid { code, message },
        })
    };
    let value: Value = match crate::envelope::gate_input(
        raw,
        options.max_input_bytes,
        "invalid request json",
        |_| Ok(()),
    ) {
        Ok(v) => v,
        Err(crate::envelope::InputGateError::TooLarge(message)) => {
            return invalid(MongoInvalidCode::TooLarge, message)
        }
        Err(crate::envelope::InputGateError::Malformed(message)) => {
            return invalid(MongoInvalidCode::Malformed, message)
        }
        Err(crate::envelope::InputGateError::Model(_)) => {
            // 中段钩子是 |_| Ok(())：本模型无前置检查，该臂不可达。
            unreachable!("no-op middle hook never fails")
        }
    };
    let Some(obj) = value.as_object() else {
        return invalid(
            MongoInvalidCode::Malformed,
            "request must be a single command document (json object)".to_string(),
        );
    };
    let Some(first_command) = first_object_key(raw) else {
        return invalid(
            MongoInvalidCode::Malformed,
            "request must contain a command key".to_string(),
        );
    };
    if !SUPPORTED_COMMANDS.contains(&first_command.as_str()) {
        return Ok(MongoInput {
            product,
            declared_version,
            request: MongoRequest::Unsupported {
                name: first_command,
            },
        });
    }
    let commands: Vec<&String> = obj
        .keys()
        .filter(|k| SUPPORTED_COMMANDS.contains(&k.as_str()))
        .collect();
    if commands.len() > 1 {
        let names: Vec<String> = commands.iter().map(|s| (**s).clone()).collect();
        return invalid(
            MongoInvalidCode::Malformed,
            format!("multiple command keys in one document: {names:?}"),
        );
    }
    let command_name = first_command.as_str();
    if command_name == "find" {
        if obj
            .get("find")
            .and_then(Value::as_str)
            .is_none_or(|collection| collection.trim().is_empty())
        {
            return invalid(
                MongoInvalidCode::Malformed,
                "find collection must be a non-empty string".to_string(),
            );
        }
        for field in ["filter", "projection", "sort"] {
            if obj.get(field).is_some_and(|value| !value.is_object()) {
                return invalid(
                    MongoInvalidCode::Malformed,
                    format!("find {field} must be a JSON object"),
                );
            }
        }
        if obj
            .get("limit")
            .is_some_and(|limit| as_extended_int(limit).is_none())
        {
            return invalid(
                MongoInvalidCode::Malformed,
                "find limit must be an integer".to_string(),
            );
        }
    }
    if command_name == "count"
        && (!obj
            .get("count")
            .and_then(Value::as_str)
            .is_some_and(|collection| !collection.trim().is_empty())
            || obj.get("query").is_some_and(|query| !query.is_object()))
    {
        return invalid(
            MongoInvalidCode::Malformed,
            "count requires a non-empty collection name and an optional object query".to_string(),
        );
    }
    if command_name == "distinct"
        && (!obj
            .get("distinct")
            .and_then(Value::as_str)
            .is_some_and(|collection| !collection.trim().is_empty())
            || !obj
                .get("key")
                .and_then(Value::as_str)
                .is_some_and(|key| !key.trim().is_empty())
            || obj.get("query").is_some_and(|query| !query.is_object()))
    {
        return invalid(
            MongoInvalidCode::Malformed,
            "distinct requires non-empty collection and key strings and an optional object query"
                .to_string(),
        );
    }
    if command_name == "update" {
        let Some(updates) = obj.get("updates").and_then(Value::as_array) else {
            return invalid(
                MongoInvalidCode::Malformed,
                "update updates must be an array".to_string(),
            );
        };
        for update in updates {
            let Some(update) = update.as_object() else {
                return invalid(
                    MongoInvalidCode::Malformed,
                    "each update entry must be a JSON object".to_string(),
                );
            };
            if update.get("q").and_then(Value::as_object).is_none()
                || !update.get("u").is_some_and(|value| {
                    value.is_object()
                        || value.as_array().is_some_and(|stages| {
                            stages.iter().all(|stage| {
                                stage.as_object().is_some_and(|object| object.len() == 1)
                            })
                        })
                })
            {
                return invalid(
                    MongoInvalidCode::Malformed,
                    "each update entry must contain an object q and an object or pipeline u"
                        .to_string(),
                );
            }
            for field in ["multi", "upsert"] {
                if update.get(field).is_some_and(|value| !value.is_boolean()) {
                    return invalid(
                        MongoInvalidCode::Malformed,
                        format!("update {field} must be a boolean"),
                    );
                }
            }
        }
    }
    if command_name == "delete" {
        let Some(deletes) = obj.get("deletes").and_then(Value::as_array) else {
            return invalid(
                MongoInvalidCode::Malformed,
                "delete deletes must be an array".to_string(),
            );
        };
        for delete in deletes {
            let Some(delete) = delete.as_object() else {
                return invalid(
                    MongoInvalidCode::Malformed,
                    "each delete entry must be a JSON object".to_string(),
                );
            };
            if delete.get("q").and_then(Value::as_object).is_none()
                || delete
                    .get("limit")
                    .and_then(as_extended_int)
                    .is_none_or(|limit| !matches!(limit, 0 | 1))
            {
                return invalid(
                    MongoInvalidCode::Malformed,
                    "each delete entry must contain an object q and integer limit 0 or 1"
                        .to_string(),
                );
            }
        }
    }
    if command_name == "aggregate" {
        let Some(pipeline) = obj.get("pipeline").and_then(Value::as_array) else {
            return invalid(
                MongoInvalidCode::Malformed,
                "aggregate pipeline must be an array".to_string(),
            );
        };
        if pipeline
            .iter()
            .any(|stage| stage.as_object().is_none_or(|object| object.len() != 1))
        {
            return invalid(
                MongoInvalidCode::Malformed,
                "each aggregate pipeline stage must be a single-key JSON object".to_string(),
            );
        }
        if pipeline.iter().any(|stage| {
            stage
                .as_object()
                .and_then(|object| object.get("$limit"))
                .is_some_and(|limit| as_extended_int(limit).is_none_or(|limit| limit <= 0))
        }) {
            return invalid(
                MongoInvalidCode::Malformed,
                "aggregate $limit stages must contain a positive signed 64-bit integer".to_string(),
            );
        }
    }
    if obj.get("$db").is_some_and(|database| {
        !database
            .as_str()
            .is_some_and(|name| !name.trim().is_empty())
    }) {
        return invalid(
            MongoInvalidCode::Malformed,
            "$db wire metadata must be a non-empty database name string".to_string(),
        );
    }
    if let Err((key, context)) = validate_dollar_vocabulary(&value, command_name) {
        return invalid(
            MongoInvalidCode::UnknownTypeTag,
            format!("unknown $-prefixed key {key:?} in {context}; the $-vocabulary is frozen at MongoDB 9.0"),
        );
    }
    let request = match command_name {
        "find" => MongoCommand::Find {
            collection: obj
                .get("find")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            filter: obj.get("filter").cloned(),
            projection: obj.get("projection").cloned(),
            limit: obj.get("limit").cloned(),
        },
        "aggregate" => {
            let target = obj.get("aggregate").cloned().unwrap_or(Value::Null);
            let collection = match &target {
                Value::String(s) => Some(s.clone()),
                Value::Number(n) if n.as_i64() == Some(1) => None,
                _ => {
                    return invalid(
                        MongoInvalidCode::Malformed,
                        "aggregate target must be a collection name or 1".to_string(),
                    )
                }
            };
            let pipeline = obj
                .get("pipeline")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let bypass = obj
                .get("bypassDocumentValidation")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            MongoCommand::Aggregate {
                collection,
                pipeline,
                bypass_document_validation: bypass,
            }
        }
        "count" => MongoCommand::Count {
            collection: obj
                .get("count")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            query: obj.get("query").cloned(),
        },
        "distinct" => MongoCommand::Distinct {
            collection: obj
                .get("distinct")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            query: obj.get("query").cloned(),
        },
        "update" => MongoCommand::Update {
            collection: obj
                .get("update")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            updates: obj
                .get("updates")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default(),
        },
        "delete" => MongoCommand::Delete {
            collection: obj
                .get("delete")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            deletes: obj
                .get("deletes")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default(),
        },
        "mapReduce" => MongoCommand::MapReduce {
            collection: obj
                .get("mapReduce")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
        },
        // &str 字面量匹配编译器无法证明穷尽；上游已按 SUPPORTED_COMMANDS 白名单
        // 过滤且七臂俱全，此臂对可达输入不可达。按红线保留为拒绝出口而非静默兜底。
        _ => {
            return invalid(
                MongoInvalidCode::Malformed,
                format!(
                    "unsupported command {command_name:?}; supported: find, aggregate, \
                         count, distinct, update, delete, mapReduce"
                ),
            )
        }
    };
    Ok(MongoInput {
        product,
        declared_version,
        request: MongoRequest::Command(request),
    })
}

/// `$` 词表封闭校验。
///
/// 位置语义：根级 `$db` 是 OP_MSG 数据库元数据；`pipeline` 数组的元素对象与
/// `$facet` 值内的对象处于**阶段位置**，`$` 键必须 ∈ STAGES；其余位置（filter、
/// 阶段载荷、表达式、更新文档）的 `$` 键必须 ∈ TYPE_TAGS ∪ OPERATORS。非 `$` 键放行。
fn validate_dollar_vocabulary(value: &Value, command: &str) -> Result<(), (String, String)> {
    #[derive(Clone, Copy)]
    enum Position {
        Operator,
        Stage,
        FacetPipelines,
        UpdateEntry,
    }

    fn walk(
        value: &Value,
        command: &str,
        position: Position,
        root: bool,
        context: &str,
        err: &mut Option<(String, String)>,
    ) {
        if err.is_some() {
            return;
        }
        match value {
            Value::Object(map) => {
                for (k, v) in map {
                    if k.starts_with('$')
                        && !(root && k == "$db")
                        && !matches!(position, Position::FacetPipelines)
                    {
                        let ok = match position {
                            Position::Stage => STAGES.contains(&k.as_str()),
                            Position::Operator => {
                                TYPE_TAGS.contains(&k.as_str()) || OPERATORS.contains(&k.as_str())
                            }
                            Position::FacetPipelines => unreachable!(),
                            Position::UpdateEntry => false,
                        };
                        if !ok {
                            *err = Some((k.clone(), context.to_string()));
                            return;
                        }
                    }
                    let child_position = match position {
                        Position::Stage if k == "$facet" => Position::FacetPipelines,
                        Position::Stage => Position::Operator,
                        Position::FacetPipelines => Position::Stage,
                        Position::Operator if command == "update" && k == "updates" => {
                            Position::UpdateEntry
                        }
                        Position::Operator if k == "pipeline" => Position::Stage,
                        Position::UpdateEntry if k == "u" && v.is_array() => Position::Stage,
                        Position::UpdateEntry => Position::Operator,
                        Position::Operator => Position::Operator,
                    };
                    walk(v, command, child_position, false, context, err);
                    if err.is_some() {
                        return;
                    }
                }
            }
            Value::Array(items) => {
                for item in items {
                    walk(item, command, position, false, context, err);
                    if err.is_some() {
                        return;
                    }
                }
            }
            _ => {}
        }
    }
    let context = format!("{command} document");
    let mut err = None;
    walk(value, command, Position::Operator, true, &context, &mut err);
    match err {
        Some((key, ctx)) => Err((key, ctx)),
        None => Ok(()),
    }
}

// ---------------------------------------------------------------------------
// 分析（规则）入口
// ---------------------------------------------------------------------------

/// 分析入口：解析后的请求 → 外壳报告（model=mongodb、证据类别=静态请求）。
/// 不变量：`input` 经 [`parse_input`] 构造（声明非空由其保证）；手工构造
/// 空声明会在这里以 panic 显式违约，不静默产出坏外壳。
pub fn analyze(input: &MongoInput) -> ModelEnvelope {
    let (verdict, payload) = match &input.request {
        MongoRequest::Invalid { code, message } => {
            let mongo_code = match *code {
                MongoInvalidCode::TooLarge => MongoCode::InputTooLarge,
                MongoInvalidCode::UnknownTypeTag => MongoCode::UnknownTypeTag,
                MongoInvalidCode::Malformed => MongoCode::InputMalformed,
            };
            (
                crate::report::Verdict::Error,
                MongoPayload {
                    contract_version: CONTRACT_VERSION,
                    command: String::new(),
                    collection: None,
                    findings: vec![MongoFinding {
                        code: mongo_code,
                        message: message.clone(),
                    }],
                },
            )
        }
        MongoRequest::Unsupported { name } => (
            crate::report::Verdict::Blocked,
            MongoPayload {
                contract_version: CONTRACT_VERSION,
                command: name.clone(),
                collection: None,
                findings: vec![MongoFinding {
                    code: MongoCode::UnsupportedCommand,
                    message: format!(
                        "command {name:?} is outside the supported static-analysis surface \
                         (find, aggregate, count, distinct, update, delete, mapReduce); \
                         refusing closed"
                    ),
                }],
            },
        ),
        MongoRequest::Command(cmd) => {
            let findings = run_rules(cmd);
            let verdict = crate::envelope::verdict_for(false, !findings.is_empty());
            (verdict, payload_for(cmd, findings))
        }
    };
    build(EnvelopeBuild {
        model: ModelKind::Mongodb,
        product: input.product.clone(),
        declared_version: input.declared_version.clone(),
        evidence: EvidenceCategory::StaticRequest,
        completeness: crate::envelope::SamplingCompleteness::Complete,
        time_window: None,
        verdict,
        payload: serde_json::to_value(&payload).expect("mongo payload serialization cannot fail"),
    })
    .expect("mongo envelope declaration is non-empty by construction")
}

fn payload_for(cmd: &MongoCommand, findings: Vec<MongoFinding>) -> MongoPayload {
    let (command, collection) = match cmd {
        MongoCommand::Find { collection, .. } => ("find", Some(collection.clone())),
        MongoCommand::Aggregate { collection, .. } => ("aggregate", collection.clone()),
        MongoCommand::Count { collection, .. } => ("count", Some(collection.clone())),
        MongoCommand::Distinct { collection, .. } => ("distinct", Some(collection.clone())),
        MongoCommand::Update { collection, .. } => ("update", Some(collection.clone())),
        MongoCommand::Delete { collection, .. } => ("delete", Some(collection.clone())),
        MongoCommand::MapReduce { collection } => ("mapReduce", Some(collection.clone())),
    };
    MongoPayload {
        contract_version: CONTRACT_VERSION,
        command: command.to_string(),
        collection,
        findings,
    }
}

/// 规则集：固定顺序、每码至多一条发现（细节进 message）。
fn run_rules(cmd: &MongoCommand) -> Vec<MongoFinding> {
    let mut findings = Vec::new();
    // SERVER_SIDE_JS：命令承载（mapReduce）或请求树中的 JS 键。
    let mut js_surfaces: Vec<&'static str> = Vec::new();
    if matches!(cmd, MongoCommand::MapReduce { .. }) {
        js_surfaces.push("mapReduce");
    }
    if let Some(surface) = js_key_in_command(cmd) {
        js_surfaces.push(surface);
    }
    if !js_surfaces.is_empty() {
        findings.push(MongoFinding {
            code: MongoCode::ServerSideJs,
            message: format!(
                "request contains server-side JavaScript execution surface(s): {}; \
                 MongoDB executes these expressions as code (security checklist: disable \
                 with --noscripting / security.javascriptEnabled:false when unused)",
                js_surfaces.join(", ")
            ),
        });
    }
    // 读面规则。
    match cmd {
        MongoCommand::Find {
            filter,
            projection,
            limit,
            ..
        } => {
            if is_unbounded_limit(limit.as_ref()) {
                findings.push(MongoFinding {
                    code: MongoCode::UnboundedFind,
                    message: "find has no limit or limit 0 (official: equivalent to no limit); \
                              the server returns all matching documents without an explicit bound"
                        .to_string(),
                });
            }
            if let Some(shape) = full_scan_shape(filter.as_ref(), "filter") {
                findings.push(MongoFinding {
                    code: MongoCode::FullScanShape,
                    message: shape,
                });
            }
            if projection
                .as_ref()
                .and_then(Value::as_object)
                .is_none_or(|fields| fields.is_empty())
            {
                findings.push(MongoFinding {
                    code: MongoCode::FieldExposure,
                    message: "no projection given; queries return all fields in matching \
                              documents by default (official projection tutorial)"
                        .to_string(),
                });
            }
        }
        MongoCommand::Count { query, .. } => {
            if let Some(shape) = full_scan_shape(query.as_ref(), "query") {
                findings.push(MongoFinding {
                    code: MongoCode::FullScanShape,
                    message: shape,
                });
            }
        }
        MongoCommand::Distinct { query, .. } => {
            if let Some(shape) = full_scan_shape(query.as_ref(), "query") {
                findings.push(MongoFinding {
                    code: MongoCode::FullScanShape,
                    message: shape,
                });
            }
        }
        MongoCommand::Aggregate {
            pipeline,
            bypass_document_validation,
            ..
        } => {
            let stage_names: Vec<&str> = pipeline
                .iter()
                .filter_map(|s| {
                    s.as_object()
                        .and_then(|o| o.keys().next().map(String::as_str))
                })
                .collect();
            let terminal_bound = pipeline.last().is_some_and(|stage| {
                let Some(stage) = stage.as_object() else {
                    return false;
                };
                let Some((name, value)) = stage.iter().next() else {
                    return false;
                };
                match name.as_str() {
                    "$limit" | "$count" => true,
                    "$sample" => value
                        .get("size")
                        .and_then(as_extended_int)
                        .is_some_and(|size| size > 0),
                    _ => false,
                }
            });
            if !terminal_bound {
                findings.push(MongoFinding {
                    code: MongoCode::UnboundedAggregation,
                    message: "pipeline has no terminal $limit/$count stage; every intermediate \
                              stage streams the full document flow (16MiB BSON limit per result \
                              document is the only bound)"
                        .to_string(),
                });
            }
            let mut fan_out: Vec<String> = Vec::new();
            for (i, stage) in pipeline.iter().enumerate() {
                let Some(obj) = stage.as_object() else {
                    continue;
                };
                if let Some(lookup) = obj.get("$lookup").and_then(Value::as_object) {
                    if let Some(Value::Array(sub)) = lookup.get("pipeline") {
                        if sub.is_empty() || !lookup_references_let_variable(lookup, sub) {
                            fan_out.push(format!(
                                "$lookup at pipeline[{i}] runs an uncorrelated sub-pipeline \
                                 (empty pipeline returns all documents)"
                            ));
                        }
                    }
                }
                if let Some(graph) = obj.get("$graphLookup").and_then(Value::as_object) {
                    if !graph.contains_key("maxDepth") {
                        fan_out.push(format!(
                            "$graphLookup at pipeline[{i}] has no maxDepth (recursion is \
                             unbounded; over 100MB requires allowDiskUse)"
                        ));
                    }
                }
                if i == 0 && obj.contains_key("$facet") {
                    fan_out.push(
                        "$facet as the first stage performs a COLLSCAN and does not use \
                         indexes (official semantics)"
                            .to_string(),
                    );
                }
                if obj.contains_key("$unionWith") {
                    fan_out.push(format!(
                        "$unionWith at pipeline[{i}] scans a second collection source"
                    ));
                }
            }
            if !fan_out.is_empty() {
                findings.push(MongoFinding {
                    code: MongoCode::AggregationFanOut,
                    message: format!("aggregation fan-out surface(s): {}", fan_out.join("; ")),
                });
            }
            let writes: Vec<&str> = stage_names
                .iter()
                .filter(|s| **s == "$out" || **s == "$merge")
                .copied()
                .collect();
            if !writes.is_empty() {
                let mut msg = format!(
                    "pipeline writes to a collection via {} ($out atomically replaces the \
                     target; $merge may write back to the aggregated collection where \
                     documents may be updated multiple times or loop)",
                    writes.join("/")
                );
                if *bypass_document_validation {
                    msg.push_str(
                        "; bypassDocumentValidation is set (write path skips schema \
                              validation, only effective for $out/$merge)",
                    );
                }
                findings.push(MongoFinding {
                    code: MongoCode::AggregationWriteStage,
                    message: msg,
                });
            }
            let metas: Vec<&str> = META_STAGES
                .iter()
                .filter(|m| stage_names.contains(m))
                .copied()
                .collect();
            if !metas.is_empty() {
                findings.push(MongoFinding {
                    code: MongoCode::PrivilegedMetaStage,
                    message: format!(
                        "privileged metadata stage(s): {} (operations introspection surface, \
                         mostly db-level aggregate; several are disabled by Stable API V1)",
                        metas.join(", ")
                    ),
                });
            }
            let limits_fields = stage_names
                .iter()
                .any(|s| matches!(*s, "$project" | "$unset" | "$count" | "$group"));
            if !limits_fields {
                findings.push(MongoFinding {
                    code: MongoCode::FieldExposure,
                    message: "aggregation pipeline has no $project/$unset/$count/$group; \
                              intermediate and result documents carry all fields by default"
                        .to_string(),
                });
            }
        }
        MongoCommand::Update { updates, .. } => {
            if updates.iter().any(update_hits_all_documents) {
                findings.push(MongoFinding {
                    code: MongoCode::WriteAllDocs,
                    message: "empty query q:{} matches all documents in the collection \
                              (multi:true updates every match; a replacement document with \
                              an empty q replaces an arbitrary document)"
                        .to_string(),
                });
            }
        }
        MongoCommand::Delete { deletes, .. } => {
            if deletes.iter().any(|d| {
                d.get("q")
                    .map(|q| q.as_object().map(|o| o.is_empty()).unwrap_or(false))
                    .unwrap_or(true)
                    && d.get("limit").and_then(as_extended_int) == Some(0)
            }) {
                findings.push(MongoFinding {
                    code: MongoCode::WriteAllDocs,
                    message: "empty query q:{} with limit:0 deletes all documents in the \
                              collection (official delete semantics; for large collections \
                              drop_collection is faster per docs)"
                        .to_string(),
                });
            }
        }
        MongoCommand::MapReduce { .. } => {}
    }
    findings
}

fn lookup_references_let_variable(
    lookup: &serde_json::Map<String, Value>,
    pipeline: &[Value],
) -> bool {
    let Some(bindings) = lookup.get("let").and_then(Value::as_object) else {
        return false;
    };
    bindings.keys().any(|name| {
        let reference = format!("$${name}");
        pipeline.iter().any(|stage| {
            let Some((stage_name, body)) = stage.as_object().and_then(|o| o.iter().next()) else {
                return false;
            };
            if stage_name == "$match" {
                contains_expr_reference(body, &reference)
            } else {
                contains_variable_reference(body, &reference)
            }
        })
    })
}

fn contains_expr_reference(value: &Value, variable: &str) -> bool {
    match value {
        Value::Object(map) => map.iter().any(|(key, child)| {
            if key == "$literal" {
                false
            } else if key == "$expr" {
                contains_variable_reference(child, variable)
            } else {
                contains_expr_reference(child, variable)
            }
        }),
        Value::Array(items) => items
            .iter()
            .any(|item| contains_expr_reference(item, variable)),
        _ => false,
    }
}

fn contains_variable_reference(value: &Value, variable: &str) -> bool {
    match value {
        Value::String(text) => text
            .strip_prefix(variable)
            .is_some_and(|tail| tail.is_empty() || tail.starts_with('.')),
        Value::Object(map) => map
            .iter()
            .any(|(key, child)| key != "$literal" && contains_variable_reference(child, variable)),
        Value::Array(items) => items
            .iter()
            .any(|item| contains_variable_reference(item, variable)),
        _ => false,
    }
}

/// 命令树中是否出现 JS 承载键（$where/$function/$accumulator）。
fn js_key_in_command(cmd: &MongoCommand) -> Option<&'static str> {
    fn walk(value: &Value, found: &mut Option<&'static str>) {
        if found.is_some() {
            return;
        }
        match value {
            Value::Object(map) => {
                for (k, v) in map {
                    if let Some(s) = JS_KEYS.iter().find(|j| **j == k.as_str()) {
                        *found = Some(s);
                        return;
                    }
                    walk(v, found);
                    if found.is_some() {
                        return;
                    }
                }
            }
            Value::Array(items) => {
                for item in items {
                    walk(item, found);
                    if found.is_some() {
                        return;
                    }
                }
            }
            _ => {}
        }
    }
    let root: Value = match cmd {
        MongoCommand::Find { filter, .. } => filter.clone().unwrap_or(Value::Null),
        MongoCommand::Aggregate { pipeline, .. } => Value::Array(pipeline.clone()),
        MongoCommand::Count { query, .. } | MongoCommand::Distinct { query, .. } => {
            query.clone().unwrap_or(Value::Null)
        }
        MongoCommand::Update { updates, .. } => Value::Array(updates.clone()),
        MongoCommand::Delete { deletes, .. } => Value::Array(deletes.clone()),
        MongoCommand::MapReduce { .. } => return None,
    };
    let mut found = None;
    walk(&root, &mut found);
    found
}

/// limit 缺省或 0（官方语义：等价于无 limit）。
fn is_unbounded_limit(limit: Option<&Value>) -> bool {
    match limit {
        None => true,
        Some(v) => as_extended_int(v) == Some(0),
    }
}

/// 数值提取：整数（含 relaxed 裸数与 canonical $numberInt/$numberLong 扩展
/// JSON 字符串）。与 es/milvus 各自的纯数字 `as_int` 语义不同（那里没有
/// 扩展 JSON 形态），名字点明差异，避免三处同名不同义。
fn as_extended_int(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_u64().and_then(|value| i64::try_from(value).ok())),
        Value::Object(map) if map.len() == 1 => {
            let tag = map.keys().next()?;
            match tag.as_str() {
                "$numberInt" => map.get(tag)?.as_str()?.parse::<i32>().ok().map(i64::from),
                "$numberLong" => map.get(tag)?.as_str()?.parse::<i64>().ok(),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 全扫结构形状检查（读面）：缺省/空 filter、非前缀正则或大小写不敏感正则选项。
/// 返回发现说明；无形状触发时返回 None。措辞带官方 hedging。
fn full_scan_shape(query: Option<&Value>, field: &str) -> Option<String> {
    let Some(query) = query else {
        return Some(format!(
            "missing {field} matches every document in the collection (official command semantics)"
        ));
    };
    let empty = query.as_object().map(|o| o.is_empty()).unwrap_or(false);
    let mut regex_notes: Vec<String> = Vec::new();
    walk_regex(query, &mut regex_notes);
    if empty {
        return Some(format!(
            "empty {field} matches every document in the collection (official command semantics)"
        ));
    }
    if regex_notes.is_empty() {
        None
    } else {
        Some(format!(
            "regex shape lacks the official prefix-expression optimization condition: {} \
             (official wording: further optimization can occur for prefix expressions; \
             case-insensitive regex does not use case-sensitive indexes)",
            regex_notes.join("; ")
        ))
    }
}

fn walk_regex(value: &Value, notes: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(pat) = map.get("$regex").and_then(Value::as_str) {
                if !is_prefix_expression(pat) {
                    notes.push(format!("$regex pattern {pat:?} is not a prefix expression"));
                }
            }
            if let Some(opts) = map.get("$options").and_then(Value::as_str) {
                if opts.contains('i') {
                    notes.push("$options contains 'i' (case-insensitive)".to_string());
                }
            }
            for (k, v) in map {
                if k == "$regularExpression" {
                    if let Some(obj) = v.as_object() {
                        if let Some(pat) = obj.get("pattern").and_then(Value::as_str) {
                            if !is_prefix_expression(pat) {
                                notes.push(format!(
                                    "$regularExpression pattern {pat:?} is not a prefix expression"
                                ));
                            }
                        }
                        if let Some(opts) = obj.get("options").and_then(Value::as_str) {
                            if opts.contains('i') {
                                notes.push("$regularExpression options contain 'i'".to_string());
                            }
                        }
                    }
                    continue;
                }
                walk_regex(v, notes);
            }
        }
        Value::Array(items) => {
            for item in items {
                walk_regex(item, notes);
            }
        }
        _ => {}
    }
}

/// 官方 prefix expression：以 ^ 或 \A 开头且其后是「简单符号」——即字面量
/// 字符而非正则元字符（官方示例 /^abc.*/；/^\/etc\// 的 / 是字面量）。
fn is_prefix_expression(pattern: &str) -> bool {
    let rest = pattern
        .strip_prefix('^')
        .or_else(|| pattern.strip_prefix("\\A"));
    match rest {
        Some(rest) => rest
            .chars()
            .next()
            .map(|c| !REGEX_META.contains(&c))
            .unwrap_or(false),
        None => false,
    }
}

/// 正则元字符（非元字符 = 官方措辞的 simple symbol）。
const REGEX_META: &[char] = &[
    '.', '*', '+', '?', '(', ')', '[', ']', '{', '}', '|', '^', '$', '\\',
];

/// update 元素是否命中全部文档：q 为空文档且（multi:true 或替换文档形态）。
fn update_hits_all_documents(elem: &Value) -> bool {
    let empty_q = elem
        .get("q")
        .map(|q| q.as_object().map(|o| o.is_empty()).unwrap_or(false))
        .unwrap_or(true);
    if !empty_q {
        return false;
    }
    let multi = elem.get("multi").and_then(Value::as_bool).unwrap_or(false);
    if multi {
        return true;
    }
    // 替换文档：u 为对象且不含任何 $ 运算符键。
    match elem.get("u") {
        Some(Value::Object(map)) => !map.keys().any(|k| k.starts_with('$')),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 测试（032 spec 场景一一对应）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::code_word as code_name;
    use crate::report::Verdict;

    fn decl() -> MongoDeclaration {
        MongoDeclaration {
            product: "MongoDB".to_string(),
            declared_version: "9.0".to_string(),
        }
    }

    fn analyze_raw(raw: &str) -> ModelEnvelope {
        analyze(&parse_input(raw, decl(), &MongoOptions::default()).expect("declaration"))
    }

    fn payload_obj(env: &ModelEnvelope) -> serde_json::Map<String, serde_json::Value> {
        env.payload.as_object().expect("payload object").clone()
    }

    fn finding_codes(env: &ModelEnvelope) -> Vec<MongoCode> {
        payload_obj(env)["findings"]
            .as_array()
            .expect("findings array")
            .iter()
            .map(|f| serde_json::from_value::<MongoCode>(f["code"].clone()).expect("code"))
            .collect()
    }

    fn finding_message(env: &ModelEnvelope, code: MongoCode) -> String {
        payload_obj(env)["findings"]
            .as_array()
            .expect("findings array")
            .iter()
            .find(|f| f["code"].as_str() == Some(code_name(&code).as_str()))
            .map(|f| f["message"].as_str().expect("message").to_string())
            .unwrap_or_default()
    }

    // —— 输入面 ——

    #[test]
    fn canonical_extended_json_types_accepted() {
        let env = analyze_raw(
            r#"{"find":"users","filter":{"status":"active","createdAt":{"$gte":{"$date":{"$numberLong":"1766100000000"}}},"n":{"$numberLong":"42"},"_id":{"$oid":"64b1f0c0a1b2c3d4e5f60708"}},"projection":{"name":1,"email":1,"_id":0},"sort":{"createdAt":{"$numberLong":"-1"}},"limit":50}"#,
        );
        assert_eq!(env.verdict, Verdict::Pass, "{:?}", finding_codes(&env));
        let payload = payload_obj(&env);
        assert_eq!(payload["command"].as_str(), Some("find"));
        assert_eq!(payload["collection"].as_str(), Some("users"));
        assert_eq!(payload["contract_version"].as_str(), Some(CONTRACT_VERSION));
    }

    #[test]
    fn unknown_type_tag_rejected() {
        let env = analyze_raw(r#"{"find":"users","filter":{"x":{"$nonsense":1}},"limit":1}"#);
        assert_eq!(env.verdict, Verdict::Error);
        let codes = finding_codes(&env);
        assert!(codes.contains(&MongoCode::UnknownTypeTag));
    }

    #[test]
    fn unsupported_command_blocked_fail_closed() {
        let env = analyze_raw(r#"{"insert":"t","documents":[]}"#);
        assert_eq!(env.verdict, Verdict::Blocked);
        assert!(finding_codes(&env).contains(&MongoCode::UnsupportedCommand));
        assert_eq!(payload_obj(&env)["command"], "insert");
    }

    #[test]
    fn unsupported_first_command_cannot_be_shadowed_by_supported_key() {
        let env = analyze_raw(
            r#"{"insert":"t","documents":[],"find":"users","filter":{"id":1},"limit":1}"#,
        );
        assert_eq!(env.verdict, Verdict::Blocked);
        assert!(finding_codes(&env).contains(&MongoCode::UnsupportedCommand));
        assert_eq!(payload_obj(&env)["command"], "insert");
    }

    #[test]
    fn malformed_json_error() {
        let env = analyze_raw("not json");
        assert_eq!(env.verdict, Verdict::Error);
        assert!(finding_codes(&env).contains(&MongoCode::InputMalformed));
    }

    #[test]
    fn duplicate_json_object_keys_are_rejected() {
        let env = analyze_raw(r#"{"find":"t","filter":{"x":1,"x":2},"limit":1}"#);
        assert_eq!(env.verdict, Verdict::Error);
        assert!(finding_codes(&env).contains(&MongoCode::InputMalformed));
    }

    #[test]
    fn invalid_find_shapes_are_rejected() {
        for raw in [
            r#"{"find":"users","filter":"bad","limit":10,"projection":{"name":1}}"#,
            r#"{"find":"users","filter":{"status":"active"},"limit":10,"projection":"name"}"#,
            r#"{"find":"users","filter":{"status":"active"},"limit":"10","projection":{"name":1}}"#,
            r#"{"find":42,"filter":{"status":"active"},"limit":10,"projection":{"name":1}}"#,
        ] {
            let env = analyze_raw(raw);
            assert_eq!(env.verdict, Verdict::Error, "{raw}");
            assert!(
                finding_codes(&env).contains(&MongoCode::InputMalformed),
                "{raw}"
            );
        }
    }

    #[test]
    fn aggregate_pipeline_must_be_an_array() {
        for raw in [
            r#"{"aggregate":"events","pipeline":"bad","cursor":{}}"#,
            r#"{"aggregate":"events","cursor":{}}"#,
        ] {
            let env = analyze_raw(raw);
            assert_eq!(env.verdict, Verdict::Error, "{raw}");
            assert!(
                finding_codes(&env).contains(&MongoCode::InputMalformed),
                "{raw}"
            );
        }
    }

    #[test]
    fn non_object_request_error() {
        let env = analyze_raw("[1,2,3]");
        assert_eq!(env.verdict, Verdict::Error);
    }

    #[test]
    fn empty_declaration_is_usage_error_not_report() {
        let e = parse_input(
            r#"{"find":"t","limit":1}"#,
            MongoDeclaration {
                product: String::new(),
                declared_version: "9.0".to_string(),
            },
            &MongoOptions::default(),
        )
        .expect_err("empty product");
        assert_eq!(e.code, crate::envelope::code::EMPTY_DECLARATION);
    }

    #[test]
    fn oversized_input_error() {
        let raw = format!(
            r#"{{"find":"t","filter":{{}},"limit":1,"pad":"{}"}}"#,
            "x".repeat(70 * 1024)
        );
        let input = parse_input(&raw, decl(), &MongoOptions::default()).expect("declaration");
        assert!(matches!(
            &input.request,
            MongoRequest::Invalid { code, .. } if *code == MongoInvalidCode::TooLarge
        ));
    }

    // —— 运算符键是正常词汇 ——

    #[test]
    fn operator_keys_never_flagged_as_injection() {
        let env = analyze_raw(
            r#"{"find":"users","filter":{"name":{"$ne":null}},"limit":10,"projection":{"name":1}}"#,
        );
        assert_eq!(env.verdict, Verdict::Pass, "{:?}", finding_codes(&env));
    }

    // —— SERVER_SIDE_JS ——

    #[test]
    fn where_fires_server_side_js() {
        let env =
            analyze_raw(r#"{"find":"users","filter":{"$where":"this.emailVerified === false"}}"#);
        assert_eq!(env.verdict, Verdict::Blocked);
        assert!(finding_codes(&env).contains(&MongoCode::ServerSideJs));
    }

    #[test]
    fn function_in_aggregation_fires_js() {
        let env = analyze_raw(
            r#"{"aggregate":"users","pipeline":[{"$addFields":{"hit":{"$function":{"body":"function(u){return u}","args":["$name"],"lang":"js"}}}},{"$limit":10}],"cursor":{}}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::ServerSideJs));
        // $addFields 不限字段面：另有 FIELD_EXPOSURE；$limit 终结不触发无界聚合。
        assert_eq!(finding_codes(&env).len(), 2);
        assert!(finding_codes(&env).contains(&MongoCode::FieldExposure));
        assert!(!finding_codes(&env).contains(&MongoCode::UnboundedAggregation));
    }

    #[test]
    fn plain_aggregation_no_js() {
        let env = analyze_raw(
            r#"{"aggregate":"users","pipeline":[{"$addFields":{"hit":{"$eq":["$name","root"]}}},{"$limit":10}],"cursor":{}}"#,
        );
        assert!(!finding_codes(&env).contains(&MongoCode::ServerSideJs));
    }

    #[test]
    fn map_reduce_is_js_surface() {
        let env = analyze_raw(
            r#"{"mapReduce":"orders","map":"function(){}","reduce":"function(){}","out":"totals"}"#,
        );
        assert_eq!(env.verdict, Verdict::Blocked);
        assert!(finding_codes(&env).contains(&MongoCode::ServerSideJs));
    }

    // —— UNBOUNDED_FIND ——

    #[test]
    fn missing_limit_fires() {
        let env = analyze_raw(r#"{"find":"logs","filter":{}}"#);
        assert!(finding_codes(&env).contains(&MongoCode::UnboundedFind));
    }

    #[test]
    fn limit_zero_fires() {
        let env = analyze_raw(
            r#"{"find":"audit","filter":{"path":{"$regex":"^/etc/"}},"limit":0,"projection":{"path":1}}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::UnboundedFind));
        // 前缀正则：无 FULL_SCAN_SHAPE。
        assert!(!finding_codes(&env).contains(&MongoCode::FullScanShape));
    }

    #[test]
    fn canonical_number_int_zero_limit_fires() {
        let env = analyze_raw(
            r#"{"find":"audit","filter":{"status":"active"},"limit":{"$numberInt":"0"},"projection":{"status":1}}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::UnboundedFind));
    }

    #[test]
    fn bounded_find_passes() {
        let env = analyze_raw(
            r#"{"find":"users","filter":{"status":"active"},"limit":50,"sort":{"_id":1},"projection":{"name":1,"email":1,"_id":0}}"#,
        );
        assert_eq!(env.verdict, Verdict::Pass, "{:?}", finding_codes(&env));
    }

    #[test]
    fn wire_database_metadata_is_allowed_only_at_command_root() {
        let command =
            analyze_raw(r#"{"find":"users","filter":{"status":"active"},"limit":1,"$db":"app"}"#);
        assert!(!finding_codes(&command).contains(&MongoCode::UnknownTypeTag));
        assert!(!finding_codes(&command).contains(&MongoCode::InputMalformed));

        let nested = analyze_raw(r#"{"find":"users","filter":{"$db":"app"},"limit":1}"#);
        assert!(finding_codes(&nested).contains(&MongoCode::UnknownTypeTag));

        let malformed = analyze_raw(r#"{"find":"users","filter":{},"limit":1,"$db":7}"#);
        assert_eq!(malformed.verdict, Verdict::Error);
        assert!(finding_codes(&malformed).contains(&MongoCode::InputMalformed));
    }

    #[test]
    fn unsigned_limit_outside_signed_range_is_rejected() {
        for raw in [
            r#"{"find":"users","filter":{},"limit":18446744073709551615}"#,
            r#"{"aggregate":"users","pipeline":[{"$limit":18446744073709551615}],"cursor":{}}"#,
            r#"{"aggregate":"users","pipeline":[{"$limit":0}],"cursor":{}}"#,
            r#"{"aggregate":"users","pipeline":[{"$limit":1.5}],"cursor":{}}"#,
        ] {
            let env = analyze_raw(raw);
            assert_eq!(env.verdict, Verdict::Error, "accepted {raw}");
            assert!(
                finding_codes(&env).contains(&MongoCode::InputMalformed),
                "{raw}: {:?}",
                finding_codes(&env)
            );
        }
    }

    // —— FULL_SCAN_SHAPE ——

    #[test]
    fn unanchored_case_insensitive_regex_fires() {
        let env = analyze_raw(
            r#"{"find":"audit","filter":{"path":{"$regex":"secret","$options":"i"}},"limit":0}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::FullScanShape));
    }

    #[test]
    fn regular_expression_value_checked() {
        let env = analyze_raw(
            r#"{"find":"audit","filter":{"path":{"$regularExpression":{"pattern":"secret","options":"i"}}},"limit":1,"projection":{"path":1}}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::FullScanShape));
    }

    #[test]
    fn empty_filter_fires_shape() {
        let env = analyze_raw(r#"{"find":"logs","filter":{},"limit":1,"projection":{"x":1}}"#);
        assert!(finding_codes(&env).contains(&MongoCode::FullScanShape));
    }

    #[test]
    fn missing_filter_fires_shape() {
        let env = analyze_raw(r#"{"find":"logs","limit":10,"projection":{"x":1}}"#);
        assert!(finding_codes(&env).contains(&MongoCode::FullScanShape));
    }

    // —— AGGREGATION_FAN_OUT ——

    #[test]
    fn empty_subpipeline_lookup_fires() {
        let env = analyze_raw(
            r#"{"aggregate":"users","pipeline":[{"$lookup":{"from":"orders","pipeline":[],"as":"orders"}}],"cursor":{}}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::AggregationFanOut));
    }

    #[test]
    fn lookup_let_without_pipeline_reference_fires() {
        let env = analyze_raw(
            r#"{"aggregate":"users","pipeline":[{"$lookup":{"from":"orders","let":{"userId":"$_id"},"pipeline":[{"$match":{"status":"open"}}],"as":"orders"}},{"$limit":10}],"cursor":{}}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::AggregationFanOut));
    }

    #[test]
    fn lookup_let_with_pipeline_reference_passes() {
        let env = analyze_raw(
            r#"{"aggregate":"users","pipeline":[{"$lookup":{"from":"orders","let":{"userId":"$_id"},"pipeline":[{"$match":{"$expr":{"$eq":["$userId","$$userId"]}}}],"as":"orders"}},{"$limit":10}],"cursor":{}}"#,
        );
        assert!(!finding_codes(&env).contains(&MongoCode::AggregationFanOut));
    }

    #[test]
    fn delimited_lookup_passes() {
        let env = analyze_raw(
            r#"{"aggregate":"users","pipeline":[{"$match":{"_id":{"$oid":"64b1f0c0a1b2c3d4e5f60708"}}},{"$limit":1},{"$lookup":{"from":"orders","localField":"_id","foreignField":"userId","as":"orders"}}],"cursor":{}}"#,
        );
        assert!(!finding_codes(&env).contains(&MongoCode::AggregationFanOut));
    }

    #[test]
    fn graphlookup_without_maxdepth_fires() {
        let env = analyze_raw(
            r#"{"aggregate":"employees","pipeline":[{"$match":{"_id":{"$oid":"64b1f0c0a1b2c3d4e5f60708"}}},{"$graphLookup":{"from":"employees","startWith":"$managerId","connectFromField":"managerId","connectToField":"_id","as":"chain"}}],"cursor":{}}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::AggregationFanOut));
    }

    // —— UNBOUNDED_AGGREGATION ——

    #[test]
    fn pipeline_without_terminal_limit_fires() {
        let env = analyze_raw(
            r#"{"aggregate":"events","pipeline":[{"$sort":{"ts":{"$numberLong":"-1"}}}],"cursor":{"batchSize":10000},"allowDiskUse":true}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::UnboundedAggregation));
    }

    #[test]
    fn empty_aggregation_pipeline_is_unbounded() {
        let env = analyze_raw(r#"{"aggregate":"events","pipeline":[],"cursor":{}}"#);
        assert!(finding_codes(&env).contains(&MongoCode::UnboundedAggregation));
    }

    #[test]
    fn terminal_finite_sample_bounds_aggregation() {
        let env = analyze_raw(
            r#"{"aggregate":"events","pipeline":[{"$sample":{"size":10}}],"cursor":{}}"#,
        );
        assert!(!finding_codes(&env).contains(&MongoCode::UnboundedAggregation));
    }

    #[test]
    fn sample_without_finite_size_does_not_bound_aggregation() {
        let env = analyze_raw(r#"{"aggregate":"events","pipeline":[{"$sample":{}}],"cursor":{}}"#);
        assert!(finding_codes(&env).contains(&MongoCode::UnboundedAggregation));
    }

    #[test]
    fn bounded_aggregation_passes() {
        let env = analyze_raw(
            r#"{"aggregate":"events","pipeline":[{"$match":{"ts":{"$gte":{"$date":{"$numberLong":"1766100000000"}}}},{"$sort":{"ts":-1}},{"$limit":100}],"cursor":{}}"#,
        );
        assert!(!finding_codes(&env).contains(&MongoCode::UnboundedAggregation));
    }

    #[test]
    fn facet_subpipeline_stages_are_validated_as_stages() {
        let env = analyze_raw(
            r#"{"aggregate":"t","pipeline":[{"$facet":{"a":[{"$limit":1}]}}],"cursor":{}}"#,
        );
        assert_ne!(env.verdict, Verdict::Error, "{:?}", finding_codes(&env));
        assert!(!finding_codes(&env).contains(&MongoCode::UnknownTypeTag));
    }

    // —— WRITE_ALL_DOCS ——

    #[test]
    fn malformed_update_and_delete_arrays_are_rejected() {
        for body in [
            r#"{"update":"items","updates":null}"#,
            r#"{"update":"items"}"#,
            r#"{"update":"items","updates":[null]}"#,
            r#"{"update":"items","updates":[{"q":{},"u":null}]}"#,
            r#"{"update":"items","updates":[{"q":{},"u":[{}]}]}"#,
            r#"{"delete":"items","deletes":"bad"}"#,
            r#"{"delete":"items","deletes":[{"q":{}}]}"#,
            r#"{"delete":"items","deletes":[{"q":null,"limit":1}]}"#,
        ] {
            let env = analyze_raw(body);
            assert_eq!(env.verdict, Verdict::Error, "{body}");
            assert!(
                finding_codes(&env).contains(&MongoCode::InputMalformed),
                "{body}: {:?}",
                finding_codes(&env)
            );
        }
    }

    #[test]
    fn update_pipeline_stages_use_stage_vocabulary() {
        let env = analyze_raw(
            r#"{"update":"items","updates":[{"q":{"_id":1},"u":[{"$match":{"x":1}}]}]}"#,
        );
        assert_ne!(env.verdict, Verdict::Error, "{:?}", finding_codes(&env));
        assert!(!finding_codes(&env).contains(&MongoCode::UnknownTypeTag));
    }

    #[test]
    fn count_and_distinct_validate_required_fields_and_query_shape() {
        for raw in [
            r#"{"count":17,"query":42}"#,
            r#"{"count":"items","query":42}"#,
            r#"{"count":"","query":{}}"#,
            r#"{"distinct":17,"key":"status"}"#,
            r#"{"distinct":"items","key":17}"#,
            r#"{"distinct":"items","key":"status","query":[]}"#,
            r#"{"distinct":"items","key":""}"#,
        ] {
            let env = analyze_raw(raw);
            assert_eq!(
                env.verdict,
                Verdict::Error,
                "{raw}: {:?}",
                finding_codes(&env)
            );
            assert!(
                finding_codes(&env).contains(&MongoCode::InputMalformed),
                "{raw}: {:?}",
                finding_codes(&env)
            );
        }
        for raw in [
            r#"{"count":"items"}"#,
            r#"{"distinct":"items","key":"status"}"#,
        ] {
            let env = analyze_raw(raw);
            assert_ne!(env.verdict, Verdict::Error, "optional query: {raw}");
        }
    }

    #[test]
    fn update_all_documents_fires() {
        let env = analyze_raw(
            r#"{"update":"subscriptions","updates":[{"q":{},"u":{"$set":{"autoRenew":true}},"multi":true}]}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::WriteAllDocs));
    }

    #[test]
    fn delete_all_documents_fires() {
        let env = analyze_raw(r#"{"delete":"sessions","deletes":[{"q":{},"limit":0}]}"#);
        assert!(finding_codes(&env).contains(&MongoCode::WriteAllDocs));
    }

    #[test]
    fn canonical_number_int_delete_all_documents_fires() {
        let env =
            analyze_raw(r#"{"delete":"sessions","deletes":[{"q":{},"limit":{"$numberInt":"0"}}]}"#);
        assert!(finding_codes(&env).contains(&MongoCode::WriteAllDocs));
    }

    #[test]
    fn update_by_id_passes() {
        let env = analyze_raw(
            r#"{"update":"subscriptions","updates":[{"q":{"_id":{"$oid":"64b1f0c0a1b2c3d4e5f60708"}},"u":{"$set":{"status":"closed"}}}]}"#,
        );
        assert!(!finding_codes(&env).contains(&MongoCode::WriteAllDocs));
    }

    // —— FIELD_EXPOSURE ——

    #[test]
    fn find_without_projection_fires() {
        let env = analyze_raw(r#"{"find":"patients","filter":{"mrn":"M-1024"},"limit":1}"#);
        assert!(finding_codes(&env).contains(&MongoCode::FieldExposure));
    }

    #[test]
    fn empty_projection_fires_field_exposure() {
        let env = analyze_raw(
            r#"{"find":"patients","filter":{"mrn":"M-1024"},"projection":{},"limit":1}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::FieldExposure));
    }

    #[test]
    fn projection_passes() {
        let env = analyze_raw(
            r#"{"find":"patients","filter":{"mrn":"M-1024"},"projection":{"name":1,"mrn":1,"_id":0},"limit":1}"#,
        );
        assert!(!finding_codes(&env).contains(&MongoCode::FieldExposure));
    }

    #[test]
    fn group_limits_fields() {
        let env = analyze_raw(
            r#"{"aggregate":"employees","pipeline":[{"$group":{"_id":"$dept","n":{"$sum":1}}},{"$limit":100}],"cursor":{}}"#,
        );
        assert!(!finding_codes(&env).contains(&MongoCode::FieldExposure));
    }

    // —— AGGREGATION_WRITE_STAGE ——

    #[test]
    fn out_stage_fires() {
        let env = analyze_raw(
            r#"{"aggregate":"users","pipeline":[{"$match":{}},{"$out":{"db":"prod","coll":"users_backup"}}],"cursor":{}}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::AggregationWriteStage));
    }

    #[test]
    fn merge_stage_fires() {
        let env = analyze_raw(
            r#"{"aggregate":"users","pipeline":[{"$merge":{"into":"users"}}],"cursor":{}}"#,
        );
        assert!(finding_codes(&env).contains(&MongoCode::AggregationWriteStage));
    }

    // —— PRIVILEGED_META_STAGE ——

    #[test]
    fn current_op_fires() {
        let env = analyze_raw(r#"{"aggregate":1,"pipeline":[{"$currentOp":{}}],"cursor":{}}"#);
        assert!(finding_codes(&env).contains(&MongoCode::PrivilegedMetaStage));
        assert!(finding_codes(&env).contains(&MongoCode::FieldExposure));
    }

    #[test]
    fn count_stage_passes_meta() {
        let env = analyze_raw(r#"{"aggregate":"orders","pipeline":[{"$count":"n"}],"cursor":{}}"#);
        assert!(!finding_codes(&env).contains(&MongoCode::PrivilegedMetaStage));
        assert_eq!(env.verdict, Verdict::Pass, "{:?}", finding_codes(&env));
    }

    // —— 边界声明 ——

    #[test]
    fn messages_make_no_execution_claims() {
        let env =
            analyze_raw(r#"{"find":"audit","filter":{"path":{"$regex":"secret"}},"limit":0}"#);
        for f in finding_codes(&env) {
            let msg = finding_message(&env, f).to_lowercase();
            assert!(!msg.is_empty(), "finding {f:?} must carry a message");
            assert!(!msg.contains("collscan"), "no plan claims: {msg}");
            assert!(!msg.contains("will use"), "no index claims: {msg}");
        }
    }

    // —— 外壳承载 ——

    #[test]
    fn envelope_fields_correct() {
        let env = analyze_raw(r#"{"find":"logs","filter":{}}"#);
        assert_eq!(env.model, crate::envelope::ModelKind::Mongodb);
        assert_eq!(env.evidence, EvidenceCategory::StaticRequest);
        assert_eq!(env.verdict, Verdict::Blocked);
        assert_eq!(env.contract_version, crate::envelope::CONTRACT_VERSION);
        assert_eq!(env.product, "MongoDB");
        assert_eq!(env.declared_version, "9.0");
    }

    #[test]
    fn payload_contract_version_is_model_local() {
        let env = analyze_raw(r#"{"count":"t"}"#);
        assert_eq!(
            payload_obj(&env)["contract_version"].as_str(),
            Some(CONTRACT_VERSION)
        );
    }
}
