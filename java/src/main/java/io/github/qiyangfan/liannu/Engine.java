package io.github.qiyangfan.liannu;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.invoke.MethodHandle;

/**
 * 判定引擎（019）：句柄由 C 层创建，不可变、跨线程只读判定（AutoCloseable）。
 *
 * <p>七个操作（jvm-binding 规格 019 增量）：{@link #check}（判定）、
 * {@link #guard}（放行）、{@link #format}（格式化）、{@link #analyze}（静态审核）、
 * {@link #interpret}（语义解释）、{@link #lineage}（血缘）、{@link #explain}
 * （计划分析）。方法一律返回内核原样 JSON 文本（规范序列化由内核完成，入口
 * 原样透传——逐字节一致才有确定含义）；要结构化形态由调用方按契约解析。
 *
 * <p>退出后使用得到 {@link LiannuInputException}（「已关闭」），重复 close 不出错。
 */
public final class Engine implements AutoCloseable {
    private static final MemoryLayout POINTER = Native.POINTER;
    private static final java.lang.foreign.AddressLayout ADDRESS = (java.lang.foreign.AddressLayout) POINTER;

    private static final MemoryLayout INT = Native.C_INT;
    private static final MethodHandle NEW =
            Native.downcall("liannu_engine_new", FunctionDescriptor.of(POINTER, POINTER));
    private static final MethodHandle NEW_OPTIONS = Native.downcall("liannu_engine_new_options",
            FunctionDescriptor.of(POINTER, POINTER, POINTER));
    private static final MethodHandle FREE =
            Native.downcall("liannu_engine_free", FunctionDescriptor.ofVoid(POINTER));
    private static final MethodHandle EXPLAIN = Native.downcall("liannu_explain",
            FunctionDescriptor.of(INT, POINTER, POINTER));
    private static final MethodHandle CHECK = Native.downcall("liannu_check_policy",
            FunctionDescriptor.of(INT, POINTER, POINTER, POINTER, POINTER, POINTER));
    private static final MethodHandle GUARD = Native.downcall("liannu_guard_policy",
            FunctionDescriptor.of(INT, POINTER, POINTER, POINTER, POINTER, POINTER));
    private static final MethodHandle FORMAT = Native.downcall("liannu_format_engine",
            FunctionDescriptor.of(INT, POINTER, POINTER, POINTER, POINTER));
    private static final MethodHandle ANALYZE = Native.downcall("liannu_analyze_policy",
            FunctionDescriptor.of(INT, POINTER, POINTER, POINTER, POINTER, POINTER));
    private static final MethodHandle INTERPRET = Native.downcall("liannu_interpret_policy",
            FunctionDescriptor.of(INT, POINTER, POINTER, POINTER, POINTER, POINTER));
    private static final MethodHandle LINEAGE = Native.downcall("liannu_lineage_policy",
            FunctionDescriptor.of(INT, POINTER, POINTER, POINTER, POINTER, POINTER));

    private final Arena arena = Arena.ofAuto();
    private MemorySegment handle;
    private boolean closed;

    /** 构造引擎（方言必填；默认限额）。 */
    public Engine(String dialect) {
        this(dialect, null);
    }

    /** 构造引擎：options 为限额 JSON（{"max_depth":n|null,"max_length":n|null}）。 */
    public Engine(String dialect, String optionsJson) {
        try (Arena call = Arena.ofConfined()) {
            MemorySegment out;
            if (optionsJson == null) {
                out = (MemorySegment) NEW.invoke(call.allocateFrom(dialect));
            } else {
                out = (MemorySegment)
                        NEW_OPTIONS.invoke(call.allocateFrom(dialect), call.allocateFrom(optionsJson));
            }
            if (out.equals(MemorySegment.NULL)) {
                throw new LiannuInputException("dialect is unknown: " + dialect);
            }
            this.handle = out;
        } catch (LiannuException e) {
            throw e;
        } catch (Throwable t) {
            throw new LiannuException("internal", "engine_new failed: " + t);
        }
    }

    private synchronized MemorySegment handle() {
        if (closed) {
            throw new LiannuInputException("engine is closed");
        }
        return handle;
    }

    /** 单操作下行：包装错误码到异常层级，成功返回内核原样 JSON。 */
    private String call(MethodHandle op, Object... args) {
        try (Arena call = Arena.ofConfined()) {
            MemorySegment out = call.allocate(POINTER);
            MemorySegment[] segments = new MemorySegment[args.length];
            for (int i = 0; i < args.length; i++) {
                segments[i] = args[i] instanceof MemorySegment m
                        ? m
                        : call.allocateFrom((String) args[i]);
            }
            Object[] invoke = new Object[segments.length + 2];
            invoke[0] = handle();
            System.arraycopy(segments, 0, invoke, 1, segments.length);
            invoke[invoke.length - 1] = out;
            int code;
            try {
                code = (int) op.invokeWithArguments(invoke);
            } catch (Throwable t) {
                throw new LiannuException("internal", "invoke failed: " + t);
            }
            if (code == 0) {
                return Native.takeString(out);
            }
            String message = Native.takeString(out);
            switch (code) {
                case 5 -> throw new LiannuPolicyException(message);
                case 6 -> throw new LiannuException("internal", message);
                default -> throw new LiannuInputException(message);
            }
        } catch (LiannuException e) {
            throw e;
        } catch (Throwable t) {
            throw new LiannuException("internal", "native call failed: " + t);
        }
    }

    /** 判定：返回 report 规范 JSON。 */
    public String check(String sql, Policy policy) {
        return call(CHECK, policy == null ? MemorySegment.NULL : policy.handle(), MemorySegment.NULL,
                sql);
    }

    /** 带行级过滤放行：返回 execute 产物或 BLOCKED 报告 JSON（filter 语法见命令行）。 */
    public String guard(String sql, String filter, Policy policy) {
        return call(GUARD, policy == null ? MemorySegment.NULL : policy.handle(), filter, sql);
    }

    /** 格式化：返回 FormatReport JSON（options 缺省传 null）。 */
    public String format(String sql, String optionsJson) {
        return call(FORMAT, optionsJson == null ? "{}" : optionsJson, sql);
    }

    /** 统一分析：返回 Analysis 规范 JSON（判定+语义+审核+血缘+画像）。 */
    public String analyze(String sql, Policy policy, Catalog catalog) {
        return call(ANALYZE, policy == null ? MemorySegment.NULL : policy.handle(),
                catalog == null ? MemorySegment.NULL : catalog.handle(), sql);
    }

    /** 语义解释：返回 interpretation/1 JSON。 */
    public String interpret(String sql, Policy policy, Catalog catalog) {
        return call(INTERPRET, policy == null ? MemorySegment.NULL : policy.handle(),
                catalog == null ? MemorySegment.NULL : catalog.handle(), sql);
    }

    /** 血缘：返回 lineage/1 JSON（含 Mermaid 文本）。 */
    public String lineage(String sql, Policy policy, Catalog catalog) {
        return call(LINEAGE, policy == null ? MemorySegment.NULL : policy.handle(),
                catalog == null ? MemorySegment.NULL : catalog.handle(), sql);
    }

    /** 查询计划分析：planInput 为计划输入信封 JSON（不连接数据库、不执行 SQL）。 */
    public String explain(String planInput) {
        // liannu_explain 无引擎句柄（计划分析不需要引擎）——单独下行。
        try (Arena call = Arena.ofConfined()) {
            MemorySegment out = call.allocate(POINTER);
            int code = (int) EXPLAIN.invokeWithArguments(call.allocateFrom(planInput), out);
            if (code == 0) {
                return Native.takeString(out);
            }
            String message = Native.takeString(out);
            switch (code) {
                case 5 -> throw new LiannuPolicyException(message);
                case 6 -> throw new LiannuException("internal", message);
                default -> throw new LiannuInputException(message);
            }
        } catch (LiannuException e) {
            throw e;
        } catch (Throwable t) {
            throw new LiannuException("internal", "native call failed: " + t);
        }
    }

    @Override
    public synchronized void close() {
        if (!closed) {
            closed = true;
            try {
                FREE.invoke(handle);
            } catch (Throwable t) {
                throw new LiannuException("internal", "native free failed: " + t);
            }
            handle = MemorySegment.NULL;
        }
    }
}
