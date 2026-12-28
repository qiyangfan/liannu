/* liannu C ABI (version 2): JSON in/out; free returned strings with liannu_string_free; engine handles with liannu_engine_free. */

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * 目录句柄（不可变，跨调用复用）。
 */
typedef struct LiannuCatalog LiannuCatalog;

/**
 * 引擎句柄（不可变；跨线程只读判定）。
 */
typedef struct LiannuEngine LiannuEngine;

/**
 * 策略句柄（构造即校验；不可变，跨调用复用）。
 */
typedef struct LiannuPolicy LiannuPolicy;

/**
 * 创建引擎句柄。`dialect_json` 为方言名（UTF-8 C 字符串）。
 *
 * # Safety
 *
 * 不变量：`dialect_json` 以 NUL 结尾且在调用期间有效（调用方保证）；空指针安全（返回空句柄）。
 */
struct LiannuEngine *liannu_engine_new(const char *dialect_json);

/**
 * 释放引擎句柄；释放后不得再使用。
 *
 * # Safety
 *
 * 句柄必须由 liannu_engine_new 创建且只释放一次。
 */
void liannu_engine_free(struct LiannuEngine *engine);

/**
 * 判定：`sql` 为 C 字符串；输出为规范序列化报告的 C 字符串（liannu_string_free 释放）。
 * 返回错误码；成功时 `out_report` 指向新分配的字符串，非成功时写入英文说明。
 *
 * # Safety
 *
 * 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过 liannu_string_free 释放。
 */
int32_t liannu_check(const struct LiannuEngine *engine,
                     const char *sql,
                     char **out_report);

/**
 * panic 兜底入口（008 任务 2.1）：与 `liannu_check` 逐字等价的别名。
 * 019 之后两个入口都经 catch_unwind，本符号仅为 ABI 兼容保留（Deprecated）；
 * 新代码一律用 `liannu_check`。符号与签名按「只加不减」纪律保留至下一主版本。
 *
 * # Safety
 *
 * 不变量与 liannu_check 相同（输入以 NUL 结尾；输出由调用方释放）。
 */
int32_t liannu_check_safe(const struct LiannuEngine *engine,
                          const char *sql,
                          char **out_report);

/**
 * 释放 liannu_check 输出的字符串。
 *
 * # Safety
 *
 * 指针必须由本接口分配（liannu_check）且只释放一次。
 */
void liannu_string_free(char *string);

/**
 * 版本查询：返回引擎版本字符串（静态存储，NUL 结尾，不需要释放）。
 */
const char *liannu_version(void);

/**
 * 错误码名称查询（单点码表）：返回七码之一的静态名称字符串
 * （"ok"/"input"/"parse"/"depth"/"too_large"/"policy"/"engine"，NUL 结尾，
 * 静态存储，不需要释放）；未知码返回空指针，调用方必须判空。
 */
const char *liannu_error_code_name(int32_t code);

/**
 * C ABI 版本（018 任务 3.4）：语义解释/计划分析的破坏性迁移升到 2。
 */
int32_t liannu_abi_version(void);

/**
 * 语义解释（018 迁移；旧 `liannu_explain` 语义用途已删除）：`sql` 为 C 字符串；
 * 输出 `interpretation/1` 规范 JSON 的 C 字符串（liannu_string_free 释放）。
 *
 * # Safety
 *
 * 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过 liannu_string_free 释放。
 */
int32_t liannu_interpret(const struct LiannuEngine *engine,
                         const char *sql,
                         char **out_report);

/**
 * 工作负载分析（019）：`input_json` 为规范化工作负载输入的 JSON 文本
 * （observations + policy）；输出 `workload-analysis/1` 规范 JSON 的
 * C 字符串（liannu_string_free 释放）。信封不合法返回输入错误码与英文说明。
 *
 * # Safety
 *
 * 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过 liannu_string_free 释放。
 */
int32_t liannu_workload(const char *input_json,
                        char **out_report);

/**
 * 查询计划分析（018）：`plan_input_json` 为 PlanInput 信封的 JSON 文本
 * （dialect/format_id/product_version/source_kind/payload）；
 * 输出 `query-plan-analysis/1` 规范 JSON 的 C 字符串（liannu_string_free 释放）。
 * 载荷畸形/超限/格式不识别时返回 Ok 码与 `status=ERROR` 的报告 JSON。
 *
 * # Safety
 *
 * 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过 liannu_string_free 释放。
 */
int32_t liannu_explain(const char *plan_input_json,
                       char **out_report);

/**
 * 创建策略句柄。策略文本不合策略模式时返回空句柄（不崩）。
 *
 * # Safety
 *
 * 不变量：两个指针以 NUL 结尾且在调用期间有效。
 */
struct LiannuPolicy *liannu_policy_new(const char *dialect, const char *policy_json);

/**
 * 释放策略句柄；释放后不得再使用。
 *
 * # Safety
 *
 * 句柄必须由 liannu_policy_new 创建且只释放一次。
 */
void liannu_policy_free(struct LiannuPolicy *policy);

/**
 * 创建目录句柄。目录 JSON 不合法时返回空句柄。
 *
 * # Safety
 *
 * 不变量：两个指针以 NUL 结尾且在调用期间有效。
 */
struct LiannuCatalog *liannu_catalog_new(const char *dialect, const char *catalog_json);

/**
 * 释放目录句柄；释放后不得再使用。
 *
 * # Safety
 *
 * 句柄必须由 liannu_catalog_new 创建且只释放一次。
 */
void liannu_catalog_free(struct LiannuCatalog *catalog);

/**
 * 创建带限额的引擎句柄。options 为 `{"max_depth": 整数或 null, "max_length":
 * 整数或 null}` 的 JSON 文本；缺省字段取引擎默认。方言未登记或 JSON 不合法
 * 时返回空句柄。
 *
 * # Safety
 *
 * 不变量：两个指针以 NUL 结尾且在调用期间有效。
 */
struct LiannuEngine *liannu_engine_new_options(const char *dialect,
                                               const char *options_json);

/**
 * 判定（019）：`sql` 为 C 字符串；输出 `report` 规范 JSON（liannu_string_free 释放）。
 *
 * # Safety
 *
 * 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
 * liannu_string_free 释放。
 */
int32_t liannu_check_policy(const struct LiannuEngine *engine,
                            const struct LiannuPolicy *policy,
                            const struct LiannuCatalog *catalog,
                            const char *sql,
                            char **out_report);

/**
 * 统一分析（019）：输出 `Analysis` 规范 JSON（判定+语义+审核+血缘+画像）。
 *
 * # Safety
 *
 * 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
 * liannu_string_free 释放。
 */
int32_t liannu_analyze_policy(const struct LiannuEngine *engine,
                              const struct LiannuPolicy *policy,
                              const struct LiannuCatalog *catalog,
                              const char *sql,
                              char **out_report);

/**
 * 语义解释（019）：输出 `interpretation/1` 规范 JSON。
 *
 * # Safety
 *
 * 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
 * liannu_string_free 释放。
 */
int32_t liannu_interpret_policy(const struct LiannuEngine *engine,
                                const struct LiannuPolicy *policy,
                                const struct LiannuCatalog *catalog,
                                const char *sql,
                                char **out_report);

/**
 * 血缘（019）：输出 `lineage/1` JSON（含 Mermaid 文本）。
 *
 * # Safety
 *
 * 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
 * liannu_string_free 释放。
 */
int32_t liannu_lineage_policy(const struct LiannuEngine *engine,
                              const struct LiannuPolicy *policy,
                              const struct LiannuCatalog *catalog,
                              const char *sql,
                              char **out_report);

/**
 * 带行级过滤放行（019）：`filter` 为 `列名:eq` 或 `列名:in:个数` 的过滤
 * 文本（与命令行/Python 同一语法，内核 `parse_filter` 解析）。
 * 可执行返回 `{"status":"execute",...}`；拒绝输出 BLOCKED 报告 JSON。
 *
 * # Safety
 *
 * 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
 * liannu_string_free 释放。
 */
int32_t liannu_guard_policy(const struct LiannuEngine *engine,
                            const struct LiannuPolicy *policy,
                            const char *filter,
                            const char *sql,
                            char **out_report);

/**
 * 格式化（019）：`options` 为 FormatOptions 的 JSON 文本（缺省字段回落
 * 引擎默认组）；输出 `FormatReport` 的 JSON 文本。策略不参与排版。
 *
 * # Safety
 *
 * 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
 * liannu_string_free 释放。
 */
int32_t liannu_format_engine(const struct LiannuEngine *engine,
                             const char *sql,
                             const char *options_json,
                             char **out_report);
