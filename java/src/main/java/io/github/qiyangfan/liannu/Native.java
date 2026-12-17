package io.github.qiyangfan.liannu;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;

/**
 * FFM 下行绑定（019）：符号查找、句柄与字符串的进出约定。
 *
 * <p>库加载：环境变量 {@code LIANNU_NATIVE_LIB} 指向 liannu_c 动态库（开发/CI
 * 指向 {@code target/release/} 下的 cdylib；分平台 jar 的装载形态见 ADR-0049）。
 * 未开启原生访问时（JDK 24+）JVM 给出标准警告或拒绝——文档与测试都带
 * {@code --enable-native-access=ALL-UNNAMED}。
 */
final class Native {
    static final Linker LINKER = Linker.nativeLinker();
    static final SymbolLookup LIB;
    /** 指针布局：不同 JDK 的 canonicalLayouts 键名不一（pointer / void*），回退取用。 */
    static final MemoryLayout POINTER = java.util.stream.Stream.of("pointer", "void*")
            .map(k -> LINKER.canonicalLayouts().get(k))
            .filter(java.util.Objects::nonNull)
            .findFirst()
            .orElseThrow(() -> new IllegalStateException("canonical layouts missing a pointer"));
    /** 32 位整数布局（C int / 错误码）。 */
    static final MemoryLayout C_INT = java.util.stream.Stream.of("int", "int32_t")
            .map(k -> LINKER.canonicalLayouts().get(k))
            .filter(java.util.Objects::nonNull)
            .findFirst()
            .orElseThrow(() -> new IllegalStateException("canonical layouts missing an int"));

    static {
        String path = System.getenv("LIANNU_NATIVE_LIB");
        if (path == null || path.isBlank()) {
            throw new IllegalStateException(
                    "LIANNU_NATIVE_LIB is not set; point it at the liannu_c dynamic library "
                    + "(see docs/adr/ADR-0044-language-bindings.md ADR-0049)");
        }
        LIB = SymbolLookup.libraryLookup(path, Arena.global());
    }

    private Native() {}

    static MethodHandle downcall(String symbol, FunctionDescriptor descriptor) {
        MemorySegment symbolAddress =
                LIB.find(symbol).orElseThrow(() -> new IllegalStateException("symbol missing: " + symbol));
        return LINKER.downcallHandle(symbolAddress, descriptor);
    }

    /** 下行字符串：NUL 结尾 UTF-8（与 C 接口的输入约定一致）。 */
    static MemorySegment cString(Arena arena, String value) {
        return arena.allocateFrom(value);
    }

    static final java.lang.foreign.AddressLayout POINTER_ADDRESS = (java.lang.foreign.AddressLayout) POINTER;
    static final MethodHandle STRING_FREE =
            downcall("liannu_string_free", FunctionDescriptor.ofVoid(POINTER));

    /**
     * 取出操作结果：out 参数里存的是 C 层返回的 char*（指针的指针），先解引用
     * 再读字符串，读完立即 liannu_string_free 归还（内存约定：输出由调用方释放）。
     */
    static String takeString(MemorySegment outParam) {
        MemorySegment p = outParam.get(POINTER_ADDRESS, 0);
        if (p.equals(MemorySegment.NULL)) {
            throw new LiannuException("internal", "operation returned no output string");
        }
        // 返回指针段长度为 0（FFM 约定）——reinterpret 后再读 NUL 结尾字符串。
        String value = p.reinterpret(Long.MAX_VALUE).getString(0);
        try {
            STRING_FREE.invoke(p);
        } catch (Throwable t) {
            throw new LiannuException("internal", "string_free failed: " + t);
        }
        return value;
    }
}
