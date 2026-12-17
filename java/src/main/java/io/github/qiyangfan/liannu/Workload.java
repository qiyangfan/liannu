package io.github.qiyangfan.liannu;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.invoke.MethodHandle;

/**
 * 工作负载分析（019；契约 workload-analysis/1）：分析调用方导入的执行样本
 * 与聚合观测。不连接数据库、不执行 SQL；返回内核原样规范 JSON。
 *
 * <p>SQL 指纹需要引擎闭包：内部按输入方言构造临时引擎（默认限额）。
 */
public final class Workload {
    private static final MemoryLayout POINTER = Native.POINTER;
    private static final MemoryLayout INT = Native.C_INT;
    private static final MethodHandle ANALYZE =
            Native.downcall("liannu_workload", FunctionDescriptor.of(INT, POINTER, POINTER));

    private Workload() {}

    public static String analyze(String inputJson) {
        try (Arena call = Arena.ofConfined()) {
            MemorySegment out = call.allocate(POINTER);
            int code = (int) ANALYZE.invokeWithArguments(call.allocateFrom(inputJson), out);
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
}
