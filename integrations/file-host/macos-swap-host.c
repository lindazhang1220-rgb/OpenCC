#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/stat.h>
#include <unistd.h>

int main(int argc, char **argv)
{
    if (argc != 6)
        return 2;
    int lock = open(argv[1], O_CREAT | O_NOFOLLOW | O_RDWR | O_CLOEXEC, 0600);
    struct stat locked, host, slot;
    if (lock < 0 || fstat(lock, &locked) || !S_ISREG(locked.st_mode) ||
        locked.st_uid != getuid() || flock(lock, LOCK_EX | LOCK_NB)) {
        fputs("Another OpenCC operation is using this host. Try again.\n", stderr);
        return 1;
    }
    if (lstat(argv[2], &host) || lstat(argv[3], &slot) ||
        !S_ISDIR(host.st_mode) || !S_ISDIR(slot.st_mode) ||
        host.st_dev != slot.st_dev || host.st_ino != strtoull(argv[4], NULL, 10) ||
        slot.st_ino != strtoull(argv[5], NULL, 10)) {
        fputs("The host or its recovery copy changed. Rescan in OpenCC.\n", stderr);
        return 1;
    }
    if (renamex_np(argv[2], argv[3], RENAME_SWAP)) {
        fprintf(stderr, "Unable to update the installed application: %s\n", strerror(errno));
        return 1;
    }
    close(lock);
    return 0;
}
