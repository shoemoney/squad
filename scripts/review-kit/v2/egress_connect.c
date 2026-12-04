/* macOS connect interposer: no payloads or authorization are inspected. */
#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>
static int audit_fd = -1;
static pthread_mutex_t audit_lock = PTHREAD_MUTEX_INITIALIZER;
__attribute__((constructor)) static void audit_init(void) {
    const char *path = getenv("KIT2_EGRESS_LOG");
    if (!path) return;
    audit_fd = open(path, O_WRONLY|O_CREAT|O_APPEND, 0600);
    if (audit_fd < 0) _exit(125);
    const char *ready = "{\"kind\":\"collector-ready\"}\n";
    if (write(audit_fd, ready, strlen(ready)) < 0) _exit(125);
    /* Optional owned-process profiling barrier, after exec and before main. */
    if (getenv("KIT2_PROFILE_STOP")) raise(SIGSTOP);
}
static int audited_connect(int fd, const struct sockaddr *sa, socklen_t len) {
    char address[INET6_ADDRSTRLEN] = "unsupported";
    unsigned port = 0;
    if (sa && sa->sa_family == AF_INET && len >= sizeof(struct sockaddr_in)) {
        const struct sockaddr_in *s = (const struct sockaddr_in *)sa;
        inet_ntop(AF_INET, &s->sin_addr, address, sizeof(address)); port=ntohs(s->sin_port);
    } else if (sa && sa->sa_family == AF_INET6 && len >= sizeof(struct sockaddr_in6)) {
        const struct sockaddr_in6 *s = (const struct sockaddr_in6 *)sa;
        inet_ntop(AF_INET6, &s->sin6_addr, address, sizeof(address)); port=ntohs(s->sin6_port);
    }
    char destination[128]; snprintf(destination,sizeof(destination),"%s:%u",address,port);
    const char *allowed=getenv("KIT2_ALLOWED_DESTINATIONS");
    int permit=0;
    if (allowed && (strncmp(address,"127.",4)==0 || strcmp(address,"::1")==0)) {
        char list[4096]; snprintf(list,sizeof(list),"%s",allowed);
        char *save=NULL;
        for (char *s=strtok_r(list,",",&save);s;s=strtok_r(NULL,",",&save))
            if (strcmp(s,destination)==0) permit=1;
    }
    if (audit_fd < 0) _exit(125);
    pthread_mutex_lock(&audit_lock);
    char line[256]; int n=snprintf(line,sizeof(line),"{\"kind\":\"connect\",\"pid\":%d,\"address\":\"%s\",\"port\":%u,\"allowed\":%s}\n",getpid(),address,port,permit?"true":"false");
    if (write(audit_fd,line,(size_t)n)!=n) _exit(125);
    pthread_mutex_unlock(&audit_lock);
    if (!permit) { errno=EPERM; return -1; }
    return connect(fd,sa,len);
}
__attribute__((used)) static struct { const void *replacement; const void *original; } interpose
__attribute__((section("__DATA,__interpose"))) = { (const void *)audited_connect, (const void *)connect };
