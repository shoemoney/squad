#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
/* Observe and pause the real receipt open; never change its flags or result. */
#include <fcntl.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
#include <time.h>

static _Thread_local int observing;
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

/* Resolve the next libc symbol, never call our own exported entry again.
   Forward exactly the original arguments, flags, return value and errno. */
static int needs_mode(int flags) {
    if (flags & O_CREAT) return 1;
#ifdef O_TMPFILE
    if ((flags & O_TMPFILE) == O_TMPFILE) return 1;
#endif
    return 0;
}

int open(const char *path, int flags, ...) {
    int incoming_errno = errno;
    mode_t mode = 0;
    if (needs_mode(flags)) { va_list args; va_start(args, flags); mode = va_arg(args, int); va_end(args); }
    int (*original)(const char *, int, ...) = (int (*)(const char *, int, ...))dlsym(RTLD_NEXT, "open");
    if (!original) { errno = ENOSYS; return -1; }
    receipt_barrier(path, flags);
    errno = incoming_errno;
    if (needs_mode(flags)) return original(path, flags, mode);
    return original(path, flags);
}

int open64(const char *path, int flags, ...) {
    int incoming_errno = errno;
    mode_t mode = 0;
    if (needs_mode(flags)) { va_list args; va_start(args, flags); mode = va_arg(args, int); va_end(args); }
    int (*original)(const char *, int, ...) = (int (*)(const char *, int, ...))dlsym(RTLD_NEXT, "open64");
    if (!original) { errno = ENOSYS; return -1; }
    receipt_barrier(path, flags);
    errno = incoming_errno;
    if (needs_mode(flags)) return original(path, flags, mode);
    return original(path, flags);
}

int openat(int directory, const char *path, int flags, ...) {
    int incoming_errno = errno;
    mode_t mode = 0;
    if (needs_mode(flags)) { va_list args; va_start(args, flags); mode = va_arg(args, int); va_end(args); }
    int (*original)(int, const char *, int, ...) = (int (*)(int, const char *, int, ...))dlsym(RTLD_NEXT, "openat");
    if (!original) { errno = ENOSYS; return -1; }
    receipt_barrier(path, flags);
    errno = incoming_errno;
    if (needs_mode(flags)) return original(directory, path, flags, mode);
    return original(directory, path, flags);
}

int openat64(int directory, const char *path, int flags, ...) {
    int incoming_errno = errno;
    mode_t mode = 0;
    if (needs_mode(flags)) { va_list args; va_start(args, flags); mode = va_arg(args, int); va_end(args); }
    int (*original)(int, const char *, int, ...) = (int (*)(int, const char *, int, ...))dlsym(RTLD_NEXT, "openat64");
    if (!original) { errno = ENOSYS; return -1; }
    receipt_barrier(path, flags);
    errno = incoming_errno;
    if (needs_mode(flags)) return original(directory, path, flags, mode);
    return original(directory, path, flags);
}

int __open_2(const char *path, int flags) {
    int incoming_errno = errno;
    int (*original)(const char *, int) = (int (*)(const char *, int))dlsym(RTLD_NEXT, "__open_2");
    if (!original) { errno = ENOSYS; return -1; }
    receipt_barrier(path, flags);
    errno = incoming_errno;
    return original(path, flags);
}

int __open64_2(const char *path, int flags) {
    int incoming_errno = errno;
    int (*original)(const char *, int) = (int (*)(const char *, int))dlsym(RTLD_NEXT, "__open64_2");
    if (!original) { errno = ENOSYS; return -1; }
    receipt_barrier(path, flags);
    errno = incoming_errno;
    return original(path, flags);
}

int __openat_2(int directory, const char *path, int flags) {
    int incoming_errno = errno;
    int (*original)(int, const char *, int) = (int (*)(int, const char *, int))dlsym(RTLD_NEXT, "__openat_2");
    if (!original) { errno = ENOSYS; return -1; }
    receipt_barrier(path, flags);
    errno = incoming_errno;
    return original(directory, path, flags);
}

int __openat64_2(int directory, const char *path, int flags) {
    int incoming_errno = errno;
    int (*original)(int, const char *, int) = (int (*)(int, const char *, int))dlsym(RTLD_NEXT, "__openat64_2");
    if (!original) { errno = ENOSYS; return -1; }
    receipt_barrier(path, flags);
    errno = incoming_errno;
    return original(directory, path, flags);
}
