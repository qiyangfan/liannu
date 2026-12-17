import com.google.zetasql.LanguageOptions;
import com.google.zetasql.Parser;

import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;

/**
 * BigQuery 语法裁判（ZetaSQL 2025.12.1）。
 *
 * 关键事实（2025.12.1 版）：
 * - Maven 包里没有纯 Java 解析器；com.google.zetasql.Parser.parseScript/parseStatement 是 gRPC 客户端，
 *   经 ServiceLoader 找 com.google.zetasql.ClientChannelProvider（由 zetasql-jni-channel jar 提供，
 *   它把 classpath 上本地库 jar 里的 liblocal_service_jni.dylib/.so 解压到临时文件并 System.load，
 *   再在进程内起本地 gRPC 服务）。因此本地库只有 x86_64，JVM 也必须是 x86_64。
 * - 只做语法解析：不建 catalog、不调 Analyzer/analyze 系入口，表不存在不影响判定。
 *
 * 输入：转义 TSV（###RECORD###\tidx\ttag\tsql），由 work-zeta/mkinput.py 生成。
 * 输出：JSON Lines，每行 {"idx","tag","official","official_msg","exception"}。
 *
 * 分类规则（固定，与任务要求对应）：
 *   正常返回 -> 合法
 *   语法错误异常 -> 不合法（本版没有 SqlSyntaxException 类；语法错误表现为
 *     com.google.zetasql.SqlException，其 cause 是 io.grpc.StatusRuntimeException 且
 *     gRPC 状态码为 INVALID_ARGUMENT——即解析器拒绝该文本）
 *   其他任何异常 -> 其他（exception 记异常类名，official_msg 记消息前 300 字符）
 */
public class Judge {

  record Result(String official, String msg, String exception) {}

  static final String JAVA_ARCH = System.getProperty("os.arch");
  static final String JAVA_VENDOR = System.getProperty("java.vendor") + " " + System.getProperty("java.version");

  static String unescape(String s) {
    StringBuilder b = new StringBuilder();
    for (int i = 0; i < s.length(); i++) {
      char c = s.charAt(i);
      if (c == '\\' && i + 1 < s.length()) {
        char n = s.charAt(++i);
        switch (n) {
          case 'n' -> b.append('\n');
          case 'r' -> b.append('\r');
          case 't' -> b.append('\t');
          case '\\' -> b.append('\\');
          default -> { b.append('\\'); b.append(n); }
        }
      } else {
        b.append(c);
      }
    }
    return b.toString();
  }

  static String jsonEsc(String s) {
    StringBuilder b = new StringBuilder();
    for (int i = 0; i < s.length(); i++) {
      char c = s.charAt(i);
      switch (c) {
        case '"' -> b.append("\\\"");
        case '\\' -> b.append("\\\\");
        case '\n' -> b.append("\\n");
        case '\r' -> b.append("\\r");
        case '\t' -> b.append("\\t");
        case '\b' -> b.append("\\b");
        case '\f' -> b.append("\\f");
        default -> {
          if (c < 0x20) b.append(String.format("\\u%04x", (int) c));
          else b.append(c);
        }
      }
    }
    return b.toString();
  }

  static String firstChars(String s, int n) {
    if (s == null) return "";
    return s.length() <= n ? s : s.substring(0, n);
  }

  static boolean isSyntaxError(Throwable t) {
    Throwable c = t.getCause();
    if (c instanceof com.google.zetasql.io.grpc.StatusRuntimeException sre) {
      return sre.getStatus().getCode() == com.google.zetasql.io.grpc.Status.Code.INVALID_ARGUMENT;
    }
    return false;
  }

  static Result judge(String sql) {
    try {
      Parser.parseScript(sql, new LanguageOptions());
      return new Result("合法", "", "");
    } catch (com.google.zetasql.SqlException e) {
      if (isSyntaxError(e)) {
        return new Result("不合法", firstChars(e.getMessage(), 300), e.getClass().getName());
      }
      return new Result("其他", firstChars(e.getMessage(), 300), e.getClass().getName());
    } catch (Throwable t) {
      String msg = t.getMessage() != null ? t.getMessage() : t.toString();
      return new Result("其他", firstChars(msg, 300), t.getClass().getName());
    }
  }

  public static void main(String[] args) throws IOException {
    if (args.length != 2) {
      System.err.println("usage: Judge <input.tsv> <output.jsonl>");
      System.exit(2);
    }
    System.err.println("java: " + JAVA_VENDOR + " arch=" + JAVA_ARCH);
    try (BufferedReader in = Files.newBufferedReader(Paths.get(args[0]), StandardCharsets.UTF_8);
         BufferedWriter out = Files.newBufferedWriter(Paths.get(args[1]), StandardCharsets.UTF_8)) {
      String line;
      while ((line = in.readLine()) != null) {
        if (line.isEmpty()) continue;
        String[] parts = line.split("\t", 4);
        if (parts.length != 4 || !parts[0].equals("###RECORD###")) {
          throw new IOException("bad input line: " + firstChars(line, 80));
        }
        String idx = parts[1];
        String tag = parts[2];
        String sql = unescape(parts[3]);
        Result r = judge(sql);
        out.write("{\"idx\":" + idx + ",\"tag\":\"" + jsonEsc(tag)
            + "\",\"official\":\"" + jsonEsc(r.official())
            + "\",\"official_msg\":\"" + jsonEsc(r.msg())
            + "\",\"exception\":\"" + jsonEsc(r.exception()) + "\"}");
        out.write("\n");
        System.err.println("idx=" + idx + " tag=" + tag + " -> " + r.official()
            + (r.exception().isEmpty() ? "" : " (" + r.exception() + ")"));
      }
    }
  }
}
