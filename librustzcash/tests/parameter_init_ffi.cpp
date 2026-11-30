// Release-library smoke test. See PARAMETER_INITIALIZATION.md for invocation.
#include <cstddef>
#include "librustzcash.h"
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <thread>
#include <vector>

static uint32_t initialize(const char* spend, const char* sh,
                           const char* output, const char* oh) {
    return librustzcash_init_zksnark_params_checked(
        reinterpret_cast<const codeunit*>(spend), std::strlen(spend), sh,
        reinterpret_cast<const codeunit*>(output), std::strlen(output), oh);
}

static void expect(uint32_t actual, uint32_t expected) {
    if (actual != expected) {
        std::cerr << "Expected status " << expected << ", received " << actual << '\n';
        std::exit(1);
    }
}

int main(int argc, char** argv) {
    if (argc != 9) {
        std::cerr << "Usage: parameter-init-ffi spend output spend-hash output-hash "
                     "empty-file empty-hash missing-file oversized-file\n";
        return 2;
    }
    const char* spend = argv[1];
    const char* output = argv[2];
    const char* sh = argv[3];
    const char* oh = argv[4];
    const char* empty = argv[5];
    const char* empty_hash = argv[6];
    const char* missing = argv[7];
    const char* oversized = argv[8];

    expect(librustzcash_init_zksnark_params_checked(nullptr, 0, nullptr,
                                                  nullptr, 0, nullptr),
           LIBRUSTZCASH_INIT_INVALID_ARGUMENT);
    expect(initialize(spend, "bad hash", output, oh), LIBRUSTZCASH_INIT_INVALID_ARGUMENT);
    expect(initialize(missing, sh, output, oh), LIBRUSTZCASH_INIT_IO_ERROR);
    expect(initialize(oversized, sh, output, oh), LIBRUSTZCASH_INIT_TOO_LARGE);
    expect(initialize(empty, sh, output, oh), LIBRUSTZCASH_INIT_HASH_MISMATCH);
    expect(initialize(empty, empty_hash, output, oh), LIBRUSTZCASH_INIT_INVALID_PARAMETERS);
    // First file succeeds, second fails: must not publish half a parameter set.
    expect(initialize(spend, sh, empty, empty_hash), LIBRUSTZCASH_INIT_INVALID_PARAMETERS);

    // Retry through the exported ABI, racing several threads on the first success.
    std::vector<uint32_t> results(8, 99);
    std::vector<std::thread> threads;
    for (size_t i = 0; i < results.size(); ++i) {
        threads.emplace_back([&, i] { results[i] = initialize(spend, sh, output, oh); });
    }
    for (auto& thread : threads) thread.join();
    for (auto result : results) expect(result, LIBRUSTZCASH_INIT_OK);

    // Repeated requests are keyed by digests, so temporary paths are not reopened.
    expect(initialize(missing, sh, missing, oh), LIBRUSTZCASH_INIT_OK);
    expect(initialize(spend, empty_hash, output, oh), LIBRUSTZCASH_INIT_ALREADY_INITIALIZED);
    expect(initialize(spend, sh, output, oh), LIBRUSTZCASH_INIT_OK);
    // Existing callers retain their success ABI with the already-loaded set.
    librustzcash_init_zksnark_params(
        reinterpret_cast<const codeunit*>(spend), std::strlen(spend), sh,
        reinterpret_cast<const codeunit*>(output), std::strlen(output), oh);
    std::cout << "Release FFI initialization, error propagation, retry and concurrency passed\n";
}
