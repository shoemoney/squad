// Inject latency only into syncs on this run's temporary filesystem paths.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
static void delay(int fd) {
    const char *root = getenv("SQUAD_SLOW_TMP");
    if (!root) return;
    char link[64], path[PATH_MAX];
    snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
    ssize_t n = readlink(link, path, sizeof(path)-1);
    if (n < 0) return;
    path[n] = 0;
    size_t len = strlen(root);
    if (strncmp(path, root, len) == 0 && path[len] == '/') {
        struct timespec wait = {.tv_nsec = 2000000};
        nanosleep(&wait, NULL);
    }
}
int fsync(int fd) {
    int (*real)(int) = dlsym(RTLD_NEXT, "fsync");
    delay(fd);
    return real(fd);
}
int fdatasync(int fd) {
    int (*real)(int) = dlsym(RTLD_NEXT, "fdatasync");
    delay(fd);
    return real(fd);
}
