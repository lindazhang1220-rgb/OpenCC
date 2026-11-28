#pragma once

#include <chrono>
#include <cstdio>
#include "transcribe.h"

inline transcribe_status opencc_benchmark_transcribe_run(
        transcribe_session *session, const float *pcm, int samples,
        const transcribe_run_params *params) {
    const auto start = std::chrono::steady_clock::now();
    const auto status = transcribe_run(session, pcm, samples, params);
    const auto elapsed = std::chrono::steady_clock::now() - start;
    std::fprintf(stderr, "OPENCC_BENCH_TRANSCRIBE_WINDOW seconds=%.9f samples=%d status=%d\n",
                 std::chrono::duration<double>(elapsed).count(), samples, static_cast<int>(status));
    return status;
}

#define transcribe_run opencc_benchmark_transcribe_run
