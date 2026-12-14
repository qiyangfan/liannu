//! 判定规则：一组纯函数（code-design 3.3）。
//!
//! 每条规则读模型与策略、往 out 追加问题项；没有 trait，没有规则对象；
//! 顺序写死在 `judge` 一个函数里：非只读根、SELECT INTO、嵌套写节点、行锁子句、
//! 禁止函数、保留表、schema 作用域。

mod func;
mod into;
mod lock;
mod nested;
mod reserved;
mod root;
mod schema;

use crate::model::StatementModel;
use crate::policy::Policy;
use crate::report::Finding;

/// 固定顺序执行七条规则。前提：解析门已过（结构模型可用）。
pub(crate) fn judge(model: &StatementModel, policy: &Policy, out: &mut Vec<Finding>) {
    root::check(model, out);
    into::check(model, out);
    nested::check(model, out);
    lock::check(model, out);
    func::check(model, policy, out);
    reserved::check(model, policy, out);
    schema::check(model, policy, out);
}
