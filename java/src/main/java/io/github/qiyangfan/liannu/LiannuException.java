package io.github.qiyangfan.liannu;

/** 连弩错误基类（unchecked；按 code 区分，对应 C 接口错误码 6）。 */
public class LiannuException extends RuntimeException {
    private final String code;

    public LiannuException(String code, String message) {
        super(message);
        this.code = code;
    }

    public String getCode() {
        return code;
    }
}
