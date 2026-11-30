# Sapling 参数初始化

`librustzcash_init_zksnark_params_checked` 返回错误码。文件打开、读取、哈希和解析失败不再通过这个接口触发 panic。声明及参数约定见 `include/librustzcash.h`。

| 返回值 | 含义 |
|---|---|
| 0 | 成功，包括同一组哈希的重复初始化 |
| 1 | 空指针、非法路径长度、路径内含 NUL 或非法哈希格式 |
| 2 | 文件打开、读取或元数据错误，或不是普通文件 |
| 3 | 单个文件超过 64 MiB（包括尾部 transcript） |
| 4 | 完整文件快照的 BLAKE2b-512 哈希不匹配 |
| 5 | 哈希匹配，但参数无法解析 |
| 6 | 已成功初始化，调用方要求切换到不同哈希的参数 |
| 7 | 参数存储锁处于 poisoned 状态 |

## 状态与兼容性

- 每个文件只打开一次。读取有大小上限的字节快照，先核对完整哈希，再解析同一份字节；尾部 transcript 也参与哈希。
- Spend/Output 参数与两个验证密钥构成一个不可变对象，全部准备好后一次发布。加载失败不发布部分状态，可以重试。
- 并发初始化串行执行，避免同时加载多份大文件。同一组哈希重复调用直接成功，不再访问可能已经删除的临时文件；不同哈希不能覆盖已发布参数。
- 证明和验证操作通过统一访问器取得该对象，在实际运算前释放锁。未初始化时返回 `false`，不修改上下文或输出。这里仅保证“缺参数”失败的行为，其他证明/验签失败的状态回滚属于独立修改。
- 预期哈希必须来自调用方信任的配置，不能临时从待验证文件计算后当作信任依据。保持原有点解析策略和验证规则，Sprout 未修改。

旧的 `librustzcash_init_zksnark_params` 保持 void ABI，失败仍会终止进程，避免旧调用方把失败当成成功。SDK JNI 必须改用 checked 接口，将非零状态转换为明确异常；java-tron 只能在成功后设置 initialized 并启动相关服务。仅更新 Rust 库无法让旧 JNI 获得错误处理能力。

本次保留 release 的 `panic = 'abort'`。新接口处理上述预期错误，不承诺恢复任意内部 panic、内存耗尽或无效非空指针。哈希字符串必须是有效、以 NUL 结尾的 128 个小写十六进制字符；路径指针必须有声明的可读长度。

## 测试

在仓库根目录运行：

```sh
cargo test --offline --locked -p librustzcash --lib
SAPLING_TEST_PARAMS_DIR=/absolute/path/to/sdk/src/test/resources/params \
  cargo test --offline --locked -p librustzcash --lib \
  params::tests::real_parameters_initialize_via_checked_ffi -- --ignored --exact
```

第二条测试必须单独运行，因为它会发布进程级全局参数。默认哈希匹配 SDK 测试参数；验证生产参数时同时设置 `SAPLING_TEST_SPEND_HASH` 和 `SAPLING_TEST_OUTPUT_HASH` 为 java-tron 中固定的哈希。

`tests/parameter_init_ffi.cpp` 直接调用 release 动态库，检查错误返回、第二个文件失败后重试、八线程初始化、重复调用与参数冲突。可在 Linux/macOS 编译，测试程序和动态库必须使用同一架构。例如在本机架构下：

```sh
cargo build --offline --locked -p librustzcash --release
c++ -std=c++11 -pthread -I librustzcash/include \
  librustzcash/tests/parameter_init_ffi.cpp -L target/release -lrustzcash \
  -Wl,-rpath,"$PWD/target/release" -o /tmp/parameter-init-ffi
```

macOS 工具链若找不到 C++ 标准头文件，需要额外指定 SDK 的 `-isysroot` 和 `usr/include/c++/v1` 搜索路径。交叉编译时同时修改 Cargo target、C++ 架构选项与动态库目录。

给程序传入以下八个参数：

1. Spend 参数文件路径。
2. Output 参数文件路径。
3. 可信的 Spend 哈希。
4. 可信的 Output 哈希。
5. 测试用空文件路径。
6. 空文件的 BLAKE2b-512 哈希。
7. 不存在的文件路径。
8. 测试用 64 MiB + 1 字节的普通文件路径，可用稀疏文件。

2026-11-30 本地验证：15 项常规 Rust 测试通过；SDK 与 java-tron 生产参数各自通过专项初始化测试及 macOS x86_64 release FFI 测试；重链该 Rust 静态库后，现有 SDK 的 33 项 Java 测试通过。后者验证原有正常流程兼容性，不代表 JNI 已接入 checked 错误传播。Linux/Windows 和其他平台制品尚未验证。
