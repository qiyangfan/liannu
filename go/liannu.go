// Package liannu：连弩 Go 绑定（019）——cgo 封装 C 接口（ABI 版本 2）。
//
// 构建要求：CGO_ENABLED=1（cgo 关闭时给出明确提示，见 cgone.go）与
// liannu_c 动态库（默认从仓库 target/release 链接；交叉编译做法见 README）。
//
// 资源释放：显式 Close；没调也不漏——runtime.AddCleanup 在对象被回收时
// 释放原生句柄（ADR-0050 口径）。Close 后调用返回已关闭错误，进程不崩。
//
// 逐字节一致性：各操作返回 Result[T]，Raw() 给出内核原样 JSON 文本（规范
// 序列化只有内核一份实现，入口原样透传）；json.Marshal 重新序列化不保证
// 逐字节一致（Go 标准库转义 < > &），比较一律用 Raw()。
package liannu

/*
#cgo darwin LDFLAGS: -L${SRCDIR}/../target/release -lliannu_c
#cgo linux LDFLAGS: -L${SRCDIR}/../target/release -lliannu_c
#cgo CFLAGS: -I${SRCDIR}/../crates/liannu-c/include
#include "liannu.h"
#include <stdlib.h>
*/
import "C"

import (
	"encoding/json"
	"fmt"
	"runtime"
	"sync"
	"unsafe"
)

// Error 是全部操作的错误形态：Code 对齐 C 接口错误码（input/policy/internal）。
type Error struct {
	Code    string
	Message string
}

func (e *Error) Error() string { return e.Code + ": " + e.Message }

func errorOf(code C.int32_t, message string) error {
	// 码名单一来源在 Native 层（liannu_error_code_name）；Go 侧只按查到的名字
	// 分派错误类型，未知码显式 internal，不再把码 2/3/4 塌缩成 input。
	name := C.liannu_error_code_name(C.int32_t(code))
	if name == nil {
		return &Error{Code: "internal", Message: fmt.Sprintf("unknown code %d", int32(code))}
	}
	switch C.GoString(name) {
	case "ok":
		// 码 0 不应出现在错误路径；出现即为绑定层内部错误。
		return &Error{Code: "internal", Message: message}
	case "policy":
		return &Error{Code: "policy", Message: message}
	case "engine":
		return &Error{Code: "internal", Message: message}
	case "input", "parse", "depth", "too_large":
		return &Error{Code: "input", Message: message}
	default:
		return &Error{Code: "internal", Message: fmt.Sprintf("unknown code %d", int32(code))}
	}
}

// cString 把 Go 字符串复制成 C 字符串（cgo CString；调用方负责 free）。
func cString(s string) *C.char { return C.CString(s) }

func freeString(p *C.char) { C.free(unsafe.Pointer(p)) }

// takeResult 取出 C 层写入 out 的返回指针：解引用读 NUL 结尾字符串并立即
// liannu_string_free 归还（内存约定：输出由调用方释放）。
func takeResult(code C.int32_t, out *C.char) (string, error) {
	if code != 0 {
		if out == nil {
			return "", &Error{Code: "internal", Message: "operation failed without a message"}
		}
		msg := C.GoString(out)
		C.liannu_string_free(out)
		return "", errorOf(code, msg)
	}
	if out == nil {
		return "", &Error{Code: "internal", Message: "operation returned no output string"}
	}
	text := C.GoString(out)
	C.liannu_string_free(out)
	return text, nil
}

// Result 携带内核原样 JSON 与可选的结构化解码。零值不可用；由各操作返回。
type Result[T any] struct {
	raw string
}

// Raw 返回内核原样 JSON 文本（逐字节比较的唯一口径）。
func (r Result[T]) Raw() string { return r.raw }

// Decode 把原样 JSON 解析到契约生成的结构体（值相等即可，不要求再序列化逐字节一致）。
func (r Result[T]) Decode() (T, error) {
	var v T
	err := json.Unmarshal([]byte(r.raw), &v)
	return v, err
}

// Engine 句柄（不可变；跨 goroutine 只读判定，Close 等待进行中的调用）。零值不可用，用 NewEngine 构造。
type Engine struct {
	mu      sync.RWMutex
	ptr     *C.struct_LiannuEngine
	cleanup runtime.Cleanup
	closed  bool
}

// Policy 句柄（构造即校验；不可变，跨调用复用）。
type Policy struct {
	mu      sync.RWMutex
	ptr     *C.struct_LiannuPolicy
	cleanup runtime.Cleanup
	closed  bool
}

// Catalog 句柄（不可变，跨调用复用；契约侧 Catalog 类型在 types_gen.go）。
type CatalogHandle struct {
	mu      sync.RWMutex
	ptr     *C.struct_LiannuCatalog
	cleanup runtime.Cleanup
	closed  bool
}

// NewEngine 构造引擎；方言未登记返回 Code=input 的错误。
func NewEngine(dialect string) (*Engine, error) {
	cs := cString(dialect)
	defer freeString(cs)
	ptr := C.liannu_engine_new(cs)
	if ptr == nil {
		return nil, &Error{Code: "input", Message: "dialect is unknown: " + dialect}
	}
	e := &Engine{ptr: ptr}
	e.cleanup = runtime.AddCleanup(e, func(_ struct{ ptr unsafe.Pointer }) {
		C.liannu_engine_free((*C.struct_LiannuEngine)(unsafe.Pointer(ptr)))
	}, struct{ ptr unsafe.Pointer }{unsafe.Pointer(ptr)})
	return e, nil
}

// NewEngineWithOptions 构造带限额的引擎（options 为
// {"max_depth":n|null,"max_length":n|null} 的 JSON）。
func NewEngineWithOptions(dialect, optionsJSON string) (*Engine, error) {
	d := cString(dialect)
	defer freeString(d)
	o := cString(optionsJSON)
	defer freeString(o)
	ptr := C.liannu_engine_new_options(d, o)
	if ptr == nil {
		return nil, &Error{Code: "input", Message: "dialect or options invalid: " + dialect}
	}
	e := &Engine{ptr: ptr}
	e.cleanup = runtime.AddCleanup(e, func(_ struct{ ptr unsafe.Pointer }) {
		C.liannu_engine_free((*C.struct_LiannuEngine)(unsafe.Pointer(ptr)))
	}, struct{ ptr unsafe.Pointer }{unsafe.Pointer(ptr)})
	return e, nil
}

// Close 等待进行中的调用结束后释放原生句柄；重复 Close 不出错。
func (e *Engine) Close() {
	e.mu.Lock()
	defer e.mu.Unlock()
	if !e.closed {
		e.closed = true
		e.cleanup.Stop()
		C.liannu_engine_free(e.ptr)
		e.ptr = nil
	}
}

// live 返回时持有读锁；调用方在对应 C 调用结束后释放。
func (e *Engine) live() (*C.struct_LiannuEngine, error) {
	e.mu.RLock()
	if e.closed {
		e.mu.RUnlock()
		return nil, &Error{Code: "input", Message: "engine is closed"}
	}
	return e.ptr, nil
}

// NewPolicy 构造策略句柄；文本不合策略模式返回 Code=policy。
func NewPolicy(dialect, policyJSON string) (*Policy, error) {
	d := cString(dialect)
	defer freeString(d)
	p := cString(policyJSON)
	defer freeString(p)
	ptr := C.liannu_policy_new(d, p)
	if ptr == nil {
		return nil, &Error{Code: "policy", Message: "policy text is invalid or dialect unknown"}
	}
	pol := &Policy{ptr: ptr}
	pol.cleanup = runtime.AddCleanup(pol, func(_ struct{ ptr unsafe.Pointer }) {
		C.liannu_policy_free((*C.struct_LiannuPolicy)(unsafe.Pointer(ptr)))
	}, struct{ ptr unsafe.Pointer }{unsafe.Pointer(ptr)})
	return pol, nil
}

// Close 释放原生句柄；重复 Close 不出错。
func (p *Policy) Close() {
	p.mu.Lock()
	defer p.mu.Unlock()
	if !p.closed {
		p.closed = true
		p.cleanup.Stop()
		C.liannu_policy_free(p.ptr)
		p.ptr = nil
	}
}

// live 返回时持有读锁；调用方在对应 C 调用结束后释放。
func (p *Policy) live() (*C.struct_LiannuPolicy, error) {
	p.mu.RLock()
	if p.closed {
		p.mu.RUnlock()
		return nil, &Error{Code: "input", Message: "policy is closed"}
	}
	return p.ptr, nil
}

// NewCatalog 构造目录句柄；JSON 不合法返回 Code=input。
func NewCatalog(dialect, catalogJSON string) (*CatalogHandle, error) {
	d := cString(dialect)
	defer freeString(d)
	c := cString(catalogJSON)
	defer freeString(c)
	ptr := C.liannu_catalog_new(d, c)
	if ptr == nil {
		return nil, &Error{Code: "input", Message: "catalog json is invalid or dialect unknown"}
	}
	cat := &CatalogHandle{ptr: ptr}
	cat.cleanup = runtime.AddCleanup(cat, func(_ struct{ ptr unsafe.Pointer }) {
		C.liannu_catalog_free((*C.struct_LiannuCatalog)(unsafe.Pointer(ptr)))
	}, struct{ ptr unsafe.Pointer }{unsafe.Pointer(ptr)})
	return cat, nil
}

// Close 释放原生句柄；重复 Close 不出错。
func (c *CatalogHandle) Close() {
	c.mu.Lock()
	defer c.mu.Unlock()
	if !c.closed {
		c.closed = true
		c.cleanup.Stop()
		C.liannu_catalog_free(c.ptr)
		c.ptr = nil
	}
}

// live 返回时持有读锁；调用方在对应 C 调用结束后释放。
func (c *CatalogHandle) live() (*C.struct_LiannuCatalog, error) {
	c.mu.RLock()
	if c.closed {
		c.mu.RUnlock()
		return nil, &Error{Code: "input", Message: "catalog is closed"}
	}
	return c.ptr, nil
}

// 七个操作的下行封装：句柄取活值 → C 字符串 → C 调用 → takeResult。

func (e *Engine) opCheck(p *Policy, sql string) (Result[Report], error) {
	eng, err := e.live()
	if err != nil {
		return Result[Report]{}, err
	}
	defer e.mu.RUnlock()
	pol, err := p.live()
	if err != nil {
		return Result[Report]{}, err
	}
	defer p.mu.RUnlock()
	cs := cString(sql)
	defer freeString(cs)
	var out *C.char
	code := C.liannu_check_policy(eng, pol, nil, cs, &out)
	text, err := takeResult(code, out)
	return Result[Report]{raw: text}, err
}

// Check 判定：返回 report 规范 JSON 的 Result。
func (e *Engine) Check(sql string, policy *Policy) (Result[Report], error) {
	return e.opCheck(policy, sql)
}

// Guard 带行级过滤放行：filter 语法同命令行（列名:eq / 列名:in:个数）。
func (e *Engine) Guard(sql, filter string, policy *Policy) (Result[GuardResult], error) {
	eng, err := e.live()
	if err != nil {
		return Result[GuardResult]{}, err
	}
	defer e.mu.RUnlock()
	pol, err := policy.live()
	if err != nil {
		return Result[GuardResult]{}, err
	}
	defer policy.mu.RUnlock()
	cs := cString(sql)
	defer freeString(cs)
	fs := cString(filter)
	defer freeString(fs)
	var out *C.char
	code := C.liannu_guard_policy(eng, pol, fs, cs, &out)
	text, err := takeResult(code, out)
	return Result[GuardResult]{raw: text}, err
}

// Format 格式化：optionsJSON 缺省传 ""（回落默认组）。
func (e *Engine) Format(sql, optionsJSON string) (Result[FormatReport], error) {
	eng, err := e.live()
	if err != nil {
		return Result[FormatReport]{}, err
	}
	defer e.mu.RUnlock()
	cs := cString(sql)
	defer freeString(cs)
	os := cString(orDefault(optionsJSON, "{}"))
	defer freeString(os)
	var out *C.char
	code := C.liannu_format_engine(eng, cs, os, &out)
	text, err := takeResult(code, out)
	return Result[FormatReport]{raw: text}, err
}

// Analyze 统一分析（判定+语义+审核+血缘+画像）。
func (e *Engine) Analyze(sql string, policy *Policy, catalog *CatalogHandle) (Result[Analysis], error) {
	eng, err := e.live()
	if err != nil {
		return Result[Analysis]{}, err
	}
	defer e.mu.RUnlock()
	pol, err := policy.live()
	if err != nil {
		return Result[Analysis]{}, err
	}
	defer policy.mu.RUnlock()
	var cat *C.struct_LiannuCatalog
	if catalog != nil {
		cat, err = catalog.live()
		if err != nil {
			return Result[Analysis]{}, err
		}
		defer catalog.mu.RUnlock()
	}
	cs := cString(sql)
	defer freeString(cs)
	var out *C.char
	code := C.liannu_analyze_policy(eng, pol, cat, cs, &out)
	text, err := takeResult(code, out)
	return Result[Analysis]{raw: text}, err
}

// Interpret 语义解释（interpretation/1）。
func (e *Engine) Interpret(sql string, policy *Policy, catalog *CatalogHandle) (Result[InterpretationReport], error) {
	eng, err := e.live()
	if err != nil {
		return Result[InterpretationReport]{}, err
	}
	defer e.mu.RUnlock()
	pol, err := policy.live()
	if err != nil {
		return Result[InterpretationReport]{}, err
	}
	defer policy.mu.RUnlock()
	var cat *C.struct_LiannuCatalog
	if catalog != nil {
		cat, err = catalog.live()
		if err != nil {
			return Result[InterpretationReport]{}, err
		}
		defer catalog.mu.RUnlock()
	}
	cs := cString(sql)
	defer freeString(cs)
	var out *C.char
	code := C.liannu_interpret_policy(eng, pol, cat, cs, &out)
	text, err := takeResult(code, out)
	return Result[InterpretationReport]{raw: text}, err
}

// Lineage 血缘（lineage/1，含 Mermaid 文本）。
func (e *Engine) Lineage(sql string, policy *Policy, catalog *CatalogHandle) (Result[LineageOutput], error) {
	eng, err := e.live()
	if err != nil {
		return Result[LineageOutput]{}, err
	}
	defer e.mu.RUnlock()
	pol, err := policy.live()
	if err != nil {
		return Result[LineageOutput]{}, err
	}
	defer policy.mu.RUnlock()
	var cat *C.struct_LiannuCatalog
	if catalog != nil {
		cat, err = catalog.live()
		if err != nil {
			return Result[LineageOutput]{}, err
		}
		defer catalog.mu.RUnlock()
	}
	cs := cString(sql)
	defer freeString(cs)
	var out *C.char
	code := C.liannu_lineage_policy(eng, pol, cat, cs, &out)
	text, err := takeResult(code, out)
	return Result[LineageOutput]{raw: text}, err
}

// Explain 查询计划分析（planInput 为计划输入信封 JSON；不连接数据库、不执行 SQL）。
func Explain(planInput string) (Result[PlanReport], error) {
	ps := cString(planInput)
	defer freeString(ps)
	var out *C.char
	code := C.liannu_explain(ps, &out)
	text, err := takeResult(code, out)
	return Result[PlanReport]{raw: text}, err
}

// Workload 工作负载分析（workload-analysis/1）：分析调用方导入的执行样本
// 与聚合观测；不连接数据库、不执行 SQL。
func Workload(input string) (Result[WorkloadReport], error) {
	is := cString(input)
	defer freeString(is)
	var out *C.char
	code := C.liannu_workload(is, &out)
	text, err := takeResult(code, out)
	return Result[WorkloadReport]{raw: text}, err
}

func orDefault(value, fallback string) string {
	if value == "" {
		return fallback
	}
	return value
}
