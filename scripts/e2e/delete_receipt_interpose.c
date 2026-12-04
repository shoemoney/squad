/* Observe and pause the real receipt open; never change its flags or result. */
#include <fcntl.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
#include <time.h>

static int observing;
__attribute__((constructor)) static void loaded(void) {
    const char *root = getenv("SQUAD_E2E_DELETE_RECEIPT_BARRIER");
    if (!root) return;
    char path[4096]; snprintf(path, sizeof path, "%s/loaded", root);
    FILE *file = fopen(path, "w");
    if (file) { fputs("loaded", file); fclose(file); }
}
static void receipt_barrier(const char *path, int flags) {
    const char *root = getenv("SQUAD_E2E_DELETE_RECEIPT_BARRIER");
    if (!root || !path || observing) return;
    /* Discovery may read receipts from earlier retired sessions. Observe every
       mutating open, including broken writes without O_CREAT or O_EXCL. */
    if ((flags & O_ACCMODE) == O_RDONLY && !(flags & (O_CREAT | O_TRUNC))) return;
    size_t length = strlen(path);
    if (strcmp(path, ".deleted") != 0 &&
        (length < 9 || strcmp(path + length - 9, "/.deleted") != 0)) return;
    observing = 1;
    char entered[4096], release[4096];
    snprintf(entered, sizeof entered, "%s/entered", root);
    snprintf(release, sizeof release, "%s/release", root);
    FILE *file = fopen(entered, "w");
    if (file) { fprintf(file, "%d", flags); fclose(file); }
    struct timespec start, now;
    clock_gettime(CLOCK_MONOTONIC, &start);
    while (access(release, F_OK) != 0) {
        clock_gettime(CLOCK_MONOTONIC, &now);
        if (now.tv_sec - start.tv_sec >= 30) break;
        usleep(1000);
    }
    observing = 0;
}
static int observed_open(const char *path, int flags, ...) {
    mode_t mode = 0;
    if (flags & O_CREAT) { va_list args; va_start(args, flags); mode = va_arg(args, int); va_end(args); }
    receipt_barrier(path, flags);
    return open(path, flags, mode);
}
static int observed_openat(int directory, const char *path, int flags, ...) {
    mode_t mode = 0;
    if (flags & O_CREAT) { va_list args; va_start(args, flags); mode = va_arg(args, int); va_end(args); }
    receipt_barrier(path, flags);
    return openat(directory, path, flags, mode);
}
#define INTERPOSE(replacement, original) \
__attribute__((used)) static struct { const void *a; const void *b; } pair_##original \
__attribute__((section("__DATA,__interpose"))) = {(const void *)&replacement, (const void *)&original};
INTERPOSE(observed_open, open)
INTERPOSE(observed_openat, openat)
