package io.github.qiyangfan.liannu.nativebundle;

/** Reports whether this optional native artifact matches the running platform. */
public final class NativeLibraryInfo {
    private NativeLibraryInfo() {}

    /** Returns whether this artifact contains the native library for the current OS and CPU. */
    public static boolean supportsCurrentPlatform() {
        String osName = System.getProperty("os.name", "").toLowerCase(java.util.Locale.ROOT);
        String os;
        if (osName.contains("mac") || osName.contains("darwin")) {
            os = "macos";
        } else if (osName.contains("linux")) {
            os = "linux";
        } else if (osName.contains("windows")) {
            os = "windows";
        } else {
            return false;
        }

        String archName = System.getProperty("os.arch", "").toLowerCase(java.util.Locale.ROOT);
        String arch = switch (archName) {
            case "aarch64", "arm64" -> "aarch64";
            case "amd64", "x86_64", "x64" -> "x86_64";
            default -> null;
        };
        if (arch == null) {
            return false;
        }

        String resource = "/META-INF/native/" + os + "-" + arch + "/"
                + System.mapLibraryName("liannu_c");
        return NativeLibraryInfo.class.getResource(resource) != null;
    }
}
