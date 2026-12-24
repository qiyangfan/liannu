//! 连弩 Python 绑定：pyo3 扩展模块，只做参数转换与异常映射（红线 10：入口不藏逻辑）。
//!
//! 引擎（含方言与实验档开关）、策略、过滤条件的构造与 check / guard 调用；
//! 异常三类：输入错误、策略错误、引擎错误；内部 panic 不外泄（pyo3 捕获后转异常）。

use clap::Parser;
use pyo3::create_exception;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;

use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc, RowFilter};

create_exception!(
    liannu,
    InputError,
    PyException,
    "Caller passed invalid arguments."
);
create_exception!(
    liannu,
    PolicyError,
    PyException,
    "Policy document is invalid."
);
create_exception!(
    liannu,
    EngineError,
    PyException,
    "Engine invariant was violated."
);

/// 引擎：构造后不可变，可跨线程共享。
#[pyclass(frozen)]
struct PyEngine {
    inner: Engine,
}

#[pymethods]
impl PyEngine {
    #[new]
    #[pyo3(signature = (dialect, *, max_depth = 32, max_length = 64 * 1024))]
    fn new(dialect: &str, max_depth: u32, max_length: usize) -> PyResult<Self> {
        let d = Dialect::from_name(dialect).ok_or_else(|| {
            InputError::new_err(format!(
                "unknown dialect \"{dialect}\"; see liannu.dialects()"
            ))
        })?;
        let options = EngineOptions {
            max_depth,
            max_length,
        };
        let inner = Engine::new(d, options).map_err(|e| InputError::new_err(e.message))?;
        Ok(Self { inner })
    }

    /// 判定：返回规范序列化报告（JSON 文本）。
    fn check(&self, py: Python<'_>, sql: &str, policy: &PyPolicy) -> PyResult<String> {
        let inner = &self.inner;
        let p = &policy.inner;
        py.detach(|| Ok(inner.check(sql, p).to_canonical_json()))
    }

    /// 语义解释（018 迁移；旧 explain 语义方法删除）：一次 analyze + interpret，
    /// 返回 `interpretation/1` 规范 JSON 文本（catalog 为 JSON 文本、dict 或 None）。
    fn interpret(
        &self,
        py: Python<'_>,
        sql: &str,
        policy: &PyPolicy,
        catalog: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<String> {
        let catalog = catalog_from_py(py, catalog)?;
        let inner = &self.inner;
        let p = &policy.inner;
        py.detach(|| {
            let analysis = inner.analyze(sql, p, catalog.as_ref());
            let report = liannu::interpret::interpret(&analysis);
            serde_json::to_string(&report).map_err(|e| EngineError::new_err(e.to_string()))
        })
    }

    /// 统一分析（023）：判定 + 审核 + 血缘 + 画像一次拿全（与 Node analyze 同口径）。
    fn analyze(
        &self,
        py: Python<'_>,
        sql: &str,
        policy: &PyPolicy,
        catalog: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<String> {
        let catalog = catalog_from_py(py, catalog)?;
        let inner = &self.inner;
        let p = &policy.inner;
        py.detach(|| {
            let analysis = inner.analyze(sql, p, catalog.as_ref());
            serde_json::to_string(&analysis).map_err(|e| EngineError::new_err(e.to_string()))
        })
    }

    /// 血缘输出：表↔列引用图（`lineage/1`，与 CLI lineage 同一实现）。
    fn lineage(
        &self,
        py: Python<'_>,
        sql: &str,
        policy: &PyPolicy,
        catalog: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<String> {
        let catalog = catalog_from_py(py, catalog)?;
        let inner = &self.inner;
        let p = &policy.inner;
        py.detach(|| {
            let analysis = inner.analyze(sql, p, catalog.as_ref());
            serde_json::to_string(&analysis.lineage)
                .map_err(|e| EngineError::new_err(e.to_string()))
        })
    }

    /// 从建表语句生成目录（与 CLI catalog 同口径；输入不含 DDL 时为 `"null"`）。
    /// DDL 解析是内核计算：与其他调用同口径，计算期间不持解释器锁。
    fn catalog(&self, py: Python<'_>, sql: &str) -> String {
        let dialect = self.inner.dialect().name();
        py.detach(|| match liannu::catalog::build_from_ddl(sql, dialect) {
            Some(c) => liannu::catalog::to_canonical_json(&c),
            None => "null".to_string(),
        })
    }

    /// 格式化（038/039）：结果报告的规范 JSON 文本（options 为 dict 或 None）。
    fn format(
        &self,
        py: Python<'_>,
        sql: &str,
        options: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<String> {
        let opts: liannu::FormatOptions = match options {
            None => liannu::FormatOptions::default(),
            Some(any) if any.is_none() => liannu::FormatOptions::default(),
            Some(any) => {
                let json_mod = py.import("json")?;
                let dumped = json_mod
                    .call_method1("dumps", (any,))
                    .map_err(|_| InputError::new_err("format options are not JSON serializable"))?;
                let dumped_str = dumped
                    .str()
                    .map_err(|_| InputError::new_err("format options are not JSON serializable"))?;
                let text: std::borrow::Cow<'_, str> = dumped_str.to_cow()?;
                serde_json::from_str(&text).map_err(|e| {
                    InputError::new_err(format!("format options are not valid: {e}"))
                })?
            }
        };
        py.detach(|| {
            let report = liannu::format_report(sql, self.inner.dialect(), &opts);
            serde_json::to_string(&report).map_err(|e| EngineError::new_err(e.to_string()))
        })
    }

    /// 查询计划分析（018）：计划输入信封（JSON 文本或 dict）→
    /// `query-plan-analysis/1` 规范 JSON 文本；BLOCKED/ERROR 是正常结果。
    /// 工作负载分析（019）：规范化输入 JSON → `workload-analysis/1` 规范 JSON。
    fn workload(&self, py: Python<'_>, input: &Bound<'_, PyAny>) -> PyResult<String> {
        let json_mod = py.import("json")?;
        let dumped = json_mod
            .call_method1("dumps", (input,))
            .map_err(|_| InputError::new_err("workload input is not JSON serializable"))?;
        let dumped_str = dumped
            .str()
            .map_err(|_| InputError::new_err("workload input is not JSON serializable"))?;
        let text: std::borrow::Cow<'_, str> = dumped_str.to_cow()?;
        let parsed =
            liannu::workload::parse_input(&text, &liannu::workload::WorkloadOptions::default())
                .map_err(|e| InputError::new_err(format!("workload input is not valid: {e}")))?;
        py.detach(|| {
            let report = liannu::workload::analyze(&parsed, &|sql, dialect| {
                self.inner.sql_fingerprint(dialect, sql)
            });
            Ok(report.to_canonical_json())
        })
    }

    fn explain(&self, py: Python<'_>, plan_input: &Bound<'_, PyAny>) -> PyResult<String> {
        let json_mod = py.import("json")?;
        let dumped = json_mod
            .call_method1("dumps", (plan_input,))
            .map_err(|_| InputError::new_err("plan input is not JSON serializable"))?;
        let dumped_str = dumped
            .str()
            .map_err(|_| InputError::new_err("plan input is not JSON serializable"))?;
        let text: std::borrow::Cow<'_, str> = dumped_str.to_cow()?;
        let input: liannu::explain::PlanInput = serde_json::from_str(&text)
            .map_err(|e| InputError::new_err(format!("plan input is not valid: {e}")))?;
        py.detach(|| {
            let report = liannu::explain::explain(&input, &liannu::explain::PlanOptions::default());
            Ok(report.to_canonical_json())
        })
    }

    /// 带行级过滤放行：可执行返回 {"status":"execute",...}；拒绝返回判定报告（JSON 文本，
    /// 含 "verdict" 字段）；输入或引擎错误抛异常。
    fn guard(
        &self,
        py: Python<'_>,
        sql: &str,
        policy: &PyPolicy,
        filter: &str,
    ) -> PyResult<String> {
        let row_filter = parse_filter_py(filter)?;
        let inner = &self.inner;
        let p = &policy.inner;
        // 产物规范序列化单一来源（红线 5；评审发现 E-P2-15：不再手拼 JSON）
        py.detach(|| {
            inner
                .guard(sql, p, &row_filter)
                .map(|g| g.to_canonical_json())
                .map_err(|e| match e {
                    liannu::GuardError::Input(i) => InputError::new_err(i.message),
                    liannu::GuardError::Engine(x) => EngineError::new_err(x.message),
                })
        })
    }
    /// 带行级过滤与目录列规则放行：可执行返回 plan/1，拒绝返回判定报告。
    fn guard_with_catalog(
        &self,
        py: Python<'_>,
        sql: &str,
        policy: &PyPolicy,
        filter: &str,
        catalog: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<String> {
        let row_filter = parse_filter_py(filter)?;
        let catalog = catalog_from_py(py, catalog)?;
        let inner = &self.inner;
        let p = &policy.inner;
        py.detach(|| {
            inner
                .guard_with_catalog(sql, p, &row_filter, catalog.as_ref())
                .map(|g| g.to_canonical_json())
                .map_err(|e| match e {
                    liannu::GuardError::Input(i) => InputError::new_err(i.message),
                    liannu::GuardError::Engine(x) => EngineError::new_err(x.message),
                })
        })
    }

    /// 无行级过滤地应用目录列规则：可执行返回 plan/1，拒绝返回判定报告。
    fn release_with_catalog(
        &self,
        py: Python<'_>,
        sql: &str,
        policy: &PyPolicy,
        catalog: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<String> {
        let catalog = catalog_from_py(py, catalog)?;
        let inner = &self.inner;
        let p = &policy.inner;
        py.detach(|| {
            inner
                .release_with_catalog(sql, p, catalog.as_ref())
                .map(|g| g.to_canonical_json())
                .map_err(|e| match e {
                    liannu::GuardError::Input(i) => InputError::new_err(i.message),
                    liannu::GuardError::Engine(x) => EngineError::new_err(x.message),
                })
        })
    }

    /// 输出 analyze 生成的 advisory/1 审核报告，不改变安全判定。
    fn advisory(
        &self,
        py: Python<'_>,
        sql: &str,
        policy: &PyPolicy,
        catalog: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<String> {
        let catalog = catalog_from_py(py, catalog)?;
        let inner = &self.inner;
        let p = &policy.inner;
        py.detach(|| {
            let analysis = inner.analyze(sql, p, catalog.as_ref());
            serde_json::to_string(&analysis.advisory)
                .map_err(|e| EngineError::new_err(e.to_string()))
        })
    }
}

/// 策略：构造即校验，不可变，跨调用复用。
#[pyclass(frozen)]
struct PyPolicy {
    inner: Policy,
}

#[pymethods]
impl PyPolicy {
    /// 从策略文档构造：JSON 文本（str）或 dict。
    #[new]
    #[pyo3(signature = (doc = None, *, dialect = "postgres"))]
    fn new(py: Python<'_>, doc: Option<Bound<'_, PyAny>>, dialect: &str) -> PyResult<Self> {
        let d = Dialect::from_name(dialect)
            .ok_or_else(|| InputError::new_err(format!("unknown dialect \"{dialect}\"")))?;
        let doc_value: serde_json::Value = match doc {
            None => serde_json::json!({}),
            Some(any) => {
                // dict 与 JSON 文本统一走 json.dumps → serde 解析；
                // 不可序列化的输入转成 InputError（评审发现 E-P3-18：
                // 原生 TypeError 会绕过三类异常约定）
                let json_mod = py.import("json")?;
                let dumped = json_mod
                    .call_method1("dumps", (any,))
                    .map_err(|_| InputError::new_err("policy doc is not JSON serializable"))?;
                let dumped_str = dumped
                    .str()
                    .map_err(|_| InputError::new_err("policy doc is not JSON serializable"))?;
                let text: std::borrow::Cow<'_, str> = dumped_str.to_cow()?;
                serde_json::from_str(&text).map_err(|e| {
                    InputError::new_err(format!("policy doc is not valid JSON: {e}"))
                })?
            }
        };
        let doc: PolicyDoc = serde_json::from_value(doc_value)
            .map_err(|e| InputError::new_err(format!("policy doc has invalid fields: {e}")))?;
        let inner = Policy::new(doc, d).map_err(|e| PolicyError::new_err(e.message))?;
        Ok(Self { inner })
    }
}

/// 方言默认清单的导出：与 CLI `policy show-default --json` 同一实现、同形状
///（评审发现 E-P3-17：两端一致由共享实现保证，不再靠注释声明）。
#[pyfunction]
fn default_policy_doc(dialect: &str) -> PyResult<String> {
    let d = Dialect::from_name(dialect)
        .ok_or_else(|| InputError::new_err(format!("unknown dialect \"{dialect}\"")))?;
    Ok(liannu_cli::default_policy_json(d))
}

/// 方言清单：与 CLI `dialects --json` 同一实现、同形状。
#[pyfunction]
fn dialects() -> String {
    liannu_cli::dialects_json()
}

/// MongoDB（032）：Extended JSON v2 命令文档 → model-envelope/1 规范 JSON。
#[pyfunction]
#[pyo3(signature = (request, product, declared_version))]
fn mongo(py: Python<'_>, request: &str, product: &str, declared_version: &str) -> PyResult<String> {
    let request = request.to_string();
    let product = product.to_string();
    let declared_version = declared_version.to_string();
    py.detach(move || -> Result<String, String> {
        let input = liannu::mongo::parse_input(
            &request,
            liannu::mongo::MongoDeclaration {
                product,
                declared_version,
            },
            &liannu::mongo::MongoOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        Ok(liannu::mongo::analyze(&input).to_canonical_json())
    })
    .map_err(InputError::new_err)
}

/// Elasticsearch（033）：search body → model-envelope/1 规范 JSON。
/// targets 为索引目标清单（调用方从 URL 填入的纯 inventory）。
#[pyfunction]
#[pyo3(signature = (request, product, declared_version, targets=None))]
fn es(
    py: Python<'_>,
    request: &str,
    product: &str,
    declared_version: &str,
    targets: Option<Vec<String>>,
) -> PyResult<String> {
    let request = request.to_string();
    let product = product.to_string();
    let declared_version = declared_version.to_string();
    let targets = targets.unwrap_or_default();
    py.detach(move || -> Result<String, String> {
        let input = liannu::es::parse_input(
            &request,
            liannu::es::EsDeclaration {
                product,
                declared_version,
            },
            targets,
            &liannu::es::EsOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        Ok(liannu::es::analyze(&input).to_canonical_json())
    })
    .map_err(InputError::new_err)
}

/// Redis（034）：RESP 数组 → model-envelope/1 规范 JSON。
#[pyfunction]
#[pyo3(signature = (request, product, declared_version))]
fn redis(py: Python<'_>, request: &str, product: &str, declared_version: &str) -> PyResult<String> {
    let request = request.to_string();
    let product = product.to_string();
    let declared_version = declared_version.to_string();
    py.detach(move || -> Result<String, String> {
        let input = liannu::redis::parse_input(
            &request,
            liannu::redis::RedisDeclaration {
                product,
                declared_version,
            },
            &liannu::redis::RedisOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        Ok(liannu::redis::analyze(&input).to_canonical_json())
    })
    .map_err(InputError::new_err)
}

/// Milvus（035）：RESTful v2 请求 + 端点身份 → model-envelope/1 规范 JSON。
#[pyfunction]
#[pyo3(signature = (request, endpoint, product, declared_version))]
fn milvus(
    py: Python<'_>,
    request: &str,
    endpoint: &str,
    product: &str,
    declared_version: &str,
) -> PyResult<String> {
    let request = request.to_string();
    let endpoint = endpoint.to_string();
    let product = product.to_string();
    let declared_version = declared_version.to_string();
    py.detach(move || -> Result<String, String> {
        let input = liannu::milvus::parse_input(
            &endpoint,
            &request,
            liannu::milvus::MilvusDeclaration {
                product,
                declared_version,
            },
            &liannu::milvus::MilvusOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        Ok(liannu::milvus::analyze(&input).to_canonical_json())
    })
    .map_err(InputError::new_err)
}

/// Memcached（043）：文本与 meta 协议命令数组 → model-envelope/1 规范 JSON。
#[pyfunction]
#[pyo3(signature = (request, product, declared_version))]
fn memcached(
    py: Python<'_>,
    request: &str,
    product: &str,
    declared_version: &str,
) -> PyResult<String> {
    let request = request.to_string();
    let product = product.to_string();
    let declared_version = declared_version.to_string();
    py.detach(move || -> Result<String, String> {
        let input = liannu::memcached::parse_input(
            &request,
            liannu::memcached::MemcachedDeclaration {
                product,
                declared_version,
            },
            &liannu::memcached::MemcachedOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        Ok(liannu::memcached::analyze(&input).to_canonical_json())
    })
    .map_err(InputError::new_err)
}

/// 自检：构造引擎、判定一条放行与一条拦截，验证绑定链路。
#[pyfunction]
fn self_check(py: Python<'_>) -> PyResult<bool> {
    py.detach(|| {
        let engine = Engine::new(Dialect::Postgres, EngineOptions::default())
            .map_err(|e| EngineError::new_err(e.message))?;
        let policy = Policy::new(PolicyDoc::default(), Dialect::Postgres)
            .map_err(|e| EngineError::new_err(e.message))?;
        let pass = engine.check("SELECT 1", &policy);
        if pass.verdict != liannu::Verdict::Pass {
            return Err(EngineError::new_err("self-check: SELECT 1 did not pass"));
        }
        let blocked = engine.check("DELETE FROM t", &policy);
        if blocked.verdict != liannu::Verdict::Blocked {
            return Err(EngineError::new_err(
                "self-check: DELETE FROM t was not blocked",
            ));
        }
        Ok(true)
    })
}

/// 目录参数归一：None → 无目录；dict/JSON 文本 → Catalog。
fn catalog_from_py(
    py: Python<'_>,
    catalog: Option<&Bound<'_, PyAny>>,
) -> PyResult<Option<liannu::catalog::Catalog>> {
    let Some(any) = catalog else {
        return Ok(None);
    };
    if any.is_none() {
        return Ok(None);
    }
    let json_mod = py.import("json")?;
    let dumped = json_mod
        .call_method1("dumps", (any,))
        .map_err(|_| InputError::new_err("catalog is not JSON serializable"))?;
    let dumped_str = dumped
        .str()
        .map_err(|_| InputError::new_err("catalog is not JSON serializable"))?;
    let text: std::borrow::Cow<'_, str> = dumped_str.to_cow()?;
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|e| InputError::new_err(format!("catalog is not valid: {e}")))
}

fn parse_filter_py(filter: &str) -> PyResult<RowFilter> {
    // 过滤条件解析单一来源：转调 liannu_cli 的同一实现（评审发现 E-P3-19）
    liannu_cli::parse_filter(filter).map_err(InputError::new_err)
}

fn parse_cli_args(args: Vec<String>) -> Result<liannu_cli::Cli, clap::Error> {
    liannu_cli::Cli::try_parse_from(std::iter::once("liannu".to_string()).chain(args))
}

/// 共享命令解析结果，供 Python 门面按与 Rust 二进制相同的规则读取 stdin。
#[pyfunction]
fn cli_input_limits(args: Vec<String>) -> Option<(bool, Option<usize>)> {
    let cli = parse_cli_args(args).ok()?;
    Some((cli.needs_stdin(), cli.stdin_limit()))
}

/// 命令行入口（tasks.md 7.3）：转调命令行库函数，返回 (退出码, 标准输出, 标准错误)。
/// 用法错误不抛异常——与 Rust 二进制同口径：--help/--version 退出 0，其余退出 2
///（评审发现 E-P1-5：0/1/2 契约跨入口一致）。
#[pyfunction]
fn cli_main(args: Vec<String>, stdin: String) -> PyResult<(i32, String, String)> {
    let cli = match parse_cli_args(args) {
        Ok(cli) => cli,
        Err(e) => {
            return Ok(match e.kind() {
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion => {
                    (0, e.to_string(), String::new())
                }
                _ => (2, String::new(), e.to_string()),
            });
        }
    };
    let input = liannu_cli::CliInput {
        command: cli.command,
        stdin,
    };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = liannu_cli::run(&input, &mut out, &mut err);
    Ok((
        code,
        String::from_utf8_lossy(&out).to_string(),
        String::from_utf8_lossy(&err).to_string(),
    ))
}

#[pymodule]
fn _liannu(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyEngine>()?;
    module.add_class::<PyPolicy>()?;
    module.add_function(wrap_pyfunction!(default_policy_doc, module)?)?;
    module.add_function(wrap_pyfunction!(dialects, module)?)?;
    module.add_function(wrap_pyfunction!(self_check, module)?)?;
    module.add_function(wrap_pyfunction!(cli_input_limits, module)?)?;
    module.add_function(wrap_pyfunction!(cli_main, module)?)?;
    module.add_function(wrap_pyfunction!(mongo, module)?)?;
    module.add_function(wrap_pyfunction!(es, module)?)?;
    module.add_function(wrap_pyfunction!(redis, module)?)?;
    module.add_function(wrap_pyfunction!(milvus, module)?)?;
    module.add_function(wrap_pyfunction!(memcached, module)?)?;
    module.add("InputError", module.py().get_type::<InputError>())?;
    module.add("PolicyError", module.py().get_type::<PolicyError>())?;
    module.add("EngineError", module.py().get_type::<EngineError>())?;
    // CLI 标准输入有界读取与引擎 max_length 门同源（facade 的 main 用它截断）。
    module.add(
        "DEFAULT_MAX_SQL_LENGTH",
        liannu::EngineOptions::DEFAULT_MAX_LENGTH,
    )?;
    module.add("__version__", liannu::ENGINE_VERSION)?;
    Ok(())
}
