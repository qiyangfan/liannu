package io.github.qiyangfan.liannu;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;

/**
 * 线程安全（jvm-binding 规格）：同一 Engine 与 Policy 被虚拟线程并发使用时，
 * 每个输入的结果与单线程逐字节一致。虚拟线程执行器自 JDK 21 正式，无预览特性。
 */
class ConcurrencyTest {

    @Test
    void closeWaitsForActiveNativeHandleUse() throws Exception {
        try (Engine engine = new Engine("postgres");
                Policy policy = new Policy("postgres", "{}");
                Catalog catalog = new Catalog("postgres",
                        "{\"version\":1,\"default_schema\":\"public\",\"schemas\":[{\"name\":\"public\",\"tables\":[]}]}")) {
            engine.lockHandle();
            policy.lockHandle();
            catalog.lockHandle();
            CountDownLatch started = new CountDownLatch(3);
            Thread[] closers = {
                    Thread.ofVirtual().start(() -> {
                        started.countDown();
                        engine.close();
                    }),
                    Thread.ofVirtual().start(() -> {
                        started.countDown();
                        policy.close();
                    }),
                    Thread.ofVirtual().start(() -> {
                        started.countDown();
                        catalog.close();
                    })
            };
            try {
                assertTrue(started.await(1, TimeUnit.SECONDS));
                for (Thread closer : closers) {
                    closer.join(20);
                    assertTrue(closer.isAlive(), "close returned while a native handle was in use");
                }
            } finally {
                catalog.unlockHandle();
                policy.unlockHandle();
                engine.unlockHandle();
            }
            for (Thread closer : closers) {
                closer.join(1_000);
                assertFalse(closer.isAlive(), "close did not finish after the native call released its handle");
            }
        }
    }

    @Test
    void virtualThreadsProduceByteIdenticalResults() throws Exception {
        List<String> inputs = List.of(
                "SELECT a FROM t",
                "SELECT COUNT(1) FROM orders",
                "DELETE FROM t",
                "SELECT * FROM s JOIN u ON s.id = u.id");
        try (Engine engine = new Engine("postgres");
                Policy policy = new Policy("postgres", "{}")) {
            List<String> serial = new ArrayList<>();
            for (String sql : inputs) {
                serial.add(engine.check(sql, policy));
            }
            ExecutorService executor = Executors.newVirtualThreadPerTaskExecutor();
            try {
                List<Future<String>> futures = new ArrayList<>();
                for (int round = 0; round < 8; round++) {
                    for (String sql : inputs) {
                        futures.add(executor.submit(() -> engine.check(sql, policy)));
                    }
                }
                int i = 0;
                for (Future<String> f : futures) {
                    assertEquals(serial.get(i % inputs.size()), f.get(),
                            "并发结果与单线程不一致（round " + (i / inputs.size()) + "）");
                    i++;
                }
            } finally {
                executor.shutdown();
            }
            assertEquals(inputs.size(), serial.size());
        }
    }
}
