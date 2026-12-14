#ifndef OPENCC_VLC_STREAMING_IPC_H
#define OPENCC_VLC_STREAMING_IPC_H

#include <inttypes.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#ifdef _WIN32
#include <windows.h>
typedef LONG opencc_shared_word;
#else
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
typedef int32_t opencc_shared_word;
#endif

enum opencc_mapping_role { OPENCC_MAPPING_PCM, OPENCC_MAPPING_CAPTION };

struct opencc_mapping {
    void *view;
#ifdef _WIN32
    HANDLE handle;
#else
    char name[32];
    size_t size;
    bool owner;
#endif
};

static inline opencc_shared_word opencc_load(volatile opencc_shared_word *word)
{
#ifdef _WIN32
    return InterlockedCompareExchange(word, 0, 0);
#else
    return __atomic_load_n(word, __ATOMIC_SEQ_CST);
#endif
}

static inline opencc_shared_word opencc_increment(volatile opencc_shared_word *word)
{
#ifdef _WIN32
    return InterlockedIncrement(word);
#else
    return __atomic_add_fetch(word, 1, __ATOMIC_SEQ_CST);
#endif
}

static inline void opencc_store(volatile opencc_shared_word *word, opencc_shared_word value)
{
#ifdef _WIN32
    InterlockedExchange(word, value);
#else
    __atomic_store_n(word, value, __ATOMIC_SEQ_CST);
#endif
}

static inline bool opencc_acquire_producer(volatile opencc_shared_word *word)
{
#ifdef _WIN32
    return InterlockedCompareExchange(word, 1, 0) == 0;
#else
    opencc_shared_word unset = 0;
    return __atomic_compare_exchange_n(word, &unset, 1, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST);
#endif
}

static inline uint32_t opencc_process_id(void)
{
#ifdef _WIN32
    return (uint32_t)GetCurrentProcessId();
#else
    return (uint32_t)getpid();
#endif
}

static inline int64_t opencc_monotonic_us(void)
{
#ifdef _WIN32
    LARGE_INTEGER counter, frequency;
    QueryPerformanceCounter(&counter);
    QueryPerformanceFrequency(&frequency);
    return counter.QuadPart / frequency.QuadPart * 1000000
        + counter.QuadPart % frequency.QuadPart * 1000000 / frequency.QuadPart;
#else
    return (int64_t)(clock_gettime_nsec_np(CLOCK_UPTIME_RAW) / 1000);
#endif
}

static inline void opencc_mapping_close(struct opencc_mapping *mapping)
{
#ifdef _WIN32
    if (mapping->view) UnmapViewOfFile(mapping->view);
    if (mapping->handle) CloseHandle(mapping->handle);
#else
    if (mapping->view) munmap(mapping->view, mapping->size);
    if (mapping->owner) shm_unlink(mapping->name);
#endif
}

static inline bool opencc_mapping_open(struct opencc_mapping *mapping,
    enum opencc_mapping_role role, uint32_t pid, int64_t session, size_t size, bool create)
{
    memset(mapping, 0, sizeof(*mapping));
#ifdef _WIN32
    char name[96];
    snprintf(name, sizeof(name), "Local\\%s.%" PRIu32 ".%" PRIi64,
             role == OPENCC_MAPPING_PCM ? "OpenCCStreaming" : "OpenCCCaption", pid, session);
    if (create) {
        mapping->handle = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE,
                                              0, (DWORD)size, name);
        if (mapping->handle && GetLastError() == ERROR_ALREADY_EXISTS) {
            opencc_mapping_close(mapping);
            return false;
        }
    } else {
        mapping->handle = OpenFileMappingA(FILE_MAP_WRITE, FALSE, name);
    }
    if (mapping->handle)
        mapping->view = MapViewOfFile(mapping->handle, FILE_MAP_WRITE, 0, 0, size);
#else
    /* Darwin limits POSIX shared-memory names to 31 bytes. */
    snprintf(mapping->name, sizeof(mapping->name), "/occ%c%08" PRIx32 "%016" PRIx64,
             role == OPENCC_MAPPING_PCM ? 'p' : 's', pid, (uint64_t)session);
    const int fd = shm_open(mapping->name, create ? O_RDWR | O_CREAT | O_EXCL : O_RDWR, 0600);
    if (fd < 0)
        return false;
    mapping->size = size;
    mapping->owner = create;
    struct stat info;
    /* Darwin reports the shared object size rounded up to a VM page. */
    const bool sized = create ? ftruncate(fd, (off_t)size) == 0
                              : fstat(fd, &info) == 0 && info.st_size >= (off_t)size;
    if (sized) {
        void *view = mmap(NULL, size, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
        if (view != MAP_FAILED) mapping->view = view;
    }
    close(fd);
#endif
    if (mapping->view)
        return true;
    opencc_mapping_close(mapping);
    return false;
}

#endif
