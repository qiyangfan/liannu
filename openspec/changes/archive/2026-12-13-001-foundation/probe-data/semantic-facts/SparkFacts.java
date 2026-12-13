import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Spark 4.3.0 实测（liannu 方言事实审计专用）。
 * 只做 spark.sql(q).queryExecution().analyzed()（名字解析与分组检查），
 * 绝不执行查询、不产生 action；表是临时视图（SELECT 1 形式，惰性，无数据读写）。
 */
public class SparkFacts {
    static String[][] FACTS = {
        {"group_alias", "SELECT x + 1 AS z FROM t GROUP BY z"},
        {"group_ordinal", "SELECT x FROM t GROUP BY 1"},
        {"group_same_expr", "SELECT x + 1 FROM t GROUP BY x + 1"},
        {"group_non_selected", "SELECT count(*) FROM t GROUP BY y"},
        {"select_ungrouped", "SELECT x, y FROM t GROUP BY x"},
        {"fd_pk", "SELECT pk, x FROM t GROUP BY pk"},
        {"order_alias", "SELECT x + 1 AS z FROM t ORDER BY z"},
        {"order_ordinal", "SELECT x FROM t ORDER BY 1"},
        {"distinct_order_non_selected", "SELECT DISTINCT x FROM t ORDER BY y"},
        {"having_agg_no_group", "SELECT x FROM t HAVING count(*) > 1"},
        {"having_nonagg_no_group", "SELECT x FROM t HAVING x > 1"},
        {"where_alias_input_absent", "SELECT x + 1 AS z FROM t WHERE z > 1"},
        {"having_alias", "SELECT x, count(*) AS n FROM t GROUP BY x HAVING n > 1"},
        {"group_alias_input_conflict", "SELECT x AS y, y AS y FROM t GROUP BY y"},
        {"union_col_count", "SELECT x FROM t UNION SELECT x, y FROM t"},
        {"fd_join", "SELECT t.pk, t.x, u.x FROM t JOIN u ON t.pk = u.pk GROUP BY t.pk"},
        {"fd_subquery", "SELECT s.pk, s.x FROM (SELECT pk, x FROM t) s GROUP BY s.pk"},
        {"where_alias_input_exists", "SELECT y AS x FROM t WHERE x > 1"},
        {"group_alias_input_conflict_single", "SELECT x AS y FROM t GROUP BY y"},
        {"order_alias_input_conflict", "SELECT y AS x FROM t ORDER BY x"},
    };

    static String shortMsg(String m) {
        String s = String.valueOf(m).replace("\n", " ");
        return s.length() > 240 ? s.substring(0, 240) : s;
    }

    public static void main(String[] args) throws Exception {
        org.apache.spark.sql.SparkSession spark = org.apache.spark.sql.SparkSession.builder()
            .master("local[1]").appName("liannu-facts")
            .config("spark.ui.enabled", "false")
            .getOrCreate();
        spark.sparkContext().setLogLevel("ERROR");
        // 临时视图：SELECT 常量惰性视图，建视图不执行底层查询，探针语句只分析不执行
        spark.sql("CREATE OR REPLACE TEMP VIEW t AS SELECT 1 AS x, 2 AS y, 3 AS pk, 4 AS a");
        spark.sql("CREATE OR REPLACE TEMP VIEW u AS SELECT 3 AS pk, 5 AS x");
        String version = spark.version();

        List<Map<String, Object>> out = new ArrayList<>();
        for (String[] f : FACTS) {
            String key = f[0], sql = f[1];
            Map<String, Object> row = new LinkedHashMap<>();
            row.put("key", key);
            try {
                spark.sql(sql).queryExecution().analyzed();
                row.put("verdict", "接受");
                row.put("detail", "");
            } catch (Throwable t) {
                String cls = t.getClass().getName();
                // AnalysisException/ParseException 及其子类都按「拒绝（分析不过）」计
                if (cls.contains("AnalysisException") || cls.contains("ParseException")) {
                    row.put("verdict", "拒绝");
                    row.put("detail", cls.substring(cls.lastIndexOf('.') + 1) + ": " + shortMsg(t.getMessage()));
                } else {
                    row.put("verdict", "其他");
                    row.put("detail", cls + ": " + shortMsg(t.getMessage()));
                }
            }
            row.put("version", version);
            out.add(row);
            System.err.println(key + " " + row.get("verdict"));
        }
        String json = new com.fasterxml.jackson.databind.ObjectMapper()
            .writerWithDefaultPrettyPrinter().writeValueAsString(out);
        Files.write(Paths.get(args.length > 0 ? args[0]
            : "spark_results.json"),
            json.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        System.err.println("done");
        spark.stop();
    }
}
