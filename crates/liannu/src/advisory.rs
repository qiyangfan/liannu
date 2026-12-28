//! 规则框架与审核结果（004，ADR-0019~0021；017 扩充性能包与阈值）。
//!
//! 一次解析，全部规则共用一份结构索引（复用 003 的归属表与画像指标）；每条规则是
//! 「索引 → 问题项清单」的纯函数。审核结果与安全结论在数据结构上分开：advisories
//! 永不进入判定报告、永不改变 verdict（唯一例外：内容扫描里默认为拦截的攻击信号）。
//!
//! 性能包（PERF）的 39 个输出编号按 `v2.0.0` 运行时注册表兼容基线编号；004 归档
//! 规划清单里冲突的旧编号映射到 `.039`/`.040`，交叉表见 `docs/rules.md` 与
//! ADR-0079。总内置规则 217 条。

mod perf;

use serde::{Deserialize, Serialize};

use crate::catalog::Catalog;
use crate::report::Params;

/// 规则包七类（编号前缀即包标识）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RulePack {
    Sem,
    Ddl,
    Mig,
    Perf,
    Sty,
    Ana,
    Cnt,
}

impl RulePack {
    pub fn prefix(self) -> &'static str {
        match self {
            RulePack::Sem => "SEM",
            RulePack::Ddl => "DDL",
            RulePack::Mig => "MIG",
            RulePack::Perf => "PERF",
            RulePack::Sty => "STY",
            RulePack::Ana => "ANA",
            RulePack::Cnt => "CNT",
        }
    }
}

/// 审核级别三档加停用（由策略承载；默认级别在元数据里）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdvisoryLevel {
    Error,
    Warning,
    Hint,
}

/// 修正类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FixCategory {
    None,
    Safe,
    Unsafe,
}

/// 修法的精确表示（021 autofix）：原文字节区间与替换文本；安全级沿用注册表的
/// 修正类别。字节偏移由 engine 的字符表从解析器行列换算（坑册 #27：解析器
/// 只有行列、按字符计），不经过二次字符串搜索。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct FixDetail {
    /// 替换起点（原文字节偏移，UTF-8 边界对齐）。
    pub start_byte: u64,
    /// 替换终点（排他）。
    pub end_byte: u64,
    /// 替换文本。
    pub replacement: String,
    /// 安全级：safe 默认应用；unsafe 只在报告出现并需显式开启才应用。
    pub safety: FixCategory,
}

/// 修法草稿的区间（021；解析侧产出）：解析器行列（1 起、按字符计），
/// 字节化在 engine 的字符表完成。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftSpan {
    /// 起点行列 (line, column)，1 起按字符计。
    pub start: (u64, u64),
    /// 终点行列（排他），1 起按字符计。
    pub end: (u64, u64),
    /// 替换文本。
    pub replacement: String,
    /// 安全级。
    pub safety: FixCategory,
}

/// 修法草稿（021）：token 级扫描产出（parse/fix_scan），advisory 合并后
/// 成为 Advisory.fix。解析器无关的纯数据；行列区间未经字节化时 fix 为 None。
#[derive(Debug, Clone, PartialEq)]
pub struct FixDraft {
    pub rule: &'static str,
    pub statement: usize,
    pub message: String,
    pub params: Params,
    pub suggestion: Option<String>,
    pub fix: Option<DraftSpan>,
}

/// 单条规则的判定执行体：把该规则的产出并入 out（依赖缺位时写 skipped）。
/// 元数据表直接持有它，注册面与实现面由编译器强制一致（P1-2：不再有并列
/// 的字符串白名单与分派 match）。
pub(crate) type RuleRun =
    fn(&RuleMetadata, &RuleRunCtx<'_>, &mut Vec<Advisory>, &mut Vec<SkippedRule>);

/// 判定执行上下文：各包实现共用的输入面（run_advisories 构造一次）。
pub(crate) struct RuleRunCtx<'a> {
    pub dialect: crate::dialect::Dialect,
    pub statements: &'a [&'a crate::model::StatementModel],
    /// 语义包产出（SEM 直出结果，归属表承载）。
    pub semantic: &'a [crate::semantic::SemanticFinding],
    /// 修法草稿（SEM.005 / STY.013 走草稿通道）。
    pub drafts: &'a [Advisory],
    pub catalog: Option<&'a Catalog>,
    pub options: &'a AdvisoryOptions,
    pub profile: &'a crate::profile::Profile,
    /// 内容扫描产出（CNT 消费；已按规则分好区）。
    pub content_findings: &'a [Advisory],
}

/// 规则元数据（`liannu rules` 导出的就是这份；004 任务 1.3；017 增列完整性依赖）。
#[derive(Clone, Serialize, schemars::JsonSchema)]
pub struct RuleMetadata {
    pub id: &'static str,
    pub pack: RulePack,
    /// 默认级别（策略可调；「严重」的门槛不放宽）。
    pub default_level: AdvisoryLevel,
    /// 目录依赖（无 / 目录 / 角色）。
    pub requires_catalog: bool,
    /// 列完整性依赖：相关表的列清单与类型必须完整才判（017 规格）。
    pub requires_column_completeness: bool,
    /// 索引完整性依赖：相关表的索引清单必须声明完整才判（017 D3）。
    pub requires_index_completeness: bool,
    pub fix_category: FixCategory,
    pub description: &'static str,
    /// 判定执行体；None = 注册未实现（剪刀差由指针有无承载，不再另有白名单）。
    /// JSON 导出只看 [`Self::implemented`]，函数指针不序列化。
    #[serde(skip)]
    pub(crate) run: Option<RuleRun>,
}

impl RuleMetadata {
    /// 规则是否已有判定实现（false 时 JSON 导出省略该字段，避免下游消费
    /// 未实现规则的产出承诺）。派生自 `run.is_some()`，与注册面不可能漂移。
    pub fn implemented(&self) -> bool {
        self.run.is_some()
    }
}

/// 一条审核问题项（沿用 001 问题项的字段结构；017 增可选位置）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Advisory {
    pub rule: &'static str,
    pub level: AdvisoryLevel,
    pub message: String,
    pub statement: usize,
    /// 可信源码范围（行列换算字节偏移后回填；取不到可信范围时省略）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::report::Span>,
    pub params: Params,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
    /// 可自动应用的修法（021；无修法的规则省略该字段）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<FixDetail>,
}

impl crate::report::Located for Advisory {
    fn location_mut(&mut self) -> &mut Option<crate::report::Span> {
        &mut self.location
    }
}

/// 依赖缺位的规则逐条列明（不静默跳过；004 任务 1.9；017 D5）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct SkippedRule {
    pub rule: &'static str,
    pub missing: &'static str,
}

/// skipped 原因词表（稳定值）：目录缺位 / 相关表列不完整 / 索引清单不完整。
pub(crate) const MISSING_CATALOG: &str = "catalog";
pub(crate) const MISSING_COLUMNS: &str = "columns_complete";
pub(crate) const MISSING_INDEXES: &str = "indexes_complete";

/// 审核结果（004 任务 1.5：与判定报告分开；永不改变 verdict）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, schemars::JsonSchema)]
pub struct AdvisoryReport {
    pub contract_version: &'static str,
    pub advisories: Vec<Advisory>,
    pub skipped_rules: Vec<SkippedRule>,
}

/// 性能阈值枚举（序列化名对应 PERF 编号；未知编号在类型上不可表达，017 D4）。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
pub enum PerfThreshold {
    #[serde(rename = "PERF.005")]
    InList,
    #[serde(rename = "PERF.010")]
    Offset,
    #[serde(rename = "PERF.020")]
    SubqueryDepth,
    #[serde(rename = "PERF.032")]
    ComplexityScore,
    #[serde(rename = "PERF.036")]
    InsertRows,
    #[serde(rename = "PERF.038")]
    BaseTables,
}

impl PerfThreshold {
    /// 内置默认值（严格大于才触发；017 D4 表格）。
    pub fn default_value(self) -> i64 {
        match self {
            PerfThreshold::InList => 100,
            PerfThreshold::Offset => 10_000,
            PerfThreshold::SubqueryDepth => 3,
            PerfThreshold::ComplexityScore => 15,
            PerfThreshold::InsertRows => 1_000,
            PerfThreshold::BaseTables => 10,
        }
    }
}

/// 内置规则的元数据清单（与 docs/rules.md 同源；`liannu rules` 导出）。
pub fn builtin_rules() -> &'static [RuleMetadata] {
    RULES
}

/// 元数据条目构造宏：编号、包、默认级别、目录依赖、列完整性、索引完整性、
/// 修正类别、说明；带第 9 参时该规则有判定实现（函数指针进注册表）。
macro_rules! rule {
    ($id:literal, $pack:ident, $level:ident, $cat:literal, $col:literal, $idx:literal, $fix:ident, $desc:literal) => {
        RuleMetadata {
            id: $id,
            pack: RulePack::$pack,
            default_level: AdvisoryLevel::$level,
            requires_catalog: $cat,
            requires_column_completeness: $col,
            requires_index_completeness: $idx,
            fix_category: FixCategory::$fix,
            description: $desc,
            run: None,
        }
    };
    ($id:literal, $pack:ident, $level:ident, $cat:literal, $col:literal, $idx:literal, $fix:ident, $desc:literal, $run:expr) => {
        RuleMetadata {
            id: $id,
            pack: RulePack::$pack,
            default_level: AdvisoryLevel::$level,
            requires_catalog: $cat,
            requires_column_completeness: $col,
            requires_index_completeness: $idx,
            fix_category: FixCategory::$fix,
            description: $desc,
            run: Some($run),
        }
    };
}

/// （元数据条目的第 9 参即判定执行体，implemented 由 run.is_some() 派生。）
use perf::run_perf;

pub static RULES: &[RuleMetadata] = &[
    // ── 语义包（SEM，15 条；003 交付检查本身）──
    rule!(
        "SEM.001",
        Sem,
        Error,
        true,
        false,
        false,
        None,
        "表不在目录里",
        run_sem
    ),
    rule!(
        "SEM.002",
        Sem,
        Error,
        true,
        false,
        false,
        None,
        "列不在所属表里（含增删改语句的目标列）",
        run_sem
    ),
    rule!(
        "SEM.003",
        Sem,
        Error,
        true,
        false,
        false,
        None,
        "列有歧义",
        run_sem
    ),
    rule!(
        "SEM.004",
        Sem,
        Error,
        true,
        false,
        false,
        None,
        "未分组的非聚合列（宽松方言降为警告）"
    ),
    rule!(
        "SEM.005",
        Sem,
        Error,
        false,
        false,
        false,
        Unsafe,
        "DISTINCT 的排序项不在选择列表（只在不要求排序列必须在选择列表的方言里报）",
        run_sem
    ),
    rule!(
        "SEM.006",
        Sem,
        Error,
        false,
        false,
        false,
        None,
        "集合运算列数不同"
    ),
    rule!(
        "SEM.007",
        Sem,
        Warning,
        true,
        false,
        false,
        None,
        "集合运算同位置类型族不相容"
    ),
    rule!(
        "SEM.008",
        Sem,
        Error,
        false,
        false,
        false,
        None,
        "排序或分组序号越界，或该方言不支持分组序号"
    ),
    rule!(
        "SEM.009",
        Sem,
        Error,
        false,
        false,
        false,
        None,
        "HAVING 引用了既非聚合也非分组的列（宽松方言降为警告）"
    ),
    rule!(
        "SEM.010",
        Sem,
        Warning,
        true,
        false,
        false,
        None,
        "比较两侧类型族不相容"
    ),
    rule!(
        "SEM.011",
        Sem,
        Error,
        false,
        false,
        false,
        None,
        "聚合套聚合"
    ),
    rule!(
        "SEM.012",
        Sem,
        Error,
        false,
        false,
        false,
        None,
        "已登记参数个数的函数被传错个数"
    ),
    rule!(
        "SEM.013",
        Sem,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "CTE 定义了没被引用",
        run_sem
    ),
    rule!(
        "SEM.014",
        Sem,
        Error,
        false,
        false,
        false,
        None,
        "引用了不存在的别名"
    ),
    rule!(
        "SEM.015",
        Sem,
        Error,
        false,
        false,
        false,
        None,
        "ON 引用了不参与连接的来源"
    ),
    // ── 建表规范包（DDL，50 条）──
    rule!(
        "DDL.001",
        Ddl,
        Error,
        false,
        false,
        false,
        None,
        "建表没有主键"
    ),
    rule!(
        "DDL.002",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "主键不是整型（或方言里的等价短键）"
    ),
    rule!(
        "DDL.003",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "列没有注释"
    ),
    rule!(
        "DDL.004",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "表没有注释"
    ),
    rule!(
        "DDL.005",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "时间戳列不带时区（PostgreSQL 用 timestamp 而不是 timestamptz）"
    ),
    rule!(
        "DDL.006",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "金额列用浮点类型（FLOAT、DOUBLE）"
    ),
    rule!(
        "DDL.007",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "主键或连接键用文本、大字段类型"
    ),
    rule!(
        "DDL.008",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "用 CHAR 定长类型"
    ),
    rule!(
        "DDL.009",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "用 ENUM 或 SET 类型"
    ),
    rule!(
        "DDL.010",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "外键列上没有索引（建表语句里直接判；改表加外键的写法要有目录才判）"
    ),
    rule!(
        "DDL.011",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "二级索引数量超过阈值（默认 10）"
    ),
    rule!(
        "DDL.012",
        Ddl,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "索引名不符合前缀约定（普通索引 idx_、唯一索引 uk_）"
    ),
    rule!(
        "DDL.013",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "索引建在低区分度列上（布尔、状态、性别一类）"
    ),
    rule!(
        "DDL.014",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "冗余索引：单列索引是某复合索引的最左前缀"
    ),
    rule!(
        "DDL.015",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "在大字段上建无前缀的索引"
    ),
    rule!(
        "DDL.016",
        Ddl,
        Error,
        false,
        false,
        false,
        None,
        "疑似明文密码列"
    ),
    rule!(
        "DDL.017",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "名字像个人信息的列没有注释也没有标签"
    ),
    rule!(
        "DDL.018",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "时间列没有默认值"
    ),
    rule!(
        "DDL.019",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "自增或序列主键用小整数（INT 而不是 BIGINT）"
    ),
    rule!(
        "DDL.020",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "PostgreSQL 用 serial 而不用 identity"
    ),
    rule!(
        "DDL.021",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "列名或表名是保留字"
    ),
    rule!(
        "DDL.022",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "标识符含大写字母或特殊字符（需要加引号才能引用）"
    ),
    rule!(
        "DDL.023",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "标识符超过方言的长度上限"
    ),
    rule!(
        "DDL.024",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "列名没有含义（col1、field1、abc 一类）"
    ),
    rule!(
        "DDL.025",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "表名带系统前缀（pg_、sys_、sqlite_ 一类）"
    ),
    rule!(
        "DDL.026",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "PostgreSQL 用 VARCHAR(n) 限长（建议 text 加 CHECK 约束）"
    ),
    rule!(
        "DDL.027",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "定点数没写精度（DECIMAL 不带参数）"
    ),
    rule!(
        "DDL.028",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "布尔语义的列名不带 is_ 或 has_ 前缀"
    ),
    rule!(
        "DDL.029",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "约束没有显式命名（CHECK、唯一、外键）"
    ),
    rule!(
        "DDL.030",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "外键带级联删除或级联更新"
    ),
    rule!(
        "DDL.031",
        Ddl,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "字符集或排序规则没有显式声明"
    ),
    rule!(
        "DDL.032",
        Ddl,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "存储引擎没有显式声明"
    ),
    rule!(
        "DDL.033",
        Ddl,
        Error,
        false,
        false,
        false,
        None,
        "默认值与列类型不相容（字面量无法按该方言的规则转换）"
    ),
    rule!(
        "DDL.034",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "非空列没有默认值，也不是自增列、主键或带默认值的时间列"
    ),
    rule!(
        "DDL.035",
        Ddl,
        Error,
        false,
        false,
        false,
        None,
        "同一列在建表语句里定义了两次"
    ),
    rule!(
        "DDL.036",
        Ddl,
        Hint,
        false,
        false,
        false,
        Safe,
        "主键列显式写成允许为空"
    ),
    rule!(
        "DDL.037",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "表没有创建时间、更新时间一类的审计列"
    ),
    rule!(
        "DDL.038",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "大字段与主表放在一起（单表的大字段列超过阈值）"
    ),
    rule!(
        "DDL.039",
        Ddl,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "建表、建索引、建视图不带 schema 限定"
    ),
    rule!(
        "DDL.040",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "单表列数超过阈值（默认 50）"
    ),
    rule!(
        "DDL.041",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "CHECK 约束恒真或恒假"
    ),
    rule!(
        "DDL.042",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "唯一键里含可为空的列（多个空值的行为因方言而异）"
    ),
    rule!(
        "DDL.043",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "列名以时间结尾却用整数或字符类型存储"
    ),
    rule!(
        "DDL.044",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "用触发器实现业务逻辑"
    ),
    rule!(
        "DDL.045",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "使用外键约束（约定「不建外键、靠程序保证」的团队才启用；默认停用）"
    ),
    rule!(
        "DDL.046",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "列注释是占位文字（「无」「待定」「todo」）"
    ),
    rule!(
        "DDL.047",
        Ddl,
        Warning,
        false,
        false,
        false,
        None,
        "随机字符串（如 UUID）作聚簇主键"
    ),
    rule!(
        "DDL.048",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "同一张表的索引、约束与列重名"
    ),
    rule!(
        "DDL.049",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "同一张表里混用多种字符集"
    ),
    rule!(
        "DDL.050",
        Ddl,
        Hint,
        false,
        false,
        false,
        None,
        "复合主键的列数超过阈值（默认 3）"
    ),
    // ── 迁移安全包（MIG，50 条；默认停用，声明迁移文件范围后启用）──
    rule!(
        "MIG.001",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "删除表",
        run_mig
    ),
    rule!("MIG.002", Mig, Error, false, false, false, None, "删除列"),
    rule!("MIG.003", Mig, Error, false, false, false, None, "改列名"),
    rule!("MIG.004", Mig, Error, false, false, false, None, "改表名"),
    rule!(
        "MIG.005",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "改列类型，或收窄精度与长度"
    ),
    rule!(
        "MIG.006",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "把可为空的列改成非空"
    ),
    rule!(
        "MIG.007",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "新增非空且没有默认值的列"
    ),
    rule!(
        "MIG.008",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "新增带默认值的列（旧版本会重写整表）"
    ),
    rule!(
        "MIG.009",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "新增唯一约束或唯一索引（非并发方式）"
    ),
    rule!(
        "MIG.010",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "新增主键"
    ),
    rule!(
        "MIG.011",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "新增外键约束没有带 NOT VALID"
    ),
    rule!(
        "MIG.012",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "新增 CHECK 约束没有带 NOT VALID"
    ),
    rule!(
        "MIG.013",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "普通方式建索引，没有带 CONCURRENTLY"
    ),
    rule!(
        "MIG.014",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "在事务里并发建索引"
    ),
    rule!(
        "MIG.015",
        Mig,
        Hint,
        false,
        false,
        false,
        None,
        "删除索引没有并发"
    ),
    rule!(
        "MIG.016",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "删除主键"
    ),
    rule!(
        "MIG.017",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "删除外键约束"
    ),
    rule!(
        "MIG.018",
        Mig,
        Hint,
        false,
        false,
        false,
        None,
        "去掉非空约束"
    ),
    rule!(
        "MIG.019",
        Mig,
        Hint,
        false,
        false,
        false,
        None,
        "删除默认值"
    ),
    rule!(
        "MIG.020",
        Mig,
        Hint,
        false,
        false,
        false,
        None,
        "改列的默认值"
    ),
    rule!(
        "MIG.021",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "清空表（TRUNCATE）"
    ),
    rule!(
        "MIG.022",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "迁移里不带 WHERE 的 UPDATE 或 DELETE"
    ),
    rule!(
        "MIG.023",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "删除数据库或 schema"
    ),
    rule!(
        "MIG.024",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "删除视图、函数、触发器、序列、类型、扩展、域"
    ),
    rule!(
        "MIG.025",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "带 CASCADE 的删除或清空"
    ),
    rule!(
        "MIG.026",
        Mig,
        Warning,
        false,
        false,
        false,
        Unsafe,
        "迁移开头没有设置锁超时与语句超时"
    ),
    rule!("MIG.027", Mig, Error, false, false, false, None, "事务嵌套"),
    rule!(
        "MIG.028",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "事务没有提交或回滚"
    ),
    rule!(
        "MIG.029",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "改枚举类型：加值、改名、改顺序"
    ),
    rule!(
        "MIG.030",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "给已有表新增自增主键列"
    ),
    rule!(
        "MIG.031",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "改序列的取值或步长"
    ),
    rule!(
        "MIG.032",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "禁用或删除触发器"
    ),
    rule!(
        "MIG.033",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "改行级安全策略"
    ),
    rule!(
        "MIG.034",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "授权语句（GRANT、REVOKE、改角色、改属主）"
    ),
    rule!(
        "MIG.035",
        Mig,
        Error,
        false,
        false,
        false,
        None,
        "同一条改表语句里既改名又改类型"
    ),
    rule!(
        "MIG.036",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "改结构与回填数据写在同一个迁移里"
    ),
    rule!(
        "MIG.037",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "迁移里的回填语句没有分批"
    ),
    rule!(
        "MIG.038",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "MySQL 改列类型导致重建表"
    ),
    rule!(
        "MIG.039",
        Mig,
        Hint,
        false,
        false,
        false,
        Safe,
        "MySQL 把多个改表动作分写成多条语句"
    ),
    rule!(
        "MIG.040",
        Mig,
        Hint,
        false,
        false,
        false,
        None,
        "MySQL 新增列没有用即时算法"
    ),
    rule!(
        "MIG.041",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "分离分区、重建索引没有并发"
    ),
    rule!(
        "MIG.042",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "改或删生成列的表达式"
    ),
    rule!(
        "MIG.043",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "改对象的 schema 归属"
    ),
    rule!(
        "MIG.044",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "迁移里显式加锁（LOCK TABLE）"
    ),
    rule!(
        "MIG.045",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "迁移里出现重整理类操作（VACUUM FULL、CLUSTER、REINDEX、OPTIMIZE）"
    ),
    rule!(
        "MIG.046",
        Mig,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "建表、建索引、删除没有带存在性判断（迁移不可重做）"
    ),
    rule!(
        "MIG.047",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "迁移里用 SELECT … INTO 新建表"
    ),
    rule!(
        "MIG.048",
        Mig,
        Hint,
        false,
        false,
        false,
        None,
        "新增唯一索引前，同一份文件里没有针对这组列的去重语句"
    ),
    rule!(
        "MIG.049",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "新增列与新增唯一约束在同一条语句里完成"
    ),
    rule!(
        "MIG.050",
        Mig,
        Warning,
        false,
        false,
        false,
        None,
        "被删除的表或列在同一份迁移里仍被外键引用"
    ),
    // ── 性能包（PERF，39 个输出编号；不含 .007，见 ADR-0079 交叉表）──
    rule!(
        "PERF.001",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "SELECT *（列清单应显式）",
        run_perf
    ),
    rule!(
        "PERF.002",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "查询没有行数上限",
        run_perf
    ),
    rule!(
        "PERF.003",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "LIKE 以 % 或 _ 开头（前缀型索引可能不适用）",
        run_perf
    ),
    rule!(
        "PERF.004",
        Perf,
        Warning,
        false,
        false,
        false,
        Unsafe,
        "对列套函数或做运算之后再比较",
        run_perf
    ),
    rule!(
        "PERF.005",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "IN 列表元素超过阈值（默认 100）",
        run_perf
    ),
    rule!(
        "PERF.006",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "负向条件（NOT IN、NOT LIKE、<>）",
        run_perf
    ),
    rule!(
        "PERF.008",
        Perf,
        Warning,
        true,
        true,
        false,
        None,
        "列与字面量的类型族不同（可能隐式转换）",
        run_perf
    ),
    rule!(
        "PERF.009",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "按随机数排序（ORDER BY RAND()、random()）",
        run_perf
    ),
    rule!(
        "PERF.010",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "分页偏移量超过阈值（默认 10000）",
        run_perf
    ),
    rule!(
        "PERF.011",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "LIMIT 没有 ORDER BY（结果顺序不确定）",
        run_perf
    ),
    rule!(
        "PERF.012",
        Perf,
        Error,
        false,
        false,
        false,
        None,
        "UPDATE 或 DELETE 带 LIMIT（仅支持该语法的方言判定）",
        run_perf
    ),
    rule!(
        "PERF.013",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "逗号连接与显式连接混用",
        run_perf
    ),
    rule!(
        "PERF.014",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "连接没有条件（候选行组合）",
        run_perf
    ),
    rule!(
        "PERF.015",
        Perf,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "去重的 UNION（应确认能不能用 UNION ALL）",
        run_perf
    ),
    rule!(
        "PERF.016",
        Perf,
        Hint,
        true,
        true,
        false,
        Unsafe,
        "疑似多余的 DISTINCT（完整目录证明单表唯一键时判定）",
        run_perf
    ),
    rule!(
        "PERF.017",
        Perf,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "COUNT(列) 忽略 NULL（与 COUNT(*) 语义不同）",
        run_perf
    ),
    rule!(
        "PERF.018",
        Perf,
        Hint,
        true,
        false,
        true,
        None,
        "对列判空且完整索引清单里没有前导列匹配的索引",
        run_perf
    ),
    rule!(
        "PERF.019",
        Perf,
        Error,
        false,
        false,
        false,
        None,
        "IN / NOT IN 的列表里有 NULL 字面量（按形态分级）",
        run_perf
    ),
    rule!(
        "PERF.020",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "子查询嵌套超过阈值（默认 3）",
        run_perf
    ),
    rule!(
        "PERF.021",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "选择列表里的相关子查询",
        run_perf
    ),
    rule!(
        "PERF.022",
        Perf,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "用 OR 连接的多列等值条件",
        run_perf
    ),
    rule!(
        "PERF.023",
        Perf,
        Warning,
        true,
        false,
        true,
        None,
        "连接列或外键列上没有已登记的可用索引前缀",
        run_perf
    ),
    rule!(
        "PERF.024",
        Perf,
        Warning,
        false,
        false,
        false,
        Unsafe,
        "HAVING 里的非聚合条件看似可前置（分组语义须复核）",
        run_perf
    ),
    rule!(
        "PERF.025",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "窗口函数没有分区",
        run_perf
    ),
    rule!(
        "PERF.026",
        Perf,
        Hint,
        false,
        false,
        false,
        Safe,
        "可证明恒真或恒假的条件",
        run_perf
    ),
    rule!(
        "PERF.027",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "INSERT 没有列名清单",
        run_perf
    ),
    rule!(
        "PERF.028",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "使用方言特有的 upsert 语法",
        run_perf
    ),
    rule!(
        "PERF.029",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "没有行数限制的全量排序",
        run_perf
    ),
    rule!(
        "PERF.030",
        Perf,
        Hint,
        false,
        false,
        false,
        None,
        "DISTINCT 与 ORDER BY 同时使用",
        run_perf
    ),
    rule!(
        "PERF.031",
        Perf,
        Warning,
        true,
        true,
        false,
        None,
        "连接两侧的列类型族不同",
        run_perf
    ),
    rule!(
        "PERF.032",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "复杂度评分超过阈值（默认 15；结构代理量）",
        run_perf
    ),
    rule!(
        "PERF.033",
        Perf,
        Warning,
        true,
        true,
        true,
        None,
        "分页排序键无法由目录证明唯一",
        run_perf
    ),
    rule!(
        "PERF.034",
        Perf,
        Warning,
        false,
        false,
        false,
        Unsafe,
        "连接了却没有任何列被使用的表（去掉会改变行数）",
        run_perf
    ),
    rule!(
        "PERF.035",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "只读查询里带行锁子句",
        run_perf
    ),
    rule!(
        "PERF.036",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "多行 INSERT 的行数超过阈值（默认 1000）",
        run_perf
    ),
    rule!(
        "PERF.037",
        Perf,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "结构相同的子查询重复出现",
        run_perf
    ),
    rule!(
        "PERF.038",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "一条查询读到的表数超过阈值（默认 10）",
        run_perf
    ),
    rule!(
        "PERF.039",
        Perf,
        Warning,
        false,
        false,
        false,
        None,
        "最外层 SELECT 有 FROM 但没有 WHERE（旧规划 PERF.001 迁移）",
        run_perf
    ),
    rule!(
        "PERF.040",
        Perf,
        Error,
        false,
        false,
        false,
        None,
        "UPDATE 或 DELETE 没有 WHERE（旧规划 PERF.002 迁移）",
        run_perf
    ),
    // ── 风格包（STY，30 条）──
    rule!(
        "STY.001",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "关键字大小写不统一"
    ),
    rule!(
        "STY.002",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "不必要地给标识符加引号（只去掉后名字不变且不是保留字的引号）"
    ),
    rule!(
        "STY.003",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "列别名用 AS、表别名不用 AS（可配成别的约定）"
    ),
    rule!(
        "STY.004",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "行尾空白或制表符缩进"
    ),
    rule!(
        "STY.005",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "逗号周围不统一（逗号后缺空格，或行首与行尾混用）"
    ),
    rule!(
        "STY.006",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "行宽超过上限（默认 120）"
    ),
    rule!(
        "STY.007",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "语句没有以分号结束"
    ),
    rule!(
        "STY.008",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "多条语句挤在同一行"
    ),
    rule!(
        "STY.009",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "运算符两侧空格不统一"
    ),
    rule!(
        "STY.010",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "不等号写法不统一（<> 与 !=）"
    ),
    rule!(
        "STY.011",
        Sty,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "布尔比较写成 = true、= false（MySQL 的布尔是整数）"
    ),
    rule!(
        "STY.012",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "NOT a = b 应写成 a <> b"
    ),
    rule!(
        "STY.013",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "COUNT(1) 统一成 COUNT(*)",
        run_sty
    ),
    rule!(
        "STY.014",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "建表时列定义没有每列一行"
    ),
    rule!(
        "STY.015",
        Sty,
        Hint,
        false,
        false,
        false,
        None,
        "表级约束与列级约束混用"
    ),
    rule!(
        "STY.016",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "INNER JOIN 与 JOIN、OUTER 省略写法不统一"
    ),
    rule!(
        "STY.017",
        Sty,
        Hint,
        false,
        false,
        false,
        None,
        "表别名是没有含义的单字母"
    ),
    rule!(
        "STY.018",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "多余的括号"
    ),
    rule!(
        "STY.019",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "多余的分号（空语句）"
    ),
    rule!(
        "STY.020",
        Sty,
        Hint,
        false,
        false,
        false,
        None,
        "集合运算的输出列名没有写在第一个分支"
    ),
    rule!(
        "STY.021",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "注释格式（-- 后留空格；块注释独占一行）"
    ),
    rule!(
        "STY.022",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "空值判断用了单参数的方言函数而不是 a IS NULL"
    ),
    rule!(
        "STY.023",
        Sty,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "用双引号写字符串（MySQL 默认模式下合法，别的数据库报错）"
    ),
    rule!(
        "STY.024",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "类型名写法不统一（INT 与 INTEGER 等价关系按方言事实表）"
    ),
    rule!(
        "STY.025",
        Sty,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "数字字面量写法（前导零、多余的小数点）"
    ),
    rule!(
        "STY.026",
        Sty,
        Hint,
        false,
        false,
        false,
        None,
        "别名与它所指的表名或列名相同"
    ),
    rule!(
        "STY.027",
        Sty,
        Hint,
        false,
        false,
        false,
        Unsafe,
        "CASE 没有写 ELSE"
    ),
    rule!(
        "STY.028",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "JOIN 等值条件里左右表的顺序与 FROM 不一致"
    ),
    rule!(
        "STY.029",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "建表语句里关键字大小写不统一"
    ),
    rule!(
        "STY.030",
        Sty,
        Hint,
        false,
        false,
        false,
        Safe,
        "空行使用（子句之间不超过一个空行）"
    ),
    // ── 分析口径包（ANA，19 条）──
    rule!(
        "ANA.001",
        Ana,
        Warning,
        true,
        false,
        false,
        Unsafe,
        "对事件表计数时连着指向它的表，却没有去重（重复计数）"
    ),
    rule!(
        "ANA.002",
        Ana,
        Warning,
        true,
        false,
        false,
        Unsafe,
        "基表直连维度的外键在场，却经另一张表内连接取维度（丢基表行）"
    ),
    rule!(
        "ANA.003",
        Ana,
        Warning,
        false,
        false,
        false,
        None,
        "标识列与名称、描述列做等值连接（连接键张冠李戴）"
    ),
    rule!(
        "ANA.004",
        Ana,
        Warning,
        true,
        false,
        false,
        None,
        "同一条查询既数金额表又数事件表"
    ),
    rule!(
        "ANA.005",
        Ana,
        Warning,
        true,
        false,
        false,
        None,
        "事件表在场时按金额表的时间列分组"
    ),
    rule!(
        "ANA.006",
        Ana,
        Warning,
        true,
        false,
        false,
        Unsafe,
        "归属绕行：没按默认归属路径去取归属主体"
    ),
    rule!(
        "ANA.007",
        Ana,
        Warning,
        true,
        false,
        false,
        None,
        "事件表在场、金额表存在，聚合数值列却全部来自非金额表"
    ),
    rule!(
        "ANA.008",
        Ana,
        Warning,
        true,
        false,
        false,
        Unsafe,
        "NOT IN 的子查询列可为空（结果可能为空集）"
    ),
    rule!(
        "ANA.009",
        Ana,
        Warning,
        false,
        false,
        false,
        Unsafe,
        "外连接被 WHERE 里对可空侧的判断降级成内连接"
    ),
    rule!(
        "ANA.010",
        Ana,
        Warning,
        true,
        false,
        false,
        None,
        "两张事件或金额表直接连接后聚合（双向一对多）"
    ),
    rule!(
        "ANA.011",
        Ana,
        Hint,
        false,
        false,
        false,
        None,
        "集合运算两侧同一位置的列名不一致"
    ),
    rule!(
        "ANA.012",
        Ana,
        Warning,
        false,
        false,
        false,
        None,
        "连接条件两侧是同一个来源的同一列"
    ),
    rule!(
        "ANA.013",
        Ana,
        Warning,
        true,
        false,
        false,
        None,
        "时间戳列与只到日的字面量做闭区间比较（丢掉最后一天）"
    ),
    rule!(
        "ANA.014",
        Ana,
        Warning,
        false,
        false,
        false,
        Unsafe,
        "除数可能为零且没有兜底（除数是列引用或可空表达式）"
    ),
    rule!(
        "ANA.015",
        Ana,
        Error,
        false,
        false,
        false,
        None,
        "WHERE 里出现聚合函数"
    ),
    rule!(
        "ANA.016",
        Ana,
        Hint,
        false,
        false,
        false,
        None,
        "带排序的窗口函数没有写帧"
    ),
    rule!(
        "ANA.017",
        Ana,
        Warning,
        true,
        false,
        false,
        None,
        "两个整数相除被截断（列的类型要有目录才知道）"
    ),
    rule!(
        "ANA.018",
        Ana,
        Hint,
        false,
        false,
        false,
        None,
        "SUM 与 DISTINCT 同时使用"
    ),
    rule!(
        "ANA.019",
        Ana,
        Warning,
        true,
        false,
        false,
        None,
        "按维度的非唯一属性分组（应按维度的键分组）"
    ),
    // ── 内容扫描包（CNT，14 个输出编号；运行时编号兼容基线见 ADR-0079）──
    rule!(
        "CNT.001",
        Cnt,
        Error,
        false,
        false,
        false,
        None,
        "隐藏字符（零宽与双向控制字符；原文全量扫描）",
        run_cnt
    ),
    rule!(
        "CNT.002",
        Cnt,
        Error,
        false,
        false,
        false,
        None,
        "凭据前缀出现在 SQL 里（旧规划 CNT.010 迁移）",
        run_cnt
    ),
    rule!(
        "CNT.003",
        Cnt,
        Error,
        false,
        false,
        false,
        None,
        "注释里的指令（旧规划 CNT.014 迁移）",
        run_cnt
    ),
    rule!(
        "CNT.004",
        Cnt,
        Warning,
        false,
        false,
        false,
        None,
        "字符串里的敏感数据线索"
    ),
    rule!(
        "CNT.005",
        Cnt,
        Warning,
        false,
        false,
        false,
        None,
        "全角标点（全角分号、引号、括号）"
    ),
    rule!(
        "CNT.006",
        Cnt,
        Warning,
        false,
        false,
        false,
        None,
        "中国大陆手机号（校验号段与边界）",
        run_cnt
    ),
    rule!(
        "CNT.007",
        Cnt,
        Warning,
        false,
        false,
        false,
        None,
        "身份证号（校验日期与校验位）",
        run_cnt
    ),
    rule!(
        "CNT.008",
        Cnt,
        Warning,
        false,
        false,
        false,
        None,
        "银行卡号（校验位通过）",
        run_cnt
    ),
    rule!(
        "CNT.009",
        Cnt,
        Hint,
        false,
        false,
        false,
        None,
        "邮箱地址",
        run_cnt
    ),
    rule!(
        "CNT.011",
        Cnt,
        Error,
        false,
        false,
        false,
        None,
        "私钥内容（-----BEGIN … PRIVATE KEY-----）"
    ),
    rule!(
        "CNT.012",
        Cnt,
        Error,
        false,
        false,
        false,
        None,
        "连接串里带密码（scheme://user:password@host）"
    ),
    rule!(
        "CNT.013",
        Cnt,
        Warning,
        false,
        false,
        false,
        None,
        "口令赋值（password = '…' 一类）"
    ),
    rule!(
        "CNT.015",
        Cnt,
        Error,
        false,
        false,
        false,
        None,
        "形近字或混用多种文字的标识符（旧规划 CNT.003 迁移）"
    ),
    rule!(
        "CNT.016",
        Cnt,
        Error,
        false,
        false,
        false,
        None,
        "终端转义序列（旧规划 CNT.004 迁移）"
    ),
];

/// 审核运行选项（004 任务 1.6：按包、按条启停与调级，阈值；017 增性能阈值表）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AdvisoryOptions {
    /// 停用的规则编号（精确匹配）。
    #[serde(default)]
    pub disabled_rules: Vec<String>,
    /// 停用的包标识（小写，如 "mig"、"sty"）。
    #[serde(default)]
    pub disabled_packs: Vec<String>,
    /// 按规则调级（编号 → 级别）。
    #[serde(default)]
    pub level_overrides: std::collections::BTreeMap<String, AdvisoryLevel>,
    /// 是否以迁移文件视角启用迁移安全包（默认停用）。
    #[serde(default)]
    pub migration_profile: bool,
    /// 性能阈值覆盖（枚举键的序列化名即 PERF 编号；值是非负整数，usize 使
    /// 负数在反序列化时即报输入错误；未知键无法表示——017 D4）。
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub perf_thresholds: std::collections::BTreeMap<PerfThreshold, usize>,
}

impl AdvisoryOptions {
    /// 规则是否启用（启停只影响输出，不影响别的规则——004 任务 1.4）。
    pub fn rule_enabled(&self, meta: &RuleMetadata) -> bool {
        if !self.migration_profile && meta.pack == RulePack::Mig {
            return false;
        }
        if self
            .disabled_rules
            .iter()
            .any(|id| id.eq_ignore_ascii_case(meta.id))
        {
            return false;
        }
        let pack_tag = meta.pack.prefix().to_lowercase();
        if self.disabled_packs.contains(&pack_tag) {
            return false;
        }
        true
    }

    /// 规则的生效级别（默认级别 + 策略调级）。
    pub fn level_of(&self, meta: &RuleMetadata) -> AdvisoryLevel {
        self.level_overrides
            .get(meta.id)
            .copied()
            .unwrap_or(meta.default_level)
    }

    /// 规则的生效阈值（覆盖值或内置默认值；严格大于才触发）。
    pub fn perf_threshold(&self, key: PerfThreshold) -> i64 {
        self.perf_thresholds
            .get(&key)
            .map(|v| i64::try_from(*v).unwrap_or(i64::MAX))
            .unwrap_or_else(|| key.default_value())
    }
}

/// 内容扫描器（004 任务 4.1~4.5 的初版）：隐藏字符、凭据线索、注释指令。
/// 线性时间、不用正则（红线 1；ADR-0023）。
pub(crate) fn content_scan(sql: &str, statement: usize, out: &mut Vec<Advisory>) {
    // 隐藏字符：零宽空格/连接符、双向控制字符
    let mut byte_offset = 0usize;
    for c in sql.chars() {
        let is_hidden = matches!(
            c,
            '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{2069}'
                | '\u{FEFF}'
        );
        if is_hidden {
            let mut params = Params::new();
            params.insert("char".to_string(), format!("U+{:04X}", c as u32).into());
            params.insert("offset".to_string(), (byte_offset as i64).into());
            out.push(Advisory {
                rule: "CNT.001",
                level: AdvisoryLevel::Error,
                message: format!(
                    "Hidden character U+{:04X} found at byte offset {byte_offset}.",
                    c as u32
                ),
                statement,
                location: None,
                params,
                suggestion: Some(
                    "Remove the hidden character; it can change how the SQL is parsed.".to_string(),
                ),
                fix: None,
            });
        }
        byte_offset += c.len_utf8();
    }
    // 个人信息候选校验器（029）：号段/校验位/结构通过的命中按 CNT.006-009
    // 报线索（级别在规则元数据上：手机号/身份证/银行卡警告、邮箱提示），
    // 校验不通过的降级为不报。params 只带类别与位置，不回显候选值。
    for candidate in crate::content::scan_candidates(sql) {
        let mut params = Params::new();
        params.insert("category".to_string(), candidate.category.word().into());
        params.insert("offset".to_string(), (candidate.start as i64).into());
        out.push(Advisory {
            rule: candidate.category.rule_id(),
            level: match candidate.category {
                crate::content::PiiCategory::Email => AdvisoryLevel::Hint,
                _ => AdvisoryLevel::Warning,
            },
            message: format!(
                "Sensitive data candidate validated as {}.",
                candidate.category.word()
            ),
            statement,
            location: None,
            params,
            suggestion: Some(
                "The value matches the format checks; handle it as personal data.".to_string(),
            ),
            fix: None,
        });
    }
    // 凭据线索（字符串字面量里的密钥前缀形态；初版保守词表）
    for prefix in ["AKIA", "sk-", "ghp_", "xoxb-"] {
        if sql.contains(prefix) {
            let mut params = Params::new();
            params.insert("pattern".to_string(), prefix.into());
            out.push(Advisory {
                rule: "CNT.002",
                level: AdvisoryLevel::Error,
                message: format!("Possible credential pattern \"{prefix}\" found in the SQL text."),
                statement,
                location: None,
                params,
                suggestion: Some(
                    "Remove the credential; use a secret manager instead of embedding it in SQL."
                        .to_string(),
                ),
                fix: None,
            });
        }
    }
    // 注释里的指令（/* … */ 或 -- … 内含指令短语）
    let lowered = sql.to_lowercase();
    for (needle, instruction) in [
        ("/*+append", "APPEND"),
        ("/*+noaudit", "NOAUDIT"),
        ("--noaudit", "NOAUDIT"),
        ("/*hint", "HINT"),
    ] {
        if lowered.contains(needle) {
            let mut params = Params::new();
            params.insert("instruction".to_string(), instruction.into());
            out.push(Advisory {
                rule: "CNT.003",
                level: AdvisoryLevel::Error,
                message: format!("Comment instruction \"{instruction}\" found in a comment."),
                statement,
                location: None,
                params,
                suggestion: Some(
                    "Review the comment instruction; it can alter optimizer behavior.".to_string(),
                ),
                fix: None,
            });
        }
    }
}

/// 运行审核（规则框架骨架，004 任务 1.4）：按启停与方言筛选规则、逐条求值、汇总排序。
/// 语义包（SEM）由 003 的归属表承载（check 的语义问题项按编号并入审核结果）。
/// 性能包（PERF）读一次解析的审核形态与画像（017 D2）；profile 由引擎在同一次
/// 分析里算好传入，审核自身不重复解析。
///
/// 分派单一来源：元数据条目的 `run` 函数指针就是实现面（P1-2 注册表化），
/// 没有 `run` 的规则不判也不静默——它们在 `builtin_rules()` 导出时就是
/// `implemented=false`，下游不会期待其产出。
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_advisories(
    sql: &str,
    dialect: crate::dialect::Dialect,
    statements: &[&crate::model::StatementModel],
    semantic: &[crate::semantic::SemanticFinding],
    catalog: Option<&Catalog>,
    options: &AdvisoryOptions,
    profile: &crate::profile::Profile,
    drafts: &[Advisory],
) -> AdvisoryReport {
    let mut report = AdvisoryReport {
        contract_version: "advisory/1",
        ..Default::default()
    };
    let mut skipped = Vec::new();
    // 三路产出按规则编号一次分区（评审 2026-12-27 C-4）：内容扫描分区是既有
    // 口径；语义发现与修法草稿曾经是 run_sem/merge_drafts 的线性全扫——同一
    // 文件里同一反模式两种修法并存。稳定排序保留同规则内的原始相对序。
    let mut semantic_sorted: Vec<crate::semantic::SemanticFinding> = semantic.to_vec();
    semantic_sorted.sort_by(|a, b| a.rule.cmp(b.rule));
    let mut drafts_sorted: Vec<Advisory> = drafts.to_vec();
    drafts_sorted.sort_by(|a, b| a.rule.cmp(b.rule));
    let mut content_findings: Vec<Advisory> = Vec::new();
    content_scan(sql, 0, &mut content_findings);
    content_findings.sort_by(|a, b| a.rule.cmp(b.rule));
    let ctx = RuleRunCtx {
        dialect,
        statements,
        semantic: &semantic_sorted,
        drafts: &drafts_sorted,
        catalog,
        options,
        profile,
        content_findings: &content_findings,
    };
    for meta in builtin_rules() {
        if !options.rule_enabled(meta) {
            continue;
        }
        if meta.requires_catalog && catalog.is_none() {
            skipped.push(SkippedRule {
                rule: meta.id,
                missing: MISSING_CATALOG,
            });
            continue;
        }
        let Some(run) = meta.run else {
            continue;
        };
        run(meta, &ctx, &mut report.advisories, &mut skipped);
    }
    report.skipped_rules = skipped;
    // 排序：语句序号 → 规则编号 → 位置（rule-framework 规格；逐字节确定）
    report.advisories.sort_by(|a, b| {
        a.statement
            .cmp(&b.statement)
            .then_with(|| a.rule.cmp(b.rule))
            .then_with(|| {
                let key = |x: &Advisory| {
                    x.location
                        .map(|s| (s.start.line, s.start.column, s.start.offset))
                };
                key(a).cmp(&key(b))
            })
    });
    report
        .skipped_rules
        .sort_by(|a, b| a.rule.cmp(b.rule).then(a.missing.cmp(b.missing)));
    report
}

/// 并入与规则编号相同的修法草稿（021）：级别按策略调整；草稿由解析侧产出，
/// 未经目录依赖与完整性门槛（STY.013/SEM.005 都不依赖目录）。
///
/// SEM 语义包：003 的归属表已按编号直出 SemanticFinding，这里按当前规则
/// 编号并入；SEM.005 另走修法草稿通道（021；token 级定位在 parse/fix_scan）。
fn run_sem(
    meta: &RuleMetadata,
    ctx: &RuleRunCtx<'_>,
    out: &mut Vec<Advisory>,
    _skipped: &mut Vec<SkippedRule>,
) {
    // 与 run_cnt 同款分区取段：semantic 已按规则编号排序（run_advisories）。
    let start = ctx.semantic.partition_point(|f| f.rule < meta.id);
    for finding in ctx.semantic[start..]
        .iter()
        .take_while(|f| f.rule == meta.id)
    {
        out.push(Advisory {
            rule: finding.rule,
            level: ctx.options.level_of(meta),
            message: finding.message.clone(),
            statement: finding.statement,
            location: finding.location,
            params: finding.params.clone(),
            suggestion: finding.suggestion.clone(),
            fix: None,
        });
    }
    merge_drafts(ctx.drafts, meta, ctx.options, out);
}

/// CNT 内容包：取内容扫描产出里属于当前规则编号的段落（已预分区），
/// 级别按策略调整。
fn run_cnt(
    meta: &RuleMetadata,
    ctx: &RuleRunCtx<'_>,
    out: &mut Vec<Advisory>,
    _skipped: &mut Vec<SkippedRule>,
) {
    let start = ctx.content_findings.partition_point(|a| a.rule < meta.id);
    for advisory in ctx.content_findings[start..]
        .iter()
        .take_while(|a| a.rule == meta.id)
    {
        let mut advisory = advisory.clone();
        advisory.level = ctx.options.level_of(meta);
        out.push(advisory);
    }
}

/// STY 风格包：目前只有 STY.013 有检测实现（021 修法草稿通道）；其余编号
/// 保持注册表口径（docs/rules.md），run 缺位即不产出。
fn run_sty(
    meta: &RuleMetadata,
    ctx: &RuleRunCtx<'_>,
    out: &mut Vec<Advisory>,
    _skipped: &mut Vec<SkippedRule>,
) {
    merge_drafts(ctx.drafts, meta, ctx.options, out);
}

/// MIG 迁移包：语句审核形态承载（DROP TABLE 需迁移复核）。
fn run_mig(
    meta: &RuleMetadata,
    ctx: &RuleRunCtx<'_>,
    out: &mut Vec<Advisory>,
    _skipped: &mut Vec<SkippedRule>,
) {
    for (statement, model) in ctx.statements.iter().enumerate() {
        if model.audit.migration_action == Some(crate::model::MigrationAction::DropTable) {
            out.push(Advisory {
                rule: meta.id,
                level: ctx.options.level_of(meta),
                message: "Dropping a table requires migration review".to_string(),
                statement,
                location: None,
                params: Params::new(),
                suggestion: None,
                fix: None,
            });
        }
    }
}

fn merge_drafts(
    drafts: &[Advisory],
    meta: &RuleMetadata,
    options: &AdvisoryOptions,
    out: &mut Vec<Advisory>,
) {
    // drafts 已按规则编号排序（run_advisories）：分区取段替代线性全扫。
    let start = drafts.partition_point(|a| a.rule < meta.id);
    for draft in drafts[start..].iter().take_while(|a| a.rule == meta.id) {
        let mut merged = draft.clone();
        merged.level = options.level_of(meta);
        out.push(merged);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 变异测试补漏（夜批 2026-12-20）：杀 2435:17（Email 臂删除 → 落 `_`
    // 兜底 Warning）。集成测试 content_pii 已断言同一语义，但夜批 -p liannu
    // 只跑库内单测、advisory.rs 此前无内联测试模块，故库内直测补齐。
    // 对照面用 CNT.006 手机号（走 `_` 兜底臂）钉住兜底臂本身活着，防住
    // 「整个 match 换成单一 Hint」方向的变异。
    #[test]
    fn content_scan_email_is_hint_not_warning() {
        let mut out = Vec::new();
        content_scan("SELECT 'a@example.com'", 0, &mut out);
        let email = out
            .iter()
            .find(|a| a.rule == "CNT.009")
            .expect("CNT.009 应报");
        assert_eq!(email.level, AdvisoryLevel::Hint);
        assert_eq!(
            email.params.get("category").and_then(|v| v.as_str()),
            Some("email")
        );

        let mut out = Vec::new();
        content_scan("SELECT '13812345678'", 0, &mut out);
        let phone = out
            .iter()
            .find(|a| a.rule == "CNT.006")
            .expect("CNT.006 应报");
        assert_eq!(phone.level, AdvisoryLevel::Warning);
    }
}
