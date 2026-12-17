//! 模糊目标的共享件：结构化生成器（fuzzing 规格「专挑嵌套与方言特有写法」）与
//! 十四种方言名。关键字与方言特有写法取自方言数据文件的登记面（执行注释、锁
//! 提示、伪列、保留表名等）。

/// 全部方言名（与 `liannu dialects --json` 同一口径）。
pub const DIALECT_NAMES: [&str; 14] = [
    "postgres", "mysql", "sqlite", "oracle", "mssql", "clickhouse", "duckdb",
    "hive", "spark", "bigquery", "snowflake", "redshift", "databricks", "teradata",
];

/// 方言特有写法尾缀（结构化生成的探针面）。
const TAILS: [&str; 8] = [
    "",
    " FOR UPDATE",
    " /* normal comment */",
    " /*! exec comment */",
    " WITH (UPDLOCK)",
    " FETCH FIRST 5 ROWS ONLY",
    " OFFSET 3 ROWS",
    " LOCK IN SHARE MODE",
];

const IDENT_POOL: [&str; 8] = ["x", "y", "pk", "a", "amount", "customer_id", "order_id", "name"];
const TABLE_POOL: [&str; 6] = ["t", "u", "orders", "users", "pg_class", "sqlite_master"];
pub const FUNC_POOL: [&str; 10] = [
    "count", "sum", "rand", "random", "pg_sleep", "sleep", "GETDATE", "now",
    "pg_read_file", "url",
];

/// 从字节流取值的确定性生成器：同样字节产出同样语句（可复现回归）。
pub struct Gen<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Gen<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Gen { data, pos: 0 }
    }

    pub fn byte(&mut self) -> u8 {
        let b = self.data.get(self.pos).copied().unwrap_or(0x61);
        self.pos += 1;
        b
    }

    pub fn pick<'s>(&mut self, xs: &[&'s str]) -> &'s str {
        xs[self.byte() as usize % xs.len()]
    }

    pub fn ident(&mut self) -> String {
        let base = self.pick(&IDENT_POOL);
        let n = self.byte() % 3;
        if n == 0 {
            base.to_string()
        } else {
            format!("{base}_{}", self.byte() % 10)
        }
    }
}

/// 结构化生成：CTE 嵌套、集合运算、方言尾缀三类模板，按字节选择。
pub fn structured_sql(g: &mut Gen) -> String {
    let t = g.pick(&TABLE_POOL);
    let i1 = g.ident();
    let i2 = g.ident();
    let n = g.byte() % 9;
    let tail = g.pick(&TAILS);
    match g.byte() % 4 {
        0 => format!(
            "WITH cte AS (SELECT {i1} FROM {t} WHERE {i1} > {n}) \
             SELECT {t}.{i1} FROM {t} JOIN cte ON {t}.{i2} = cte.{i1}{tail}"
        ),
        1 => format!(
            "SELECT {f}({i1}) FROM {t} GROUP BY {i1} HAVING count(*) > {n} \
             UNION SELECT {i1} FROM {t}{tail}",
            f = g.pick(&FUNC_POOL)
        ),
        2 => format!(
            "SELECT * FROM {t} WHERE {i1} IN ({n}, {n}) ORDER BY {i1} LIMIT 5{tail}"
        ),
        _ => format!(
            "SELECT {i1}, {i2} FROM {t} WHERE {i1} = '{s}' OR {i2} LIKE '{p}%'\n; DROP TABLE {t}",
            s = g.pick(&IDENT_POOL),
            p = g.pick(&IDENT_POOL)
        ),
    }
}

#[cfg(test)]
mod tests {
    //! fuzzing 规格「能生成带 CTE 的嵌套查询」场景：生成器一千次产出统计。

    use super::*;

    #[test]
    fn structured_generator_covers_required_shapes() {
        const MARKERS: [&str; 6] = [
            "FOR UPDATE",
            "/*!",
            "UPDLOCK",
            "FETCH FIRST",
            "OFFSET",
            "LOCK IN SHARE MODE",
        ];
        let mut with_cte = 0;
        let mut setop = 0;
        let mut seen_markers = 0;
        for seed in 0u32..1000 {
            // xorshift 铺满 24 字节：种子逐位散开，避免字节选择退化成常量
            let mut x = seed | 1;
            let bytes: Vec<u8> = (0..24)
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    x as u8
                })
                .collect();
            let mut g = Gen::new(&bytes);
            let sql = structured_sql(&mut g);
            if sql.contains("WITH cte") {
                with_cte += 1;
            }
            if sql.contains("UNION") {
                setop += 1;
            }
            if MARKERS.iter().any(|m| sql.contains(m)) {
                seen_markers += 1;
            }
            assert!(!sql.is_empty());
        }
        assert!(with_cte > 0, "一千次生成里没有 CTE 嵌套");
        assert!(setop > 0, "一千次生成里没有集合运算");
        assert!(seen_markers >= 100, "方言特有写法只出现 {seen_markers} 次");
    }
}
