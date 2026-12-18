//! MCP 面的门禁（016 任务 1.2 / 规格「服务不依赖数据库驱动」）：
//! 核心库 liannu 的依赖树 SHALL NOT 含 tokio 或任何数据库驱动——
//! rmcp/tokio 只允许出现在 liannu-cli（MCP 传输与运行时所在）。

// cargo tree 子进程是门禁的一部分；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

fn workspace_member_deps(member: &str) -> String {
    let out = std::process::Command::new("cargo")
        .args(["tree", "-p", member, "-e", "no-dev", "--prefix", "none"])
        .output()
        .expect("cargo tree");
    assert!(out.status.success(), "cargo tree {member} failed");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn assert_absent(tree: &str, member: &str, forbidden: &[&str]) {
    for line in tree.lines() {
        let crate_name = line
            .trim()
            .split(' ')
            .next()
            .unwrap_or("")
            .split(" v")
            .next()
            .unwrap_or("")
            .to_string();
        for f in forbidden {
            assert_ne!(
                crate_name, *f,
                "{member} 的依赖树不得包含 {f}（红线：核心库零 IO / 服务不依赖数据库驱动）"
            );
        }
    }
}

#[test]
fn core_dependency_tree_stays_clean() {
    let tree = workspace_member_deps("liannu");
    // 核心库零 IO：tokio 是 MCP 传输的运行时，只许进 liannu-cli。
    assert_absent(&tree, "liannu", &["tokio", "rmcp"]);
    // 服务不依赖数据库驱动（规格红线）。
    assert_absent(
        &tree,
        "liannu",
        &[
            "sqlx",
            "postgres",
            "mysql_async",
            "rusqlite",
            "duckdb",
            "reqwest",
            "ureq",
            "isahc",
            "awc",
            "surf",
            "attohttpc",
            "curl",
        ],
    );
}

#[test]
fn server_dependency_tree_has_no_database_drivers() {
    // liannu-server（HTTP 边车）同样不得引入数据库驱动。
    let tree = workspace_member_deps("liannu-server");
    assert_absent(
        &tree,
        "liannu-server",
        &["sqlx", "postgres", "mysql_async", "rusqlite", "duckdb"],
    );
}
