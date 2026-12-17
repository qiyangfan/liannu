package io.github.qiyangfan.liannu;

/** 策略错误（C 接口错误码 5：策略文本不合策略模式）。 */
public class LiannuPolicyException extends LiannuException {
    public LiannuPolicyException(String message) {
        super("policy", message);
    }
}
