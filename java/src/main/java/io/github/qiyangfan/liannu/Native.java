package io.github.qiyangfan.liannu;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

/**
 * FFM 下行绑定（019）：符号查找、句柄与字符串的进出约定。
 *
 * <p>库加载：若设置 {@code LIANNU_NATIVE_LIB}，优先使用该文件（开发/CI 指向
 * {@code target/release/} 下的 cdylib）；否则从当前平台的可选 native jar 中解出
 * 动态库。未开启原生访问时（JDK 24+）JVM 给出标准警告或拒绝——文档与测试都带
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
        LIB = loadLibrary();
    }

    private static SymbolLookup loadLibrary() {
        String path = System.getenv("LIANNU_NATIVE_LIB");
        if (path != null && !path.isBlank()) {
            return SymbolLookup.libraryLookup(path, Arena.global());
        }

        String platform = platformId();
        String fileName = System.mapLibraryName("liannu_c");
        String resource = "META-INF/native/" + platform + "/" + fileName;
        ClassLoader loader = Native.class.getClassLoader();
        try (InputStream input = loader.getResourceAsStream(resource)) {
            if (input == null) {
                throw new IllegalStateException("No bundled liannu native library for " + platform
                        + "; add the io.github.qiyangfan:liannu-java-native-" + platform
                        + " dependency or set LIANNU_NATIVE_LIB");
            }
            Path extracted = Files.createTempFile("liannu-" + platform + "-", "-" + fileName);
            extracted.toFile().deleteOnExit();
            Files.copy(input, extracted, StandardCopyOption.REPLACE_EXISTING);
            return SymbolLookup.libraryLookup(extracted, Arena.global());
        } catch (IOException e) {
            throw new IllegalStateException("Could not load bundled liannu native library for "
                    + platform, e);
        }
    }

    private static String platformId() {
        String osName = System.getProperty("os.name", "").toLowerCase(java.util.Locale.ROOT);
        String os = switch (osName) {
            case String value when value.contains("mac") || value.contains("darwin") -> "macos";
            case String value when value.contains("linux") -> "linux";
            case String value when value.contains("windows") -> "windows";
            default -> throw new IllegalStateException("Unsupported liannu native platform: "
                    + osName + "/" + System.getProperty("os.arch", "unknown"));
        };
        String archName = System.getProperty("os.arch", "").toLowerCase(java.util.Locale.ROOT);
        String arch = switch (archName) {
            case "aarch64", "arm64" -> "aarch64";
            case "amd64", "x86_64", "x64" -> "x86_64";
            default -> throw new IllegalStateException("Unsupported liannu native platform: "
                    + os + "/" + archName);
        };
        return os + "-" + arch;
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

    /** 错误码名称查询（码表单点在 Native 层 liannu_error_code_name）：码 → 静态名。 */
    static final MethodHandle ERROR_CODE_NAME =
            downcall("liannu_error_code_name", FunctionDescriptor.of(POINTER, C_INT));

    /**
     * 查错误码名称（"ok"/"input"/"parse"/"depth"/"too_large"/"policy"/"engine"）；
     * 未知码返回 null。返回的是静态存储指针，只读不释放。
     */
    static String errorCodeName(int code) {
        try {
            MemorySegment p = (MemorySegment) ERROR_CODE_NAME.invokeWithArguments(code);
            if (p == null || p.equals(MemorySegment.NULL)) {
                return null;
            }
            // 静态存储指针：reinterpret 后读字符串，不做 liannu_string_free。
            return p.reinterpret(Long.MAX_VALUE).getString(0);
        } catch (Throwable t) {
            throw new LiannuException("internal", "error_code_name failed: " + t);
        }
    }

    /**
     * 错误码 → 异常（Engine/Workload 三处同构 switch 的收敛点）：先问 Native 层
     * 码名再分派；未知码显式 internal，不再把码 2/3/4 塌缩成输入错误。
     */
    static RuntimeException mapError(int code, String message) {
        String name = errorCodeName(code);
        if (name == null) {
            return new LiannuException("internal", "unknown code " + code);
        }
        return switch (name) {
            case "policy" -> new LiannuPolicyException(message);
            case "engine", "ok" -> new LiannuException("internal", message);
            case "input", "parse", "depth", "too_large" -> new LiannuInputException(message);
            default -> new LiannuException("internal", "unknown code " + code);
        };
    }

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
