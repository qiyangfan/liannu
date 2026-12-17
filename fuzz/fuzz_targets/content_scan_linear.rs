//! fuzzing 规格「内容扫描与 C 接口的模糊目标」之 content_scan_linear：任意字节
//! 文本（按 UTF-8 损失转换）过判定，不 panic、不超预算。线性上界由运行侧的
//! libFuzzer -timeout 预算兜底（超时按挂起发现处理，与崩溃同等对待）。
//!
//! 内容扫描（CNT 包）在默认策略下启用：隐藏字符、凭据前缀、敏感线索、手机号、
//! 身份证、银行卡、邮箱、私钥、连接串、口令赋值、转义序列等全部过一遍。

#![no_main]

use libfuzzer_sys::fuzz_target;
use liannu_fuzz::DIALECT_NAMES;

fuzz_target!(|data: &[u8]| {
    let name = DIALECT_NAMES[data.first().copied().unwrap_or(0) as usize % DIALECT_NAMES.len()];
    let Some(dialect) = liannu::Dialect::from_name(name) else {
        unreachable!("十四种方言名必须都能识别");
    };
    let Ok(engine) = liannu::Engine::new(dialect, liannu::EngineOptions::default()) else {
        panic!("引擎构造不得失败");
    };
    let policy = liannu::Policy::new(Default::default(), dialect).expect("默认策略");
    // 长文本与嵌入语句两种形态都过（内容扫描对原文全量扫描）
    let text = String::from_utf8_lossy(data);
    let _ = engine.analyze(&text, &policy, None);
    let wrapped = format!("SELECT '{}' FROM t", text.replace('\'', "''"));
    let _ = engine.analyze(&wrapped, &policy, None);
});
