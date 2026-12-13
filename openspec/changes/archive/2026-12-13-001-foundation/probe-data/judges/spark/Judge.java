import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;

import org.apache.spark.sql.catalyst.parser.ParseException;
import org.apache.spark.sql.catalyst.parser.ParserInterface;

/**
 * Spark 官方解析器裁判（liannu 审计专用）。
 *
 * 铁律：只调用解析器的 parsePlan（纯语法解析，构建未解析的逻辑计划），绝不执行任何
 * 被裁定的语句，不创建表、不读写数据、不连接任何外部服务。
 *
 * 输入 TSV（一行一条，SQL 字段中反斜杠/制表符/换行已由 python 预先转义）：
 *   idx \t tag \t expected \t escaped_sql      （expected 为空串表示探针，无期望值）
 *
 * 分类规则（任务规定，不得更改）：
 *   正常返回                                  -> 合法
 *   抛 ParseException（catalyst.parser 包）    -> 不合法
 *   抛其他任何异常（含 SparkUpgradeException）  -> 其他，exception 记异常类名
 *
 * 输出 JSON 数组，UTF-8，每项：
 *   {"idx":0,"tag":"ro","sql":"...","official":"合法","official_msg":"","exception":""}
 *   expected 非空时额外带 "expected" 字段（自检文件用）。
 */
public class Judge {

  private static final String VERDICT_LEGAL = "\u5408\u6cd5";       // 合法
  private static final String VERDICT_ILLEGAL = "\u4e0d\u5408\u6cd5"; // 不合法
  private static final String VERDICT_OTHER = "\u5176\u4ed6";       // 其他

  public static void main(String[] args) throws Exception {
    if (args.length != 2) {
      System.err.println("usage: java -cp '<jars>/*' Judge.java <input.tsv> <output.json>");
      System.exit(2);
    }
    String inPath = args[0];
    String outPath = args[1];

    // 构造解析器：优先不走 SparkSession（直接 new SparkSqlParser()，conf 由 SQLConf.get()
    // 的内建 fallback 提供，即默认配置；进程最干净）；
    // 失败则按任务说明退回本地 SparkSession（local[1]，纯本地进程，不连任何外部服务）。
    // 注：Spark 4.3 中 SparkSqlParser 从 catalyst.parser 挪到了 sql.execution 包，
    //     且构造函数不再收 SQLConf（实测 javap 确认为无参构造）。
    ParserInterface parser;
    boolean direct = true;
    try {
      parser = new org.apache.spark.sql.execution.SparkSqlParser();
      parser.parsePlan("SELECT 1"); // 热身一发，确认直接模式真的可用（只解析不执行）
    } catch (Throwable t) {
      direct = false;
      System.err.println("[judge] direct SQLConf path failed: " + t.getClass().getName()
          + " :: " + t.getMessage() + " -> falling back to local SparkSession");
      org.apache.spark.sql.SparkSession spark = org.apache.spark.sql.SparkSession.builder()
          .master("local[1]")
          .appName("liannu-judge")
          .config("spark.sql.warehouse.dir",
              System.getProperty("liannu.warehouse", "./warehouse"))
          .getOrCreate();
      parser = spark.sessionState().sqlParser();
    }
    System.err.println("[judge] parser path: "
        + (direct ? "direct(new SparkSqlParser, no session)" : "local SparkSession"));

    StringBuilder out = new StringBuilder();
    out.append("[\n");
    boolean first = true;
    int n = 0, nLegal = 0, nIllegal = 0, nOther = 0;

    for (String line : Files.readAllLines(Paths.get(inPath), StandardCharsets.UTF_8)) {
      if (line.trim().isEmpty()) continue;
      String[] parts = line.split("\t", -1);
      if (parts.length != 4) {
        throw new IllegalStateException("bad tsv line (need exactly 4 fields): " + line);
      }
      String idx = parts[0];
      String tag = parts[1];
      String expected = parts[2];
      String sql = tsvUnescape(parts[3]);

      String verdict;
      String msg = "";
      String excName = "";
      try {
        parser.parsePlan(sql);
        verdict = VERDICT_LEGAL;
        nLegal++;
      } catch (Throwable t) {
        excName = t.getClass().getName();
        String m = t.getMessage();
        msg = (m == null) ? "" : truncate(m, 300);
        if (t instanceof ParseException) {
          verdict = VERDICT_ILLEGAL;
          nIllegal++;
        } else {
          verdict = VERDICT_OTHER;
          nOther++;
        }
      }
      n++;
      System.err.println("[judge] idx=" + idx + " verdict=" + verdict
          + (excName.isEmpty() ? "" : " exc=" + excName));

      StringBuilder item = new StringBuilder();
      item.append("  {\"idx\": ").append(idx);
      item.append(", \"tag\": \"").append(jesc(tag)).append("\"");
      item.append(", \"sql\": \"").append(jesc(sql)).append("\"");
      item.append(", \"official\": \"").append(jesc(verdict)).append("\"");
      item.append(", \"official_msg\": \"").append(jesc(msg)).append("\"");
      item.append(", \"exception\": \"").append(jesc(excName)).append("\"");
      if (!expected.isEmpty()) {
        item.append(", \"expected\": \"").append(jesc(expected)).append("\"");
      }
      item.append("}");
      if (!first) out.append(",\n");
      out.append(item);
      first = false;
    }

    out.append("\n]\n");
    Files.write(Paths.get(outPath), out.toString().getBytes(StandardCharsets.UTF_8));
    System.err.println("[judge] parsed " + n + " statements -> " + outPath
        + " (legal=" + nLegal + ", illegal=" + nIllegal + ", other=" + nOther + ")");
  }

  /** 截断到前 maxChars 个字符。 */
  private static String truncate(String s, int maxChars) {
    return (s.length() <= maxChars) ? s : s.substring(0, maxChars);
  }

  /** 最小 JSON 字符串转义：反斜杠、双引号、常见控制字符。 */
  private static String jesc(String s) {
    if (s == null) return "";
    StringBuilder b = new StringBuilder(s.length() + 16);
    for (int i = 0; i < s.length(); i++) {
      char c = s.charAt(i);
      switch (c) {
        case '\\': b.append("\\\\"); break;
        case '"':  b.append("\\\""); break;
        case '\n': b.append("\\n");  break;
        case '\r': b.append("\\r");  break;
        case '\t': b.append("\\t");  break;
        default:
          if (c < 0x20) b.append(String.format("\\u%04x", (int) c));
          else b.append(c);
      }
    }
    return b.toString();
  }

  /** 还原 python 侧的 TSV 字段转义（\t \n \r \\）。 */
  private static String tsvUnescape(String s) {
    StringBuilder b = new StringBuilder(s.length());
    for (int i = 0; i < s.length(); i++) {
      char c = s.charAt(i);
      if (c == '\\' && i + 1 < s.length()) {
        char nx = s.charAt(++i);
        if (nx == 't') b.append('\t');
        else if (nx == 'n') b.append('\n');
        else if (nx == 'r') b.append('\r');
        else if (nx == '\\') b.append('\\');
        else b.append(nx);
      } else {
        b.append(c);
      }
    }
    return b.toString();
  }
}
