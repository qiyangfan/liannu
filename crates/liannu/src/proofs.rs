//! Kani 形式化证明（010 任务 4.2/4.3，2026-12-17 口径收敛）：对线上真实函数
//! 做有界穷举验证。
//!
//! **范围决策（owner 拍板 2026-12-17）**：形式化证明只做「纯函数切口」——
//! 全管线 harness（解析器+引擎一起展开）属概念上不可行：把几万条可达路径
//! 穷举展开，等价于「用电脑算圆周率的位数来证明它是无理数」。原 KP-01～04
//! 四个全管线 harness 已按此决策剔除（曾实测三轮调参均不收敛，方法错误非
//! 资源不足），各自性质由既有保障层承接：
//! - 渲染不泄值（原 KP-01）→ engine_e2e 的 guard 系列 + 占位符千级全扫
//! - 策略合并只增不减（原 KP-02）→ fuzz/guard_monotonic（属性级统计验证）
//! - 根分类穷尽（原 KP-03）→ corpus 判定回放 + rules 单测
//! - 内容扫描等价（原 KP-04）→ fuzz/content_scan_linear + advisory 单测
//! 留档的 KP-05 是「纯函数切口」的可复刻样板：红（反例登记）→ 修复 → 绿。
//!
//! 运行方式（**界必须显式给**，裸跑 symex 不收敛会长时间不结束）：
//!     cargo +nightly-2026-08-21 kani -p liannu --harness <名字> --default-unwind <界>
//! 验证跑在影子 workspace（/tmp/liannu-verify，本仓外；src 从全绿快照拷贝，
//! 改本文件后手动 cp 回影子树）。
//!
//! 不要用 `--tests`：libtest 自身走 catch_unwind，会撞同一条 ICE。
//!
//! 编译期 ICE（intrinsics.rs:243）真根因：sqlparser 默认 feature
//! `recursive-protection` 带入 stacker，其 grow 路径用 std::panic::catch_unwind，
//! Kani 0.68 的 intrinsic 变换按名撞上 std 包装函数即断言崩（Unimplemented，
//! issue model-checking/kani#267）。`#[kani::stub]` 挡不住——stub 应用在可达性
//! 收集之后，死体照样进变换队列。影子 workspace 的 sqlparser 关
//! recursive-protection，stacker 根本不进依赖图。

#![cfg(kani)]
#![allow(clippy::disallowed_methods)]

use crate::dialect::{allow_key, NameCase};

// ―― KP-05：名字折叠是 ASCII 折叠（文档口径）―
//
// 证据对留档：实现用 Unicode to_lowercase 时本证明先红（1/1610，反例
// İk1_ 与 Kx；ßS_ 双侧一致）——反例来自三具体串的顺序遍历。修复为
// ASCII 折叠后复绿（0/430，kp05-green 日志）。
//
// 覆盖口径（如实记录）：harness 保持零非确定——符号内容的 String 在
// kani 的堆模型下逐字节指针公式爆炸（green3 轮实测 OOM），故形式覆盖为
// 「已审计别名/展开源的全枚举」；任意 ASCII 输入的折叠性质由实现即 std
// 调用 + 单测/proptest 承接。任何符号索引（哪怕只选静态串的指针）都会
// 让内容变符号串，切勿加回。显式索引而非切片迭代器：kani 对迭代器模型
// 会多报一条 unreachable 伪影，证据只应含性质本身的失败。
const FOLD_DANGER: &[&str] = &["\u{0130}k1_", "\u{212A}x", "\u{00DF}S_"];

#[kani::proof]
#[kani::unwind(32)]
fn kp05_fold_is_ascii_only() {
    for i in 0..FOLD_DANGER.len() {
        let text = FOLD_DANGER[i];
        let key = allow_key(NameCase::FoldUnquoted, text, false);
        assert_eq!(
            key,
            text.to_ascii_lowercase(),
            "FoldUnquoted 折叠必须是 ASCII 折叠"
        );
    }
}
