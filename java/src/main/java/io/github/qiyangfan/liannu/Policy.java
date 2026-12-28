package io.github.qiyangfan.liannu;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.invoke.MethodHandle;
import java.util.concurrent.locks.ReentrantReadWriteLock;

/** 策略句柄（构造即校验；不可变，close 等待进行中的调用结束；AutoCloseable）。 */
public final class Policy implements AutoCloseable {
    private static final MethodHandle NEW =
            Native.downcall("liannu_policy_new",
                    FunctionDescriptor.of(Native.POINTER,
                            Native.POINTER,
                            Native.POINTER));
    private static final MethodHandle FREE =
            Native.downcall("liannu_policy_free",
                    FunctionDescriptor.ofVoid(Native.POINTER));

    private final Arena arena = Arena.ofAuto();
    private final ReentrantReadWriteLock lifecycle = new ReentrantReadWriteLock(true);
    private MemorySegment handle;
    private boolean closed;

    public Policy(String dialect, String policyJson) {
        try (Arena call = Arena.ofConfined()) {
            MemorySegment out = (MemorySegment)
                    NEW.invoke(call.allocateFrom(dialect), call.allocateFrom(policyJson));
            if (out.equals(MemorySegment.NULL)) {
                throw new LiannuPolicyException(
                        "policy text is invalid or dialect is unknown: " + dialect);
            }
            this.handle = out;
        } catch (LiannuPolicyException e) {
            throw e;
        } catch (Throwable t) {
            throw new LiannuException("internal", "policy_new failed: " + t);
        }
    }

    // 返回时持有读锁；对应的 C 调用完成后必须调用 unlockHandle。
    MemorySegment lockHandle() {
        lifecycle.readLock().lock();
        if (closed) {
            lifecycle.readLock().unlock();
            throw new LiannuInputException("policy is closed");
        }
        return handle;
    }

    void unlockHandle() {
        lifecycle.readLock().unlock();
    }

    @Override
    public void close() {
        lifecycle.writeLock().lock();
        try {
            if (!closed) {
                closed = true;
                try {
                    FREE.invoke(handle);
                } catch (Throwable t) {
                    throw new LiannuException("internal", "native free failed: " + t);
                }
                handle = MemorySegment.NULL;
            }
        } finally {
            lifecycle.writeLock().unlock();
        }
    }
}
