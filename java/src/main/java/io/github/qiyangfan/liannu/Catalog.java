package io.github.qiyangfan.liannu;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.invoke.MethodHandle;

/** 目录句柄（不可变，跨调用复用；AutoCloseable）。 */
public final class Catalog implements AutoCloseable {
    private static final MemoryLayout POINTER = Native.POINTER;
    private static final MethodHandle NEW =
            Native.downcall("liannu_catalog_new", FunctionDescriptor.of(POINTER, POINTER, POINTER));
    private static final MethodHandle FREE =
            Native.downcall("liannu_catalog_free", FunctionDescriptor.ofVoid(POINTER));

    private final Arena arena = Arena.ofAuto();
    private MemorySegment handle;
    private boolean closed;

    public Catalog(String dialect, String catalogJson) {
        try (Arena call = Arena.ofConfined()) {
            MemorySegment out = (MemorySegment)
                    NEW.invoke(call.allocateFrom(dialect), call.allocateFrom(catalogJson));
            if (out.equals(MemorySegment.NULL)) {
                throw new LiannuInputException("catalog json is invalid or dialect is unknown");
            }
            this.handle = out;
        } catch (Throwable t) {
            if (t instanceof LiannuException le) {
                throw le;
            }
            throw new LiannuException("internal", "catalog_new failed: " + t);
        }
    }

    synchronized MemorySegment handle() {
        if (closed) {
            throw new LiannuInputException("catalog is closed");
        }
        return handle;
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
