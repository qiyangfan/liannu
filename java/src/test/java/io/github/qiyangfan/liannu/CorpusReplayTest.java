package io.github.qiyangfan.liannu;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import io.github.qiyangfan.liannu.gen.LiannuTypes;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;

/**
 * 一致性语料回放（019 任务 3.4）：`corpus/` 1979 案经 check 入口、
 * `corpus/plans/` 跨入口案经 explain 入口，输出与冻结期望逐字节一致。
 */
class CorpusReplayTest {

    private static final ObjectMapper JSON = new ObjectMapper();

    @Test
    void decimalCoefficientPreservesInt128Range() throws Exception {
        String raw = "{\"coefficient\":9223372036854775808,\"scale\":0}";
        LiannuTypes.Decimal decimal = JSON.readValue(raw, LiannuTypes.Decimal.class);

        assertEquals(new BigInteger("9223372036854775808"), decimal.coefficient());
        assertEquals(raw, JSON.writeValueAsString(decimal));
    }

    private static List<JsonNode> readJsonl(Path path) throws Exception {
        List<JsonNode> rows = new ArrayList<>();
        for (String line : Files.readString(path).split("\n")) {
            if (!line.isBlank()) {
                rows.add(JSON.readTree(line));
            }
        }
        return rows;
    }

    private static Map<String, String> readExpected(Path path) throws Exception {
        Map<String, String> out = new LinkedHashMap<>();
        for (JsonNode row : readJsonl(path)) {
            out.put(row.get("id").asText(), row.get("expected").asText());
        }
        return out;
    }

    private static void requireNativeLib() {
        assertNotNull(System.getenv("LIANNU_NATIVE_LIB"),
                "LIANNU_NATIVE_LIB 未设置：先 cargo build -p liannu-c --release");
    }

    @Test
    void corpusReplaysByteIdentical() throws Exception {
        requireNativeLib();
        Path casesDir = Path.of("..", "corpus", "cases");
        assertTrue(Files.isDirectory(casesDir), "语料目录缺失（应在仓库根运行 mvn）");
        Map<String, String> expected = readExpected(Path.of("..", "corpus", "expected.jsonl"));

        List<JsonNode> cases = new ArrayList<>();
        try (var stream = Files.list(casesDir)) {
            for (Path file : stream.filter(p -> p.toString().endsWith(".jsonl")).sorted()
                    .toList()) {
                cases.addAll(readJsonl(file));
            }
        }
        int checked = 0;
        for (JsonNode c : cases) {
            String dialect = c.get("dialect").asText();
            JsonNode limits = c.path("limits");
            String maxDepth = limits.hasNonNull("max_depth") ? limits.get("max_depth").asText()
                    : "null";
            String maxLength = limits.hasNonNull("max_length")
                    ? limits.get("max_length").asText()
                    : "null";
            String optionsJson = "{\"max_depth\":" + maxDepth + ",\"max_length\":" + maxLength + "}";
            String policyJson = c.hasNonNull("policy") ? c.get("policy").toString() : "{}";
            try (Engine engine = new Engine(dialect, optionsJson);
                    Policy policy = new Policy(dialect, policyJson)) {
                String actual = engine.check(c.get("sql").asText(), policy);
                String want = expected.get(c.get("id").asText());
                assertEquals(want, actual, "case " + c.get("id").asText() + " 不一致");
                checked++;
            }
        }
        assertEquals(expected.size(), checked, "语料数量与 cases 不一致");
    }

    @Test
    void planCorpusReplaysByteIdentical() throws Exception {
        requireNativeLib();
        List<JsonNode> cases = readJsonl(Path.of("..", "corpus", "plans", "cases.jsonl"));
        Map<String, String> expected = readExpected(Path.of("..", "corpus", "plans", "expected.jsonl"));
        try (Engine engine = new Engine("postgres")) {
            int replayed = 0;
            for (JsonNode c : cases) {
                Map<String, Object> envelope = new LinkedHashMap<>();
                envelope.put("dialect", c.get("dialect").asText());
                envelope.put("format_id", c.get("format_id").asText());
                envelope.put("product_version", c.hasNonNull("product_version")
                        ? c.get("product_version").asText()
                        : null);
                envelope.put("source_kind", c.get("source_kind").asText());
                envelope.put("payload", c.get("payload").asText());
                if (c.hasNonNull("plan003_ratio_min")) {
                    envelope.put("plan003_ratio_min", c.get("plan003_ratio_min").asInt());
                }
                String actual = engine.explain(JSON.writeValueAsString(envelope));
                String want = expected.get(c.get("id").asText());
                assertEquals(want, actual, "plan case " + c.get("id").asText() + " 不一致");
                replayed++;
            }
            assertEquals(cases.size(), replayed, "跨入口计划案应覆盖全部样例");
        }
    }

    @Test
    void workloadCorpusReplaysByteIdentical() throws Exception {
        requireNativeLib();
        List<JsonNode> cases = readJsonl(Path.of("..", "corpus", "workload", "cases.jsonl"));
        Map<String, String> expected = readExpected(Path.of("..", "corpus", "workload", "expected.jsonl"));
        for (JsonNode c : cases) {
            String actual = Workload.analyze(c.get("input").asText());
            assertEquals(expected.get(c.get("id").asText()), actual,
                    "workload case " + c.get("id").asText() + " 不一致");
        }
    }

    /** 标识符匹配对抗语料（023 任务 3.3：统一分析十入口的 JVM 侧，经 C ABI）。 */
    @Test
    void identifiersCorpusReplaysByteIdentical() throws Exception {
        requireNativeLib();
        List<JsonNode> cases = readJsonl(Path.of("..", "corpus", "identifiers", "cases.jsonl"));
        Map<String, String> expected = readExpected(Path.of("..", "corpus", "identifiers", "expected.jsonl"));
        assertTrue(cases.size() >= 28, "每方言至少 2 案的矩阵下限");
        for (JsonNode c : cases) {
            String dialect = c.get("dialect").asText();
            try (Engine engine = new Engine(dialect);
                    Policy policy = new Policy(dialect, "{}");
                    Catalog catalog = new Catalog(dialect, c.get("catalog").toString())) {
                String actual = engine.analyze(c.get("sql").asText(), policy, catalog);
                assertEquals(expected.get(c.get("id").asText()), actual,
                        "identifiers case " + c.get("id").asText() + " 不一致");
            }
        }
    }
}
