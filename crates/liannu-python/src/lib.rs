//! 连弩 Python 绑定（骨架；接口在 001 的 Python 入口阶段实现）。

use pyo3::prelude::*;

#[pyfunction]
fn engine_version() -> PyResult<String> {
    Ok(liannu::ENGINE_VERSION.to_string())
}

#[pymodule]
fn _liannu(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(engine_version, module)?)?;
    Ok(())
}
