import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.commons.ClassRemapper;
import org.objectweb.asm.commons.Remapper;

import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;
import java.util.zip.ZipOutputStream;

/**
 * 把 grpc-core jar 的 io.grpc 包整体改写到 com.google.zetasql.io.grpc 前缀下，
 * 与 zetasql-client 打包时的 shaded 命名一致。用 ASM 重映射（保留 class 文件结构合法），
 * META-INF/services 文本同步改写。
 * 用法：Relocate <源jar> <目标jar>
 */
public class Relocate {
  public static void main(String[] args) throws Exception {
    String src = args[0], dst = args[1];
    String prefix = "com/google/zetasql/";
    Remapper remapper = new Remapper() {
      @Override
      public String map(String internalName) {
        if (internalName.startsWith("io/grpc")) return prefix + internalName;
        return internalName;
      }
    };
    int n = 0, s = 0;
    try (ZipInputStream zin = new ZipInputStream(new FileInputStream(src));
         ZipOutputStream zout = new ZipOutputStream(new FileOutputStream(dst))) {
      ZipEntry e;
      while ((e = zin.getNextEntry()) != null) {
        String name = e.getName();
        if (name.endsWith("/")) continue;
        byte[] data = zin.readAllBytes();
        if (name.endsWith(".class")) {
          ClassReader cr = new ClassReader(data);
          ClassWriter cw = new ClassWriter(0);
          cr.accept(new ClassRemapper(cw, remapper), 0);
          data = cw.toByteArray();
          if (name.startsWith("io/")) name = prefix + name;
          n++;
        } else if (name.startsWith("META-INF/services/io.grpc")) {
          String txt = new String(data, StandardCharsets.UTF_8)
              .replace("io.grpc", "com.google.zetasql.io.grpc");
          data = txt.getBytes(StandardCharsets.UTF_8);
          name = "META-INF/services/com.google.zetasql.io.grpc"
              + name.substring("META-INF/services/io.grpc".length());
          s++;
        } else if (name.startsWith("io/")) {
          name = prefix + name;
        }
        zout.putNextEntry(new ZipEntry(name));
        zout.write(data);
        zout.closeEntry();
      }
    }
    System.out.println("relocated classes=" + n + " services=" + s + " -> " + dst);
  }
}
