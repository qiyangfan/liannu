//! 连弩 Python 绑定：pyo3 扩展模块，只做参数转换与异常映射（红线 10：入口不藏逻辑）。
//!
//! 引擎（含方言与实验档开关）、策略、过滤条件的构造与 check / guard 调用；
//! 异常三类：输入错误、策略错误、引擎错误；内部 panic 不外泄（pyo3 捕获后转异常）。

use pyo3::create_exception;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;

use liannu::{Dialect, Engine, EngineOptions, Guarded, Policy, PolicyDoc, RowFilter};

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
    #[pyo3(signature = (dialect, *, enable_experimental = false, max_depth = 32, max_length = 64 * 1024))]
    fn new(
        dialect: &str,
        enable_experimental: bool,
        max_depth: u32,
        max_length: usize,
    ) -> PyResult<Self> {
        let d = Dialect::from_name(dialect).ok_or_else(|| {
            InputError::new_err(format!(
                "unknown dialect \"{dialect}\"; see liannu.dialects()"
            ))
        })?;
        let options = EngineOptions {
            enable_experimental,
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
        py.detach(|| match inner.guard(sql, p, &row_filter) {
            Ok(Guarded::Execute { sql, params }) => Ok(serde_json::json!({
                "status": "execute",
                "sql": sql,
                "params": params,
            })
            .to_string()),
            Ok(Guarded::Blocked(report)) => Ok(report.to_canonical_json()),
            Err(liannu::GuardError::Input(i)) => Err(InputError::new_err(i.message)),
            Err(liannu::GuardError::Engine(x)) => Err(EngineError::new_err(x.message)),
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
                // dict 与 JSON 文本统一走 json.dumps → serde 解析
                let json_mod = py.import("json")?;
                let dumped = json_mod.call_method1("dumps", (any,))?;
                let dumped_str = dumped.str()?;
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

/// 方言默认清单的导出（与 CLI 的 policy show-default 一致）。
#[pyfunction]
fn default_policy_doc(dialect: &str) -> PyResult<String> {
    let d = Dialect::from_name(dialect)
        .ok_or_else(|| InputError::new_err(format!("unknown dialect \"{dialect}\"")))?;
    let doc = Policy::default_doc(d);
    Ok(serde_json::to_string(&doc).expect("serialize"))
}

/// 方言清单（与 CLI 的 dialects 子命令一致）。
#[pyfunction]
fn dialects() -> String {
    let rows: Vec<serde_json::Value> = Dialect::all()
        .iter()
        .map(|d| {
            serde_json::json!({
                "dialect": d.name(),
                "tier": d.pack().tier.name(),
                "default_enabled": d.pack().is_certified(),
            })
        })
        .collect();
    serde_json::to_string(&rows).expect("serialize")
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

fn parse_filter_py(filter: &str) -> PyResult<RowFilter> {
    let parts: Vec<&str> = filter.split(':').collect();
    match parts.as_slice() {
        [column, "eq"] => Ok(RowFilter::Eq {
            column: (*column).to_string(),
        }),
        [column, "in", count] => {
            let count: usize = count.parse().map_err(|_| {
                InputError::new_err(format!(
                    "invalid filter \"{filter}\": value count must be a number"
                ))
            })?;
            Ok(RowFilter::In {
                column: (*column).to_string(),
                values: count,
            })
        }
        _ => Err(InputError::new_err(format!(
            "invalid filter \"{filter}\": expected column:eq or column:in:count"
        ))),
    }
}

/// 命令行入口（tasks.md 7.3）：转调命令行库函数，返回 (退出码, 标准输出, 标准错误)。
#[pyfunction]
fn cli_main(args: Vec<String>, stdin: String) -> PyResult<(i32, String, String)> {
    let cli = <liannu_cli::Cli as clap::Parser>::try_parse_from(
        std::iter::once("liannu".to_string()).chain(args.into_iter()),
    )
    .map_err(|e| InputError::new_err(e.to_string()))?;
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
    module.add_function(wrap_pyfunction!(cli_main, module)?)?;
    module.add("InputError", module.py().get_type::<InputError>())?;
    module.add("PolicyError", module.py().get_type::<PolicyError>())?;
    module.add("EngineError", module.py().get_type::<EngineError>())?;
    module.add("__version__", liannu::ENGINE_VERSION)?;
    Ok(())
}
