// SPDX-License-Identifier: MIT
#include "pair.h"
#include <assert.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

static atomic_int offset;
int64_t y2_ms(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000 + t.tv_nsec / 1000000 + atomic_load(&offset);
}

char *y2_asset(const char *name, size_t *size) {
    (void)size;
    assert(!strcmp(name, "setup.txt"));
    FILE *file = fopen("assets/setup.txt", "rb");
    assert(file);
    char *text = calloc(1, 8192);
    assert(text);
    assert(fread(text, 1, 8191, file) > 0);
    fclose(file);
    return text;
}

int main(int argc, char **argv) {
    assert(argc == 2);
    Pair pair = {.key_only = !strcmp(argv[1], "key")};
    pthread_t thread;
    assert(pthread_create(&thread, NULL, serve_phone, &pair) == 0);
    while (!atomic_load(&pair.ready) && !atomic_load(&pair.done))
        usleep(5000);
    if (!atomic_load(&pair.ready)) {
        fprintf(stderr, "%s\n", pair.error);
        return 1;
    }
    if (!strcmp(argv[1], "key"))
        atomic_store(&offset, 840000); // Still usable after 14 minutes.
    // Only this test executable exposes the synthetic pairing session.
    printf("%s %s %s\n", pair.host, pair.pin, pair.fingerprint);
    fflush(stdout);
    if (!strcmp(argv[1], "cancel"))
        atomic_store(&pair.stop, true);
    if (!strcmp(argv[1], "expire"))
        atomic_store(&offset, 901000);
    pthread_join(thread, NULL);
    if (!strcmp(argv[1], "limit"))
        assert(pair.error && strstr(pair.error, "attempts"));
    else if (!strcmp(argv[1], "expire") || !strcmp(argv[1], "cancel"))
        assert(pair.error);
    else {
        assert(!pair.error);
        assert(!strcmp(pair.input.address, "https://books.example.test/proxy"));
        assert(!strcmp(pair.input.secret, "a+b %&="));
        assert(pair.input.key == !strcmp(argv[1], "key"));
        if (!pair.input.key)
            assert(!strcmp(pair.input.user, "reader"));
    }
}
