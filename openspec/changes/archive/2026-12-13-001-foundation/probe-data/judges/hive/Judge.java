import org.apache.hadoop.hive.conf.HiveConf;
import org.apache.hadoop.hive.ql.parse.ASTNode;
import org.apache.hadoop.hive.ql.parse.ParseException;
import org.apache.hadoop.hive.ql.parse.ParseDriver;
import org.apache.hadoop.hive.ql.parse.ParseResult;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

/**
 * Hive 官方语法裁判（只解析，绝不执行）。
 *
 * 用法：java -cp "<jars 目录>/*" Judge.java
 * 从 stdin 读长度前缀协议的 SQL 文本流，对每条调用 ParseDriver.parse，把结果写回 stdout。
 * 全程不连 metastore / HDFS / 任何外部服务，不建表，不读写数据；SQL 只作为文本交给解析器。
 *
 * 协议（避免 SQL 内含换行、消息内含任意字符导致错位）：
 *   请求：一行十进制字节长度 L；随后 L 个字节（UTF-8 的 SQL 原文）；最后换行。
 *   响应：一行 "判定\t异常类名\t消息字节数 M"；随后 M 个原始字节（异常消息原文，可含换行）；最后换行。
 * stdin 到 EOF 退出。
 *
 * 分类规则（固定，不得改动）：
 *   正常返回 -> 合法
 *   org.apache.hadoop.hive.ql.parse.ParseException -> 不合法
 *   org.apache.hadoop.hive.ql.parse.SemanticException -> 其他
 *   其他任何 Throwable -> 其他
 */
public class Judge {

    /** 描述异常：对初始化类错误补齐原因链，定位缺失的类。 */
    private static String describe(Throwable t) {
        StringBuilder sb = new StringBuilder();
        Throwable cur = t;
        int depth = 0;
        while (cur != null && depth < 5) {
            if (depth > 0) {
                sb.append(" <= cause: ");
            }
            sb.append(cur.getClass().getName());
            if (cur.getMessage() != null) {
                sb.append(": ").append(cur.getMessage());
            }
            cur = cur.getCause() == cur ? null : cur.getCause();
            depth++;
        }
        return sb.toString();
    }
    public static void main(String[] args) throws Exception {
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintStream out = new PrintStream(System.out, true, "UTF-8");

        HiveConf conf = null;
        String initError = "";
        try {
            conf = new HiveConf();
        } catch (Throwable t) {
            initError = t.getClass().getName() + ": " + t.getMessage();
        }

        String lenLine;
        while ((lenLine = in.readLine()) != null) {
            lenLine = lenLine.trim();
            if (lenLine.isEmpty()) {
                continue;
            }
            int len = Integer.parseInt(lenLine);
            char[] buf = new char[len];
            int got = 0;
            while (got < len) {
                int r = in.read(buf, got, len - got);
                if (r < 0) {
                    break;
                }
                got += r;
            }
            String sql = new String(buf, 0, got);
            if (got < len) {
                // 不足长时吃掉残余行，防止协议错位
                in.readLine();
            }

            String verdict;
            String exClass = "";
            String msg = "";
            if (conf == null) {
                verdict = "其他";
                exClass = "JudgeInitError";
                msg = "HiveConf 初始化失败: " + initError;
            } else {
                try {
                    // 只调用解析入口：语法解析，返回 AST，不触发任何执行/连接
                    ParseResult result = new ParseDriver().parse(sql, conf);
                    ASTNode ast = result.getTree();
                    if (ast == null) {
                        verdict = "其他";
                        exClass = "NullASTNode";
                        msg = "parse 正常返回但 AST 为 null";
                    } else {
                        verdict = "合法";
                    }
                } catch (ParseException e) {
                    verdict = "不合法";
                    exClass = e.getClass().getName();
                    msg = e.getMessage() == null ? "" : e.getMessage();
                } catch (Throwable t) {
                    verdict = "其他";
                    exClass = t.getClass().getName();
                    msg = describe(t);
                }
            }

            byte[] mb = msg.getBytes(StandardCharsets.UTF_8);
            if (mb.length > 2000) {
                // 先截字节再重编码，可能产生替换字符，但对报错展示无影响
                mb = Arrays.copyOf(mb, 2000);
                String m2 = new String(mb, StandardCharsets.UTF_8);
                mb = m2.getBytes(StandardCharsets.UTF_8);
            }
            out.println(verdict + "\t" + exClass + "\t" + mb.length);
            out.write(mb);
            out.println();
            out.flush();
        }
    }
}
