# Research

官方证据调研（2026-12-24，逐条 URL 已验证；结论供登记表与规则甄别引用）。

## 1. 版本冻结基线：1.6.47（2026-12-12）

- memcached.org 首页："The latest stable memcached release is v1.6.47"。https://memcached.org/
- 1.6.47 发布说明（2026-12-12，"Massive fix release"）。https://github.com/memcached/memcached/wiki/ReleaseNotes1647
- 项目不用 GitHub Releases（页面为空），发布走 git tag + wiki 发布说明；近期 tag：1.6.47（2026-12-12）、1.6.46（2026-11-28）、1.6.45（2026-07-10）……节奏不规则，无 LTS/维护线概念（长期支持由发行版承担）。https://github.com/memcached/memcached/tags
- 冻结锚：协议文档 https://raw.githubusercontent.com/memcached/memcached/1.6.47/doc/protocol.txt ；manpage https://raw.githubusercontent.com/memcached/memcached/1.6.47/doc/memcached.1 （两者 1.6.47 tag 与 master 内容一致，已逐一验证）。

## 2. 文本协议命令面（protocol.txt @1.6.47 唯一规范源）

- 存储六条："Storage commands (there are six: set, add, replace, append, prepend and cas)"，语法 `<cmd> <key> <flags> <exptime> <bytes> [noreply]`，cas 多 `<cas unique>`。
- 读取四条：get/gets（`get <key>*`，一或多 key）、gat/gats（`gat <exptime> <key>*`）。
- delete 单 key（`delete <key> [noreply]`，官方明文单 key 无通配）；incr/decr；touch。
- flush_all 四变体（裸 / `<delay>` / `noreply` / `<delay> noreply`），语义 "all items whose update time is earlier … to be ignored for retrieval purposes"（默认立即、不真正释放内存）。
- version、verbosity `<num> [noreply]`、quit、stats（子命令官方明示 "not documented in this version of the protocol, and are subject to change"）、cache_memlimit `<MB> [noreply]`、shutdown [graceful]（默认禁用，`-A` 开启）。
- 命令名 "lower-case and are case-sensitive"。

## 3. Meta 协议（1.6 系列，同在 protocol.txt Meta Commands 章节）

- 命令码 mg（get）/ms（set）/md（delete）/ma（arithmetic）/me（debug）/mn（no-op）；骨架 `<cm> <key> <datalen*> <flags…>`，key 均为单 key（"one key string"）。
- **MD 不能全删**（无通配/全量语义 flag）；**meta 协议无 flush 语义**（官方："The meta commands will not replace specialized commands that do not sit in the Storage or Retrieval categories"）。官方文档页 https://docs.memcached.org/protocols/meta/ （wiki MetaCommands 已重定向至此；`doc/meta_protocol.txt` 在 master 与 1.6.47 均不存在，经 GitHub API 目录列表与 raw 404 验证）。

## 4. 二进制协议：官方弃用

- "There is also a deprecated 'binary' which no longer receives updates"；"The Meta protocol … is recommended for all new clients"。弃用原因清单（安全问题/效率/扩展性/SASL 难用）。https://docs.memcached.org/protocols/

## 5. 错误响应面（protocol.txt "Error strings"）

- `ERROR`（命令名不存在）、`CLIENT_ERROR <error>`（输入行不符协议）、`SERVER_ERROR <error>`（服务端错误；severe 时唯一会关连接的情形）。

## 6. 限制面

- key ≤ 250 字符、不得含控制字符或空白（protocol.txt Keys 章节）。
- value 上限默认 1m，可配 1k–1G（manpage `-I, --max-item-size`）。

## 7. 危险面确认

- 无 ACL/角色/命令级授权；认证只有连接级两种且默认关闭（二进制 SASL `-S`、文本 `-Y`；官方定位 "Memcache has few authentication and no security layers whatsoever"）。https://docs.memcached.org/protocols/binarysasl/
- 服务端 kill 开关（manpage）：`-F`（禁 flush_all）、`-X`（禁 stats cachedump 与 lru_crawler metadump）、`-A`（开 shutdown，默认禁用）。`lru_crawler mgdump` 与 metadump 一样逐条输出有效 item；协议没有说明 `-X` 是否禁用 mgdump。
- flush_all 是唯一应用连接即可发的无 key 全量失效命令；delete/md 均单 key；lru_crawler crawl 只清过期项；metadump/cachedump/mgdump/watch 都是运维扫描或观察面，不作为全量失效判定；cache_memlimit 只改上限不删数据。

## 8. Java 客户端生态

- spymemcached：实质停滞——Maven 最新 2.12.3（2017-05），couchbase 仓库 archived（2021-04 最后 push）；`MemcachedClient.flush()/flush(int delay)` 暴露 flush_all。https://central.sonatype.com/artifact/net.spy/spymemcached 、https://github.com/couchbase/spymemcached
- xmemcached：活跃（2.4.9，2025-11-18）；`flushAll()/flushAll(long)/flushAllWithNoReply()/flushAll(int,…)` 全变体暴露；协议面 text+binary 两套工厂，无 meta 实现。https://github.com/killme2008/xmemcached

## 9. 运维命令边界

- 官方无「仅限管理员」命令标记页；边界靠服务端启动开关（-F/-X/-A/-S/-Y），所有协议命令默认对任何已连接客户端开放；slabs/lru_crawler/watch/stats 子命令官方多处标注 "subject to change"。

## 立项口径

冻结 Memcached 1.6.47：文本协议 + meta 命令面以 protocol.txt @1.6.47 为唯一规范源；二进制协议不收录；登记表人工甄别、每条引 protocol.txt 章节；上游无 LTS，升级以 tag diff 驱动重甄别。兼容品核查：memcached 无需要声明兼容边界的活跃分叉（15.4 派生规则一不涉及）。
