// SPDX-License-Identifier: MIT
#include "shelf.h"
#include <assert.h>
#include <string.h>

int main(void) {
    char url[320];
    assert(server_address(url, sizeof(url), "192.168.1.20:13378/books/"));
    assert(!strcmp(url, "http://192.168.1.20:13378/books"));
    assert(server_address(url, sizeof(url), "http://172.31.255.255"));
    assert(server_address(url, sizeof(url), "http://10.0.0.1"));
    assert(server_address(url, sizeof(url), "https://192.168.1.20"));
    assert(!strcmp(url, "https://192.168.1.20"));
    assert(server_address(url, sizeof(url), "books.example.org"));
    assert(!strcmp(url, "https://books.example.org"));
    const char *bad[] = {"http://172.32.0.1",
                         "http://127.0.0.1",
                         "http://example.org",
                         "http://10.1.1.1.example.org",
                         "http://192.168.1.1@evil.example",
                         "http://192.168.1.1:80@host",
                         "http://10.1.2.3:0",
                         "http://10.1.2.3:65536",
                         "http://10.1.2.3:80x",
                         "http://010.0.0.1",
                         "http://10.0.0.1?test",
                         "http://10.0.0.1#test",
                         "http://10.0.0.1\\evil",
                         "ftp://10.0.0.1",
                         "",
                         NULL};
    for (int i = 0; bad[i]; i++)
        assert(!server_address(url, sizeof(url), bad[i]));
    return 0;
}
