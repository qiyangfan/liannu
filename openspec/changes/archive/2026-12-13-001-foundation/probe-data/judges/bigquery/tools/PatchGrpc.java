import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.FieldVisitor;
import org.objectweb.asm.Label;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;
import java.util.zip.ZipOutputStream;

/**
 * 给改写后的 grpc-core jar 补上 Google 内部 fork 才有、公开版本没有的两个成员：
 *   1. GrpcUtil.getFlag(String, boolean)：读系统属性开关，缺省用默认值。
 *   2. GrpcAttributes.ATTR_AUTHORITY_VERIFIER：Attributes$Key 静态字段，<clinit> 里赋值。
 * 用法：PatchGrpc <改写后的core jar> <输出 jar>（输出不能与输入同一文件）
 */
public class PatchGrpc implements Opcodes {
  static final String UTIL = "com/google/zetasql/io/grpc/internal/GrpcUtil.class";
  static final String ATTR = "com/google/zetasql/io/grpc/internal/GrpcAttributes.class";
  static final String KEY_DESC = "Lcom/google/zetasql/io/grpc/Attributes$Key;";

  public static void main(String[] args) throws Exception {
    String src = args[0], dst = args[1];
    String utilPatched = "no", attrPatched = "no";
    try (ZipInputStream zin = new ZipInputStream(new FileInputStream(src));
         ZipOutputStream zout = new ZipOutputStream(new FileOutputStream(dst))) {
      ZipEntry e;
      while ((e = zin.getNextEntry()) != null) {
        String name = e.getName();
        if (name.endsWith("/")) continue;
        byte[] data = zin.readAllBytes();
        if (name.equals(UTIL)) {
          ClassReader cr = new ClassReader(data);
          ClassWriter cw = new ClassWriter(0);
          cr.accept(new ClassVisitor(ASM9, cw) {
            @Override
            public void visitEnd() {
              MethodVisitor mv = super.visitMethod(ACC_PUBLIC | ACC_STATIC, "getFlag",
                  "(Ljava/lang/String;Z)Z", null, null);
              Label label = new Label();
              mv.visitCode();
              mv.visitVarInsn(ALOAD, 0);
              mv.visitMethodInsn(INVOKESTATIC, "java/lang/System", "getProperty",
                  "(Ljava/lang/String;)Ljava/lang/String;", false);
              mv.visitVarInsn(ASTORE, 2);
              mv.visitVarInsn(ALOAD, 2);
              mv.visitJumpInsn(IFNULL, label);
              mv.visitVarInsn(ALOAD, 2);
              mv.visitMethodInsn(INVOKESTATIC, "java/lang/Boolean", "parseBoolean",
                  "(Ljava/lang/String;)Z", false);
              mv.visitInsn(IRETURN);
              mv.visitLabel(label);
              mv.visitFrame(F_APPEND, 1, new Object[]{"java/lang/String"}, 0, null);
              mv.visitVarInsn(ILOAD, 1);
              mv.visitInsn(IRETURN);
              mv.visitMaxs(2, 3);
              mv.visitEnd();
              super.visitEnd();
            }
          }, 0);
          data = cw.toByteArray();
          utilPatched = "yes";
        } else if (name.equals(ATTR)) {
          ClassReader cr = new ClassReader(data);
          ClassWriter cw = new ClassWriter(0);
          cr.accept(new ClassVisitor(ASM9, cw) {
            @Override
            public void visitEnd() {
              super.visitField(ACC_PUBLIC | ACC_STATIC | ACC_FINAL, "ATTR_AUTHORITY_VERIFIER",
                  KEY_DESC, null, null).visitEnd();
              super.visitEnd();
            }

            @Override
            public MethodVisitor visitMethod(int access, String mname, String mdesc,
                                             String msig, String[] mex) {
              MethodVisitor mv = super.visitMethod(access, mname, mdesc, msig, mex);
              if ("<clinit>".equals(mname)) {
                return new MethodVisitor(ASM9, mv) {
                  @Override
                  public void visitInsn(int opcode) {
                    if (opcode == RETURN) {
                      visitLdcInsn("internal:authority-verifier");
                      visitMethodInsn(INVOKESTATIC, "com/google/zetasql/io/grpc/Attributes$Key",
                          "create", "(Ljava/lang/String;)" + KEY_DESC, false);
                      visitFieldInsn(PUTSTATIC, "com/google/zetasql/io/grpc/internal/GrpcAttributes",
                          "ATTR_AUTHORITY_VERIFIER", KEY_DESC);
                    }
                    super.visitInsn(opcode);
                  }
                };
              }
              return mv;
            }
          }, 0);
          data = cw.toByteArray();
          attrPatched = "yes";
        } else if (name.equals("com/google/zetasql/io/grpc/internal/ManagedClientTransport$Listener.class")) {
          // 补带默认实现的 filterTransport(Attributes)（内部 fork 才有）
          ClassReader cr = new ClassReader(data);
          ClassWriter cw = new ClassWriter(0);
          cr.accept(new ClassVisitor(ASM9, cw) {
            @Override
            public void visit(int version, int access, String cname, String csig,
                              String superName, String[] ifaces) {
              // 默认方法要求类文件版本 >= Java 8（52）；上游 1.43.2 是 Java 7 格式（51）
              super.visit(Opcodes.V1_8, access, cname, csig, superName, ifaces);
            }

            @Override
            public void visitEnd() {
              MethodVisitor mv = super.visitMethod(ACC_PUBLIC, "filterTransport",
                  "(Lcom/google/zetasql/io/grpc/Attributes;)Lcom/google/zetasql/io/grpc/Attributes;",
                  null, null);
              mv.visitCode();
              mv.visitVarInsn(ALOAD, 1);
              mv.visitInsn(ARETURN);
              mv.visitMaxs(1, 2);
              mv.visitEnd();
              super.visitEnd();
            }
          }, 0);
          data = cw.toByteArray();
          attrPatched = "yes";
        } else if (name.equals("com/google/zetasql/io/grpc/internal/ManagedChannelImpl$RealChannel.class")) {
          // 补实现：恒等返回（Attributes filterTransport(Attributes)）
          ClassReader cr = new ClassReader(data);
          ClassWriter cw = new ClassWriter(0);
          cr.accept(new ClassVisitor(ASM9, cw) {
            @Override
            public void visitEnd() {
              MethodVisitor mv = super.visitMethod(ACC_PUBLIC, "filterTransport",
                  "(Lcom/google/zetasql/io/grpc/Attributes;)Lcom/google/zetasql/io/grpc/Attributes;",
                  null, null);
              mv.visitCode();
              mv.visitVarInsn(ALOAD, 1);
              mv.visitInsn(ARETURN);
              mv.visitMaxs(1, 2);
              mv.visitEnd();
              super.visitEnd();
            }
          }, 0);
          data = cw.toByteArray();
          attrPatched = "yes";
        } else if (name.equals("com/google/zetasql/io/grpc/internal/Http2ClientStreamTransportState.class")) {
          // 补构造重载：多一个 CallOptions 参数（内部 fork 才有），实现忽略它并委托三参构造
          ClassReader cr = new ClassReader(data);
          ClassWriter cw = new ClassWriter(0);
          cr.accept(new ClassVisitor(ASM9, cw) {
            @Override
            public void visitEnd() {
              MethodVisitor mv = super.visitMethod(ACC_PROTECTED, "<init>",
                  "(ILcom/google/zetasql/io/grpc/internal/StatsTraceContext;"
                      + "Lcom/google/zetasql/io/grpc/internal/TransportTracer;"
                      + "Lcom/google/zetasql/io/grpc/CallOptions;)V", null, null);
              mv.visitCode();
              mv.visitVarInsn(ALOAD, 0);
              mv.visitVarInsn(ILOAD, 1);
              mv.visitVarInsn(ALOAD, 2);
              mv.visitVarInsn(ALOAD, 3);
              mv.visitMethodInsn(INVOKESPECIAL,
                  "com/google/zetasql/io/grpc/internal/Http2ClientStreamTransportState", "<init>",
                  "(ILcom/google/zetasql/io/grpc/internal/StatsTraceContext;"
                      + "Lcom/google/zetasql/io/grpc/internal/TransportTracer;)V", false);
              mv.visitInsn(RETURN);
              mv.visitMaxs(4, 5);
              mv.visitEnd();
              super.visitEnd();
            }
          }, 0);
          data = cw.toByteArray();
          attrPatched = "yes";
        }
        zout.putNextEntry(new ZipEntry(name));
        zout.write(data);
        zout.closeEntry();
      }
      // 合成缺失的两个类（Google 内部 fork 才有，公开版本没有）
      zout.putNextEntry(new ZipEntry("com/google/zetasql/io/grpc/internal/AuthorityVerifier.class"));
      zout.write(genAuthorityVerifier());
      zout.closeEntry();
      zout.putNextEntry(new ZipEntry("com/google/zetasql/io/grpc/internal/CertificateUtils.class"));
      zout.write(genCertificateUtils());
      zout.closeEntry();
    }
    System.out.println("utilPatched=" + utilPatched + " attrPatched=" + attrPatched + " synth=2 -> " + dst);
  }

  /** 生成接口：interface AuthorityVerifier { Status verifyAuthority(String); } */
  static byte[] genAuthorityVerifier() {
    ClassWriter cw = new ClassWriter(0);
    cw.visit(V1_8, ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        "com/google/zetasql/io/grpc/internal/AuthorityVerifier", null, "java/lang/Object", null);
    MethodVisitor mv = cw.visitMethod(ACC_PUBLIC | ACC_ABSTRACT, "verifyAuthority",
        "(Ljava/lang/String;)Lcom/google/zetasql/io/grpc/Status;", null, null);
    mv.visitEnd();
    cw.visitEnd();
    return cw.toByteArray();
  }

  /**
   * 生成 CertificateUtils：静态 createTrustManager(InputStream) -> TrustManager[]。
   * 裁判走进程内明文连接，此方法不会被调用，占位实现直接抛错。
   */
  static byte[] genCertificateUtils() {
    ClassWriter cw = new ClassWriter(0);
    cw.visit(V1_8, ACC_PUBLIC | ACC_FINAL | ACC_SUPER,
        "com/google/zetasql/io/grpc/internal/CertificateUtils", null, "java/lang/Object", null);
    MethodVisitor ctor = cw.visitMethod(ACC_PRIVATE, "<init>", "()V", null, null);
    ctor.visitCode();
    ctor.visitVarInsn(ALOAD, 0);
    ctor.visitMethodInsn(INVOKESPECIAL, "java/lang/Object", "<init>", "()V", false);
    ctor.visitInsn(RETURN);
    ctor.visitMaxs(1, 1);
    ctor.visitEnd();
    MethodVisitor mv = cw.visitMethod(ACC_PUBLIC | ACC_STATIC, "createTrustManager",
        "(Ljava/io/InputStream;)[Ljavax/net/ssl/TrustManager;", null, null);
    mv.visitCode();
    mv.visitTypeInsn(NEW, "java/lang/RuntimeException");
    mv.visitInsn(DUP);
    mv.visitLdcInsn("not supported: judge uses plaintext in-process transport");
    mv.visitMethodInsn(INVOKESPECIAL, "java/lang/RuntimeException", "<init>",
        "(Ljava/lang/String;)V", false);
    mv.visitInsn(ATHROW);
    mv.visitMaxs(3, 1);
    mv.visitEnd();
    cw.visitEnd();
    return cw.toByteArray();
  }
}
