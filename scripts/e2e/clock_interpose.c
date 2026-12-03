/* Fixture-only monotonic clock injection into a child server. */
#include <stdlib.h>
#include <stdint.h>
#include <fcntl.h>
#include <unistd.h>
#include <time.h>
#include <mach/mach_time.h>
static uint64_t offset(void) {
    const char *path = getenv("SQUAD_E2E_CLOCK_FILE");
    if (!path) return 0;
    int fd = open(path, O_RDONLY);
    if (fd < 0) return 0;
    char data[64] = {0};
    ssize_t count = read(fd, data, sizeof(data)-1);
    close(fd);
    return count > 0 ? strtoull(data, NULL, 10) : 0;
}
static uint64_t ticks(void) {
    mach_timebase_info_data_t info;
    mach_timebase_info(&info);
    return offset() * info.denom / info.numer;
}
static uint64_t injected_absolute(void) { return mach_absolute_time() + ticks(); }
static uint64_t injected_continuous(void) { return mach_continuous_time() + ticks(); }
static int injected_clock(clockid_t id, struct timespec *out) {
    int result = clock_gettime(id, out);
    if (!result && id != CLOCK_REALTIME) {
        uint64_t ns = (uint64_t)out->tv_nsec + offset();
        out->tv_sec += ns / 1000000000;
        out->tv_nsec = ns % 1000000000;
    }
    return result;
}
#define INTERPOSE(replacement, original) \
__attribute__((used)) static struct { const void *a; const void *b; } pair_##original \
__attribute__((section("__DATA,__interpose"))) = {(const void *)&replacement, (const void *)&original};
INTERPOSE(injected_absolute, mach_absolute_time)
INTERPOSE(injected_continuous, mach_continuous_time)
INTERPOSE(injected_clock, clock_gettime)
