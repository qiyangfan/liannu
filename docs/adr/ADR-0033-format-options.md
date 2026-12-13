# ADR-0033 选项与默认值

状态：已接受　日期：2026-12-13

## 决策

八个选项：keyword_case（upper/lower/preserve，默认 upper）、indent（1–8，默认 2）、indent_style（space/tab）、line_width（20–1000，默认 80）、comma_position（trailing/leading）、layout（adaptive/expanded）、lines_between_statements（0–5，默认 1）、newline（lf/crlf/auto）。不提供标识符大小写选项（改了会改变大小写敏感方言下的引用目标）。未知选项、越界取值被拒。选项影响输出但不影响判定。

## 理由

选项只留影响大的八个，避免选项空间变成维护负担。

## 备选方案

- 开放到每个子句怎么排：选项组合爆炸，无法穷举测试。

## 影响

- 初版 keyword_case 的 preserve 语义随翻译器落地；upper/lower 的应用点为持续项。
