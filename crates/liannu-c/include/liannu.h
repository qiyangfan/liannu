/* liannu C ABI (version 2): JSON in/out; free returned strings with liannu_string_free; engine handles with liannu_engine_free. */

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * 引擎句柄（不可变；跨线程只读判定）。
 */
typedef struct LiannuEngine LiannuEngine;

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
 * panic 兜底入口（008 任务 2.1）：与 `liannu_check` 同语义（两者均 catch_unwind）。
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
