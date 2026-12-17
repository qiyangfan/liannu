package io.github.qiyangfan.liannu;

/** 输入错误（C 接口错误码 1：空指针、未登记方言、非法 UTF-8、输入超硬上限）。 */
public class LiannuInputException extends LiannuException {
    public LiannuInputException(String message) {
        super("input", message);
    }
}
