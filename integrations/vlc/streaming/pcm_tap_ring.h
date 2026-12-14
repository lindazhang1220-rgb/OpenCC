#ifndef OPENCC_VLC_PCM_TAP_RING_H
#define OPENCC_VLC_PCM_TAP_RING_H

#include <stddef.h>
#include <stdint.h>
#include "streaming_ipc.h"

#define OPENCC_PCM_VERSION UINT32_C(2)
#define OPENCC_PCM_SLOTS 64u
#define OPENCC_PCM_BYTES 32768u
#define OPENCC_PCM_FLUSH UINT32_C(0x80000000)
#define OPENCC_PCM_DRAIN UINT32_C(0x40000000)
#define OPENCC_PCM_BOUND UINT32_C(0x20000000)
#define OPENCC_PCM_CAP_DRAIN 1

/* Single writer and single reader. The reader copies a committed slot
 * before advancing tail. Unsigned index subtraction also works at wrap. */
struct opencc_pcm_slot {
    int64_t output_pts_us;
    int64_t callback_us;
    int64_t callback_qpc_us;
    uint32_t sample_rate;
    uint32_t channels;
    uint32_t fourcc;
    uint32_t frames;
    uint32_t flags;
    uint32_t bytes;
    uint8_t pcm[OPENCC_PCM_BYTES];
};

struct opencc_pcm_ring {
    uint32_t version;
    volatile opencc_shared_word head;
    volatile opencc_shared_word tail;
    volatile opencc_shared_word drops;
    volatile opencc_shared_word producer;
    /* Older consumers leave this word zero. */
    volatile opencc_shared_word capabilities;
    struct opencc_pcm_slot slots[OPENCC_PCM_SLOTS];
};

#ifdef __cplusplus
static_assert(sizeof(opencc_shared_word) == 4, "32-bit shared indexes required");
static_assert(offsetof(struct opencc_pcm_ring, slots) == 24, "ring layout");
static_assert(offsetof(struct opencc_pcm_slot, pcm) == 48, "slot layout");
#else
_Static_assert(sizeof(opencc_shared_word) == 4, "32-bit shared indexes required");
_Static_assert(offsetof(struct opencc_pcm_ring, slots) == 24, "ring layout");
_Static_assert(offsetof(struct opencc_pcm_slot, pcm) == 48, "slot layout");
#endif

#endif
