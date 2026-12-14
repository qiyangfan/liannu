#![forbid(unsafe_code)]
//! Kani 玩具模型：KP-01 / KP-02 / KP-03 三条性质的递归树输入，
//! 以及「按名字查规则」的三种数据结构实验。
//!
//! 约定：
//! - 字母表压到最小：列名只用 c/d，值只用 v/w，名字只用 a/b/c。
//! - 递归建模函数 arb_*(depth)：kani::any() 选分支，按剩余深度递归。
//! - KP-01 谓词链取「链形」（右子恒为叶子），对应真实行级过滤是
//!   「一串列谓词的合取」的形状；KP-03 保留完全分支（两个子节点都递归），
//!   对应真实查询体的嵌套形状。两者的规模曲线分开量。

use kani::any;

// ============================================================
// 非确定性辅助
// ============================================================

/// 在两个字节里非确定地选一个（值字母表 {v,w}、列字母表 {c,d}）。
fn byte2(a: u8, b: u8) -> u8 {
    let x: u8 = kani::any();
    kani::assume(x == a || x == b);
    x
}

/// 在三个字节里非确定地选一个（名字字母表 {a,b,c}）。
fn byte3(a: u8, b: u8, c: u8) -> u8 {
    let x: u8 = kani::any();
    kani::assume(x == a || x == b || x == c);
    x
}

/// 0..=k 的非确定性选择（3 个 bool 折叠，越界折到 k）。
fn pick(k: u8) -> u8 {
    let v = kani::any::<bool>() as u8
        | ((kani::any::<bool>() as u8) << 1)
        | ((kani::any::<bool>() as u8) << 2);
    if v < k { v } else { k }
}

/// 0..=2 的小计数（InList 的值个数、策略子节点数等）。
fn count3() -> u8 {
    let v = kani::any::<bool>() as u8 | ((kani::any::<bool>() as u8) << 1);
    if v < 3 { v } else { 2 }
}

/// 0..=9 的限额。
fn limit9() -> u8 {
    let v: u8 = kani::any();
    kani::assume(v < 10);
    v
}

// ============================================================
// KP-01：行级谓词渲染不泄露值
// ============================================================

/// 谓词树（链形：二元节点右子恒为叶子）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pred {
    /// 合取：左子继续递归，右子是叶子（真实行级过滤是谓词链）。
    And(Box<Pred>, Box<Pred>),
    /// 析取（同上链形）。
    Or(Box<Pred>, Box<Pred>),
    Not(Box<Pred>),
    /// 列等于一个参数（值在模型里，但只许渲染参数名）。
    Eq { column: u8, value: u8 },
    /// 列属于 n 个参数（0..=2；真实引擎里只有个数没有值）。
    InList { column: u8, n: u8 },
}

fn arb_leaf_pred() -> Pred {
    if kani::any::<bool>() {
        Pred::Eq { column: byte2(b'c', b'd'), value: byte2(b'v', b'w') }
    } else {
        Pred::InList { column: byte2(b'c', b'd'), n: count3() }
    }
}

/// 递归建模函数：剩余深度 depth，每层 5 个分支。
fn arb_pred(depth: u32) -> Pred {
    if depth == 0 {
        return arb_leaf_pred();
    }
    match pick(4) {
        0 => Pred::And(Box::new(arb_pred(depth - 1)), Box::new(arb_leaf_pred())),
        1 => Pred::Or(Box::new(arb_pred(depth - 1)), Box::new(arb_leaf_pred())),
        2 => Pred::Not(Box::new(arb_pred(depth - 1))),
        3 => arb_leaf_pred(),
        _ => arb_leaf_pred(),
    }
}

/// 渲染进固定栈缓冲（纯函数，无堆分配）。
/// 参数名形如 :ds_0、:ds_1……值永不进文本。
struct Rend {
    buf: [u8; CAP_MAX],
    len: usize,
    next_param: u8,
}

pub const CAP_MAX: usize = 64;

fn put(r: &mut Rend, b: u8) {
    if r.len < CAP_MAX {
        r.buf[r.len] = b;
    }
    r.len += 1;
}

fn put_param(r: &mut Rend) {
    put(r, b':');
    put(r, b'd');
    put(r, b's');
    put(r, b'_');
    put(r, b'0' + (r.next_param & 7));
    r.next_param += 1;
}

fn render_pred(p: &Pred, r: &mut Rend) {
    match p {
        Pred::And(l, leaf) | Pred::Or(l, leaf) => {
            render_pred(l, r);
            match p {
                Pred::And(_, _) => put(r, b'&'),
                _ => put(r, b'|'),
            }
            render_leaf(leaf, r);
        }
        Pred::Not(inner) => {
            put(r, b'!');
            render_pred(inner, r);
        }
        other => render_leaf(other, r),
    }
}

fn render_leaf(p: &Pred, r: &mut Rend) {
    match p {
        Pred::Eq { column, .. } => {
            put(r, *column);
            put(r, b'=');
            put_param(r);
        }
        Pred::InList { column, n } => {
            put(r, *column);
            put(r, b' ');
            put(r, b'I');
            put(r, b'N');
            put(r, b' ');
            put(r, b'(');
            let mut i = 0;
            while i < *n {
                if i > 0 {
                    put(r, b',');
                }
                put_param(r);
                i += 1;
            }
            put(r, b')');
        }
        _ => unreachable!("leaf only"),
    }
}

/// 合法字符集：结构符号 + 列字母 c/d + 参数名字母（:ds_ + 数字）。
/// 值字母 v/w 不在其中——渲染出的任何 v/w 字节都算泄露。
fn char_ok(b: u8) -> bool {
    matches!(
        b,
        b'c' | b'd'
            | b':'
            | b's'
            | b'_'
            | b'0'..=b'7'
            | b'='
            | b' '
            | b'I'
            | b'N'
            | b'('
            | b')'
            | b','
            | b'&'
            | b'|'
            | b'!'
    )
}

/// KP-01 的被证明函数：渲染谓词树。
fn render(p: &Pred) -> Rend {
    let mut r = Rend { buf: [0; CAP_MAX], len: 0, next_param: 0 };
    render_pred(p, &mut r);
    r
}

/// KP-01 有效版 harness。depth 由泛型参数定，缓冲容量 CAP 也随之定。
#[kani::proof]
fn kp01_valid_d3() {
    run_kp01::<3>();
}

#[kani::proof]
fn kp01_valid_d1() {
    run_kp01::<1>();
}

#[kani::proof]
fn kp01_valid_d2() {
    run_kp01::<2>();
}

#[kani::proof]
fn kp01_valid_d4() {
    run_kp01::<4>();
}

#[kani::proof]
fn kp01_valid_d5() {
    run_kp01::<5>();
}

#[kani::proof]
fn kp01_valid_d6() {
    run_kp01::<6>();
}

#[kani::proof]
fn kp01_buggy_d2() {
    run_kp01_buggy::<2>();
}

fn run_kp01<const D: u32>() {
    let p = arb_pred(D);
    let r = render(&p);
    // 性质：渲染文本任何位置只出现合法字符（列名与参数名），值字母 v/w 不出现。
    // 全称量化用「非确定下标 + assume 在界内」表达，避免扫描循环推高 unwind。
    assert!(r.len <= CAP_MAX, "render overflow");
    let idx: usize = kani::any();
    kani::assume(idx < r.len);
    assert!(char_ok(r.buf[idx]), "KP-01 值泄露");
}

/// 故意写错的渲染：Eq 直接把值拼进文本（规格里的破坏场景）。
fn render_leaf_buggy(p: &Pred, r: &mut Rend) {
    match p {
        Pred::Eq { column, value } => {
            put(r, *column);
            put(r, b'=');
            put(r, b'\'');
            put(r, *value);
            put(r, b'\'');
        }
        Pred::InList { column, n } => {
            put(r, *column);
            put(r, b' ');
            put(r, b'I');
            put(r, b'N');
            put(r, b' ');
            put(r, b'(');
            let mut i = 0;
            while i < *n {
                if i > 0 {
                    put(r, b',');
                }
                put_param(r);
                i += 1;
            }
            put(r, b')');
        }
        _ => unreachable!("leaf only"),
    }
}

fn render_buggy(p: &Pred, r: &mut Rend) {
    match p {
        Pred::And(l, leaf) | Pred::Or(l, leaf) => {
            render_buggy(l, r);
            match p {
                Pred::And(_, _) => put(r, b'&'),
                _ => put(r, b'|'),
            }
            render_leaf_buggy(leaf, r);
        }
        Pred::Not(inner) => {
            put(r, b'!');
            render_buggy(inner, r);
        }
        other => render_leaf_buggy(other, r),
    }
}

fn run_kp01_buggy<const D: u32>() {
    let p = arb_pred(D);
    let mut r = Rend { buf: [0; CAP_MAX], len: 0, next_param: 0 };
    render_buggy(&p, &mut r);
    assert!(r.len <= CAP_MAX, "render overflow");
    let idx: usize = kani::any();
    kani::assume(idx < r.len);
    assert!(char_ok(r.buf[idx]), "KP-01 值泄露");
}

// ============================================================
// KP-02：策略合并只增不减
// ============================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenyKind {
    Table,
    Func,
    Schema,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deny {
    pub kind: DenyKind,
    pub name: u8, // a/b/c
}

/// 策略树：节点带拒绝清单与限额，子节点在堆上（Vec<Box>）。
#[derive(Clone, Debug)]
pub struct Policy {
    pub denies: Vec<Deny>,
    pub limit: Option<u8>,
    pub children: Vec<Box<Policy>>,
}

fn arb_deny() -> Deny {
    let k = pick(2);
    let kind = match k {
        0 => DenyKind::Table,
        1 => DenyKind::Func,
        _ => DenyKind::Schema,
    };
    Deny { kind, name: byte3(b'a', b'b', b'c') }
}

fn arb_denies() -> Vec<Deny> {
    // 每节点 0..=1 条：member 扫描对符号列表是平方级合取，列表长度直接决定
    // 公式规模——这是「为可证明而设计」的典型取舍。
    let mut v = Vec::new();
    if kani::any::<bool>() {
        v.push(arb_deny());
    }
    v
}

/// 递归建模函数：剩余深度 depth，每节点 0..=2 个子节点。
fn arb_policy(depth: u32) -> Policy {
    let mut children = Vec::new();
    if depth > 0 {
        let n = count3();
        let mut i = 0;
        while i < n {
            children.push(Box::new(arb_policy(depth - 1)));
            i += 1;
        }
    }
    Policy {
        denies: arb_denies(),
        limit: if kani::any::<bool>() { Some(limit9()) } else { None },
        children,
    }
}

/// 收集整棵树的 (name, kind) 成员（递归下钻）。
fn collect(p: &Policy, out: &mut Vec<Deny>) {
    let mut i = 0;
    while i < p.denies.len() {
        out.push(p.denies[i]);
        i += 1;
    }
    let mut j = 0;
    while j < p.children.len() {
        collect(&p.children[j], out);
        j += 1;
    }
}

fn member(list: &[Deny], d: &Deny) -> bool {
    let mut i = 0;
    while i < list.len() {
        if list[i] == *d {
            return true;
        }
        i += 1;
    }
    false
}

fn member_name(list: &[Deny], name: u8) -> bool {
    let mut i = 0;
    while i < list.len() {
        if list[i].name == name {
            return true;
        }
        i += 1;
    }
    false
}

/// 覆盖层的名字集合（扁平）。
fn names_of(list: &[Deny], out: &mut Vec<u8>) {
    let mut i = 0;
    while i < list.len() {
        if !member_name_raw(out, list[i].name) {
            out.push(list[i].name);
        }
        i += 1;
    }
}

fn member_name_raw(list: &[u8], name: u8) -> bool {
    let mut i = 0;
    while i < list.len() {
        if list[i] == name {
            return true;
        }
        i += 1;
    }
    false
}

/// 正确的合并：底层全部保留，覆盖层只增（同名取底层的 kind），限额取最小。
fn merge(base: &Policy, over: &Policy) -> Policy {
    let mut denies: Vec<Deny> = Vec::new();
    collect(base, &mut denies);
    let mut over_flat: Vec<Deny> = Vec::new();
    collect(over, &mut over_flat);
    let mut over_names: Vec<u8> = Vec::new();
    names_of(&over_flat, &mut over_names);
    // 覆盖层中底层没有的名字才加进来；底层已有的同名规则原样保留（只增不减）。
    let mut i = 0;
    while i < over_flat.len() {
        let d = over_flat[i];
        if !member(&denies, &d) && !member_name(&denies, d.name) {
            denies.push(d);
        }
        i += 1;
    }
    let limit = match (base.limit, over.limit) {
        (Some(a), Some(b)) => Some(if a < b { a } else { b }),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    Policy { denies, limit, children: Vec::new() }
}

/// 故意写错的合并：同名时用覆盖层顶掉底层（覆盖层可以移除底层的一条保留成员）。
fn merge_buggy(base: &Policy, over: &Policy) -> Policy {
    let mut denies: Vec<Deny> = Vec::new();
    collect(base, &mut denies);
    let mut over_flat: Vec<Deny> = Vec::new();
    collect(over, &mut over_flat);
    let mut i = 0;
    while i < over_flat.len() {
        let d = over_flat[i];
        // 错处：同名（不看 kind）就把底层的规则删掉，换成覆盖层的。
        let mut j = 0;
        let mut replaced = false;
        while j < denies.len() {
            if denies[j].name == d.name {
                denies[j] = d;
                replaced = true;
            }
            j += 1;
        }
        let _ = replaced;
        if !member(&denies, &d) {
            denies.push(d);
        }
        i += 1;
    }
    // 错处2：限额直接抄覆盖层的（可以放大）。
    let limit = if over.limit.is_some() { over.limit } else { base.limit };
    Policy { denies, limit, children: Vec::new() }
}

// 深度用编译期常量：每个深度一个 harness（策略树节点数 ≤ 2^D 级，逐档定 unwind）。
const P1: u32 = 1;
const P2: u32 = 2;
const P3: u32 = 3;

fn run_kp02(d: u32) {
    let base = if d == P1 { arb_policy(P1) } else if d == P2 { arb_policy(P2) } else { arb_policy(P3) };
    let over = if d == P1 { arb_policy(P1) } else if d == P2 { arb_policy(P2) } else { arb_policy(P3) };
    let merged = merge(&base, &over);
    let mut base_flat: Vec<Deny> = Vec::new();
    collect(&base, &mut base_flat);
    let mut merged_flat: Vec<Deny> = Vec::new();
    collect(&merged, &mut merged_flat);
    // 性质1：底层的每个成员都在合并结果里。
    let mut i = 0;
    while i < base_flat.len() {
        assert!(member(&merged_flat, &base_flat[i]), "KP-02 底层成员被移除");
        i += 1;
    }
    // 性质2：合并后的限额不大于底层的。
    if let (Some(base_l), Some(m_l)) = (base.limit, merged.limit) {
        assert!(m_l <= base_l, "KP-02 限额被放大");
    }
    if let (Some(_), None) = (base.limit, merged.limit) {
        assert!(false, "KP-02 限额被移除");
    }
}

fn run_kp02_buggy(d: u32) {
    let base = if d == P1 { arb_policy(P1) } else if d == P2 { arb_policy(P2) } else { arb_policy(P3) };
    let over = if d == P1 { arb_policy(P1) } else if d == P2 { arb_policy(P2) } else { arb_policy(P3) };
    let merged = merge_buggy(&base, &over);
    let mut base_flat: Vec<Deny> = Vec::new();
    collect(&base, &mut base_flat);
    let mut merged_flat: Vec<Deny> = Vec::new();
    collect(&merged, &mut merged_flat);
    let mut i = 0;
    while i < base_flat.len() {
        assert!(member(&merged_flat, &base_flat[i]), "KP-02 底层成员被移除");
        i += 1;
    }
    if let (Some(base_l), Some(m_l)) = (base.limit, merged.limit) {
        assert!(m_l <= base_l, "KP-02 限额被放大");
    }
}

#[kani::proof]
fn kp02_valid_d1() {
    run_kp02(P1);
}

#[kani::proof]
fn kp02_valid_d2() {
    run_kp02(P2);
}

#[kani::proof]
fn kp02_buggy_d1() {
    run_kp02_buggy(P1);
}

// ============================================================
// KP-03：根分类的穷尽正确
// ============================================================

/// 查询体九种节点（对齐 code-design 3.2 的 BodyKind / SetExpr 形状）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    Select,
    Table,                     // `TABLE t` 简写
    SetOp(Box<Body>, Box<Body>), // 集合运算，两个子查询体
    Subquery(Box<Body>),       // 括号包着的查询体（递归下钻）
    Values,                    // 按规格拦截
    Write(WriteKind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteKind {
    Insert,
    Update,
    Delete,
    Merge,
}

/// 递归建模函数：剩余深度 depth，每层 9 个分支，完全分支（两个子节点都递归）。
fn arb_body(depth: u32) -> Body {
    if depth == 0 {
        return match pick(5) {
            0 => Body::Select,
            1 => Body::Table,
            2 => Body::Values,
            3 => Body::Write(WriteKind::Insert),
            _ => Body::Write(WriteKind::Update),
        };
    }
    match pick(8) {
        0 => Body::Select,
        1 => Body::Table,
        2 => Body::SetOp(Box::new(arb_body(depth - 1)), Box::new(arb_body(depth - 1))),
        3 => Body::Subquery(Box::new(arb_body(depth - 1))),
        4 => Body::Values,
        5 => Body::Write(WriteKind::Insert),
        6 => Body::Write(WriteKind::Update),
        7 => Body::Write(WriteKind::Delete),
        _ => Body::Write(WriteKind::Merge),
    }
}

/// 树里有没有写节点（递归下钻；括号里的 Merge/Delete 算写）。
fn has_write(b: &Body) -> bool {
    match b {
        Body::SetOp(l, r) => has_write(l) || has_write(r),
        Body::Subquery(inner) => has_write(inner),
        Body::Write(_) => true,
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    ReadOnly,
    Blocked,
}

/// 正确的分类：对齐引擎的合成判定（根分类 + 嵌套写检查）——
/// 集合运算要看两个子节点，括号递归剥掉，其余按节点类型。
fn classify(b: &Body) -> Class {
    match b {
        Body::Select | Body::Table => Class::ReadOnly,
        Body::SetOp(l, r) => {
            if classify(l) == Class::Blocked || classify(r) == Class::Blocked {
                Class::Blocked
            } else {
                Class::ReadOnly
            }
        }
        Body::Subquery(inner) => classify(inner),
        Body::Values => Class::Blocked,
        Body::Write(_) => Class::Blocked,
    }
}

/// 故意写错的分类：Merge 没被判拦截（第 1 代缺陷形态）。
fn classify_buggy(b: &Body) -> Class {
    match b {
        Body::Select | Body::Table => Class::ReadOnly,
        Body::SetOp(_, _) => Class::ReadOnly,
        Body::Subquery(inner) => classify_buggy(inner),
        Body::Values => Class::Blocked,
        Body::Write(WriteKind::Merge) => Class::ReadOnly, // 错处：Merge 漏判
        Body::Write(_) => Class::Blocked,
    }
}

// 深度用编译期常量：每个深度一个 harness。
const D1: u32 = 1;
const D2: u32 = 2;
const D3: u32 = 3;
const D4: u32 = 4;
const D5: u32 = 5;
const D6: u32 = 6;

#[kani::proof]
fn kp03_valid_d1() {
    let b = arb_body(D1);
    let w = has_write(&b);
    let c = classify(&b);
    // 性质：有写节点必判拦截；判为只读则必无写节点（VALUES 按规格单独拦截，
    // 「没有第三种」由 Class 只有两个变体在类型上保证）。
    if w {
        assert_eq!(c, Class::Blocked, "KP-03 写节点被当成只读");
    }
    if c == Class::ReadOnly {
        assert!(!w, "KP-03 只读判定漏了写节点");
    }
}

#[kani::proof]
fn kp03_valid_d2() {
    let b = arb_body(D2);
    let w = has_write(&b);
    let c = classify(&b);
    if w {
        assert_eq!(c, Class::Blocked, "KP-03 写节点被当成只读");
    }
    if c == Class::ReadOnly {
        assert!(!w, "KP-03 只读判定漏了写节点");
    }
}

#[kani::proof]
fn kp03_valid_d3() {
    let b = arb_body(D3);
    let w = has_write(&b);
    let c = classify(&b);
    if w {
        assert_eq!(c, Class::Blocked, "KP-03 写节点被当成只读");
    }
    if c == Class::ReadOnly {
        assert!(!w, "KP-03 只读判定漏了写节点");
    }
}

#[kani::proof]
fn kp03_valid_d4() {
    let b = arb_body(D4);
    let w = has_write(&b);
    let c = classify(&b);
    if w {
        assert_eq!(c, Class::Blocked, "KP-03 写节点被当成只读");
    }
    if c == Class::ReadOnly {
        assert!(!w, "KP-03 只读判定漏了写节点");
    }
}

#[kani::proof]
fn kp03_valid_d5() {
    let b = arb_body(D5);
    let w = has_write(&b);
    let c = classify(&b);
    if w {
        assert_eq!(c, Class::Blocked, "KP-03 写节点被当成只读");
    }
    if c == Class::ReadOnly {
        assert!(!w, "KP-03 只读判定漏了写节点");
    }
}

#[kani::proof]
fn kp03_valid_d6() {
    let b = arb_body(D6);
    let w = has_write(&b);
    let c = classify(&b);
    if w {
        assert_eq!(c, Class::Blocked, "KP-03 写节点被当成只读");
    }
    if c == Class::ReadOnly {
        assert!(!w, "KP-03 只读判定漏了写节点");
    }
}

#[kani::proof]
fn kp03_buggy_d1() {
    let b = arb_body(D1);
    let w = has_write(&b);
    let c = classify_buggy(&b);
    if w {
        assert_eq!(c, Class::Blocked, "KP-03 写节点被当成只读");
    }
    if c == Class::ReadOnly {
        assert!(!w, "KP-03 只读判定漏了写节点");
    }
}

#[kani::proof]
fn kp03_buggy_d2() {
    let b = arb_body(D2);
    let w = has_write(&b);
    let c = classify_buggy(&b);
    if w {
        assert_eq!(c, Class::Blocked, "KP-03 写节点被当成只读");
    }
    if c == Class::ReadOnly {
        assert!(!w, "KP-03 只读判定漏了写节点");
    }
}

// ============================================================
// 数据结构实验：按名字在策略里查规则
// ============================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    pub id: u8,
}

fn nondet_rule() -> Rule {
    Rule { id: kani::any() }
}

/// 名字转 String：从 {a,b,c} 里选，确定性映射，避免 from_utf8 检查开销。
fn nondet_name_string() -> String {
    match byte3(b'a', b'b', b'c') {
        b'a' => String::from("a"),
        b'b' => String::from("b"),
        _ => String::from("c"),
    }
}

/// 线性扫描基准：给定名字找规则（最后一个同名者）。
fn linear_scan(pairs: &[(String, Rule)], name: &str) -> Option<Rule> {
    let mut found = None;
    let mut i = 0;
    while i < pairs.len() {
        if pairs[i].0.as_str() == name {
            found = Some(pairs[i].1);
        }
        i += 1;
    }
    found
}

fn make_pairs(n: usize) -> Vec<(String, Rule)> {
    let mut v = Vec::new();
    let mut i = 0;
    while i < n {
        v.push((nondet_name_string(), nondet_rule()));
        i += 1;
    }
    v
}

/// 约束三对键两两不同，避免「同名后者顶掉前者」的语义分歧。
fn assume_distinct(pairs: &[(String, Rule)]) {
    let mut i = 0;
    while i < pairs.len() {
        let mut j = 0;
        while j < pairs.len() {
            if i != j {
                kani::assume(pairs[i].0 != pairs[j].0);
            }
            j += 1;
        }
        i += 1;
    }
}

/// 确定性哈希器（FNV-1a）。HashMap 默认的 RandomState 在 macOS 上读系统熵
/// （CCRandomGenerateBytes），Kani 不支持该外部调用；证明里必须换掉它。
#[derive(Default, Clone)]
pub struct FnvHasher(u64);
impl std::hash::Hasher for FnvHasher {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 ^= *b as u64;
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
}
pub type DetHashMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<FnvHasher>>;

fn run_ds_hashmap() {
    let pairs = make_pairs(3);
    assume_distinct(&pairs);
    let mut map: DetHashMap<String, Rule> = std::collections::HashMap::default();
    let mut i = 0;
    while i < pairs.len() {
        map.insert(pairs[i].0.clone(), pairs[i].1);
        i += 1;
    }
    let q = nondet_name_string();
    let got = map.get(&q).copied();
    let want = linear_scan(&pairs, &q);
    assert_eq!(got, want, "HashMap 查询与线性扫描不一致");
}

fn run_ds_btree() {
    let pairs = make_pairs(3);
    assume_distinct(&pairs);
    let mut map: std::collections::BTreeMap<String, Rule> = std::collections::BTreeMap::new();
    let mut i = 0;
    while i < pairs.len() {
        map.insert(pairs[i].0.clone(), pairs[i].1);
        i += 1;
    }
    let q = nondet_name_string();
    let got = map.get(&q).copied();
    let want = linear_scan(&pairs, &q);
    assert_eq!(got, want, "BTreeMap 查询与线性扫描不一致");
}

fn run_ds_sorted_vec() {
    let pairs = make_pairs(3);
    assume_distinct(&pairs);
    // 插入排序（键互异，稳定与否不影响结果），保持按名字排序、去重。
    let mut sorted: Vec<(String, Rule)> = Vec::new();
    let mut i = 0;
    while i < pairs.len() {
        let (k, r) = (pairs[i].0.clone(), pairs[i].1);
        let mut pos = sorted.len();
        while pos > 0 && sorted[pos - 1].0.as_str() > k.as_str() {
            pos -= 1;
        }
        if pos == 0 || sorted[pos - 1].0.as_str() != k.as_str() {
            sorted.insert(pos, (k, r));
        }
        i += 1;
    }
    // 二分查找（被证明函数）。
    let q = nondet_name_string();
    let got = binary_search_lookup(&sorted, &q);
    let want = linear_scan(&pairs, &q);
    assert_eq!(got, want, "排序 Vec 查询与线性扫描不一致");
}

fn binary_search_lookup(v: &[(String, Rule)], name: &str) -> Option<Rule> {
    let mut lo: usize = 0;
    let mut hi: usize = v.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let ord = v[mid].0.as_str().cmp(name);
        if ord == std::cmp::Ordering::Equal {
            return Some(v[mid].1);
        } else if ord == std::cmp::Ordering::Less {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    None
}

#[kani::proof]
fn ds_hashmap() {
    run_ds_hashmap();
}

#[kani::proof]
fn ds_btree() {
    run_ds_btree();
}

#[kani::proof]
fn ds_sorted_vec() {
    run_ds_sorted_vec();
}

// 冒烟 harness：最小非确定性 + 一次断言。
#[kani::proof]
fn smoke() {
    let x: u8 = kani::any();
    kani::assume(x < 10);
    assert!(x < 10);
}
