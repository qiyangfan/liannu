package liannu

import (
	"encoding/json"
	"os"
	"path/filepath"
	"runtime"
	"sort"
	"strings"
	"sync"
	"testing"
	"time"
)

// 语料在仓库 ../../corpus（测试工作目录 = 包目录）。
func corpusPath(t *testing.T, parts ...string) string {
	t.Helper()
	return filepath.Join("..", "corpus", filepath.Join(parts...))
}

func readJSONL(t *testing.T, path string) []map[string]any {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatalf("read %s: %v", path, err)
	}
	var rows []map[string]any
	for _, line := range strings.Split(string(data), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		var row map[string]any
		if err := json.Unmarshal([]byte(line), &row); err != nil {
			t.Fatalf("parse %s: %v", path, err)
		}
		rows = append(rows, row)
	}
	return rows
}

func readExpected(t *testing.T, path string) map[string]string {
	t.Helper()
	out := map[string]string{}
	for _, row := range readJSONL(t, path) {
		id, _ := row["id"].(string)
		exp, _ := row["expected"].(string)
		out[id] = exp
	}
	return out
}

// 一致性语料逐字节回放（go-binding 规格「输出与向量一致」）。
func TestCorpusReplayByteIdentical(t *testing.T) {
	expected := readExpected(t, corpusPath(t, "expected.jsonl"))
	entries, err := os.ReadDir(corpusPath(t, "cases"))
	if err != nil {
		t.Fatalf("corpus cases dir: %v", err)
	}
	var names []string
	for _, e := range entries {
		if strings.HasSuffix(e.Name(), ".jsonl") {
			names = append(names, e.Name())
		}
	}
	sort.Strings(names)
	checked := 0
	for _, name := range names {
		for _, c := range readJSONL(t, corpusPath(t, "cases", name)) {
			dialect, _ := c["dialect"].(string)
			sql, _ := c["sql"].(string)
			policyJSON := "{}"
			if p, ok := c["policy"]; ok && p != nil {
				raw, _ := json.Marshal(p)
				policyJSON = string(raw)
			}
			options := map[string]any{"max_depth": nil, "max_length": nil}
			if limits, ok := c["limits"].(map[string]any); ok {
				options["max_depth"] = limits["max_depth"]
				options["max_length"] = limits["max_length"]
			}
			optionsJSON, _ := json.Marshal(options)

			engine, err := NewEngineWithOptions(dialect, string(optionsJSON))
			if err != nil {
				t.Fatalf("engine %s: %v", dialect, err)
			}
			policy, err := NewPolicy(dialect, policyJSON)
			if err != nil {
				t.Fatalf("policy: %v", err)
			}
			result, err := engine.Check(sql, policy)
			if err != nil {
				t.Fatalf("check %v: %v", c["id"], err)
			}
			if result.Raw() != expected[c["id"].(string)] {
				t.Errorf("case %v 与冻结期望不一致", c["id"])
			}
			engine.Close()
			policy.Close()
			checked++
		}
	}
	if checked != len(expected) {
		t.Fatalf("语料数量不一致：checked=%d expected=%d", checked, len(expected))
	}
}

// 计划语料跨入口回放（阈值随 PlanInput 信封传入）。
func TestPlanCorpusReplayByteIdentical(t *testing.T) {
	expected := readExpected(t, corpusPath(t, "plans", "expected.jsonl"))
	rows := readJSONL(t, corpusPath(t, "plans", "cases.jsonl"))
	engine, err := NewEngine("postgres")
	if err != nil {
		t.Fatalf("engine: %v", err)
	}
	defer engine.Close()
	replayed := 0
	for _, c := range rows {
		envelope := map[string]any{
			"dialect":         c["dialect"],
			"format_id":       c["format_id"],
			"product_version": c["product_version"],
			"source_kind":     c["source_kind"],
			"payload":         c["payload"],
		}
		if threshold, ok := c["plan003_ratio_min"]; ok {
			envelope["plan003_ratio_min"] = threshold
		}
		raw, _ := json.Marshal(envelope)
		result, err := Explain(string(raw))
		if err != nil {
			t.Fatalf("explain %v: %v", c["id"], err)
		}
		want := expected[c["id"].(string)]
		if result.Raw() != want {
			t.Errorf("plan case %v 与冻结期望不一致", c["id"])
		}
		replayed++
	}
	if replayed != len(rows) {
		t.Fatalf("跨入口计划案应覆盖全部 %d 条，实际 %d", len(rows), replayed)
	}
}

// 并发一致：同一 Engine/Policy 被 100 个 goroutine 使用，结果与串行逐字节一致。
func TestConcurrentUseMatchesSerial(t *testing.T) {
	engine, err := NewEngine("postgres")
	if err != nil {
		t.Fatalf("engine: %v", err)
	}
	defer engine.Close()
	policy, err := NewPolicy("postgres", "{}")
	if err != nil {
		t.Fatalf("policy: %v", err)
	}
	defer policy.Close()
	inputs := []string{
		"SELECT a FROM t",
		"SELECT COUNT(1) FROM orders",
		"DELETE FROM t",
	}
	serial := make([]string, len(inputs))
	for i, sql := range inputs {
		r, err := engine.Check(sql, policy)
		if err != nil {
			t.Fatalf("serial check: %v", err)
		}
		serial[i] = r.Raw()
	}
	var wg sync.WaitGroup
	results := make([]string, 100*len(inputs))
	for i := 0; i < 100; i++ {
		for j, sql := range inputs {
			wg.Add(1)
			go func(idx int, s string) {
				defer wg.Done()
				r, err := engine.Check(s, policy)
				if err != nil {
					t.Errorf("concurrent check: %v", err)
					return
				}
				results[idx] = r.Raw()
			}(i*len(inputs)+j, sql)
		}
	}
	wg.Wait()
	for i, got := range results {
		if got != serial[i%len(inputs)] {
			t.Fatalf("并发结果与串行不一致（idx=%d）", i)
		}
	}
}

func TestCloseWaitsForActiveHandleUse(t *testing.T) {
	engine, err := NewEngine("postgres")
	if err != nil {
		t.Fatalf("engine: %v", err)
	}
	if _, err := engine.live(); err != nil {
		t.Fatalf("acquire engine: %v", err)
	}
	locked := true
	defer func() {
		if locked {
			engine.mu.RUnlock()
		}
	}()

	started := make(chan struct{})
	done := make(chan struct{})
	go func() {
		close(started)
		engine.Close()
		close(done)
	}()
	<-started
	select {
	case <-done:
		t.Fatal("Close returned while an operation still held the native handle")
	case <-time.After(10 * time.Millisecond):
	}

	engine.mu.RUnlock()
	locked = false
	select {
	case <-done:
	case <-time.After(time.Second):
		t.Fatal("Close did not finish after the operation released the native handle")
	}
	if _, err := engine.live(); err == nil {
		t.Fatal("closed engine remained usable")
	}
}

// 一万个引擎不调 Close 也不漏（AddCleanup 兜底；地址 sanitizer 口径在 CI 侧）。
func TestAbandonedEnginesAreFreedByCleanup(t *testing.T) {
	for i := 0; i < 10000; i++ {
		e, err := NewEngine("postgres")
		if err != nil {
			t.Fatalf("engine: %v", err)
		}
		_ = e
	}
	runtimeGC()
}

// Close 后使用：返回已关闭错误，不崩。
func TestUseAfterCloseReturnsError(t *testing.T) {
	engine, err := NewEngine("postgres")
	if err != nil {
		t.Fatalf("engine: %v", err)
	}
	policy, err := NewPolicy("postgres", "{}")
	if err != nil {
		t.Fatalf("policy: %v", err)
	}
	engine.Close()
	engine.Close() // 重复 Close 不出错
	_, err = engine.Check("SELECT 1", policy)
	if err == nil || !strings.Contains(err.Error(), "closed") {
		t.Fatalf("期望已关闭错误，得到 %v", err)
	}
}

// 原文方法与结构体取值一致（「结构体由契约生成，原文可取」场景）。
func TestRawAndStructDecodeAgree(t *testing.T) {
	engine, err := NewEngine("postgres")
	if err != nil {
		t.Fatalf("engine: %v", err)
	}
	defer engine.Close()
	policy, err := NewPolicy("postgres", "{}")
	if err != nil {
		t.Fatalf("policy: %v", err)
	}
	result, err := engine.Check("SELECT COUNT(1) FROM orders", policy)
	if err != nil {
		t.Fatalf("check: %v", err)
	}
	decoded, err := result.Decode()
	if err != nil {
		t.Fatalf("decode: %v", err)
	}
	if decoded.Verdict != "PASS" {
		t.Fatalf("verdict=%v", decoded.Verdict)
	}
	if result.Raw() == "" {
		t.Fatal("Raw 不应为空")
	}
}

func TestDecimalDecodePreservesInt128Coefficient(t *testing.T) {
	const raw = `{"coefficient":9223372036854775808,"scale":0}`
	result := Result[Decimal]{raw: raw}
	decoded, err := result.Decode()
	if err != nil {
		t.Fatalf("decode int128 decimal: %v", err)
	}
	encoded, err := json.Marshal(decoded)
	if err != nil {
		t.Fatalf("marshal int128 decimal: %v", err)
	}
	if string(encoded) != raw {
		t.Fatalf("int128 decimal changed: got %s want %s", encoded, raw)
	}
}

// runtime.GC 兜底（让 AddCleanup 的清理有机会执行）。
func runtimeGC() {
	runtime.GC()
	runtime.GC()
}

// 工作负载语料逐字节回放（go-binding「输出与向量一致」的 workload 面）。
func TestWorkloadCorpusReplayByteIdentical(t *testing.T) {
	expected := readExpected(t, corpusPath(t, "workload", "expected.jsonl"))
	rows := readJSONL(t, corpusPath(t, "workload", "cases.jsonl"))
	for _, c := range rows {
		input, _ := c["input"].(string)
		result, err := Workload(input)
		if err != nil {
			t.Fatalf("workload %v: %v", c["id"], err)
		}
		if result.Raw() != expected[c["id"].(string)] {
			t.Errorf("workload case %v 与冻结期望不一致", c["id"])
		}
	}
}

// 标识符匹配对抗语料逐字节回放（023 任务 3.3：统一分析十入口的 Go/cgo 侧）。
func TestIdentifiersCorpusReplayByteIdentical(t *testing.T) {
	expected := readExpected(t, corpusPath(t, "identifiers", "expected.jsonl"))
	rows := readJSONL(t, corpusPath(t, "identifiers", "cases.jsonl"))
	if len(rows) < 28 {
		t.Fatalf("每方言至少 2 案的矩阵下限：%d", len(rows))
	}
	for _, c := range rows {
		dialect, _ := c["dialect"].(string)
		sql, _ := c["sql"].(string)
		catalogJSON, _ := c["catalog"].(map[string]any)
		raw, _ := json.Marshal(catalogJSON)
		engine, err := NewEngine(dialect)
		if err != nil {
			t.Fatalf("identifiers %v: %v", c["id"], err)
		}
		policy, err := NewPolicy(dialect, "{}")
		if err != nil {
			t.Fatalf("identifiers %v: %v", c["id"], err)
		}
		catalog, err := NewCatalog(dialect, string(raw))
		if err != nil {
			t.Fatalf("identifiers %v: %v", c["id"], err)
		}
		result, err := engine.Analyze(sql, policy, catalog)
		policy.Close()
		catalog.Close()
		engine.Close()
		if err != nil {
			t.Fatalf("identifiers %v: %v", c["id"], err)
		}
		if result.Raw() != expected[c["id"].(string)] {
			t.Errorf("identifiers case %v 与冻结期望不一致", c["id"])
		}
	}
}
