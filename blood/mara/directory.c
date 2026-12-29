/* The paths that libc finds, for directory.blood. Both functions work without `/proc`, as those of
 * Rust's standard library, which call the same. */
#define _GNU_SOURCE
#include <errno.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

/* Copies `found`, which this frees, into `out` when it fits, and returns its length, or -1 when
 * `found` is NULL. A caller with too little room asks again with the length. */
static int64_t give(char *found, char *out, uint64_t capacity) {
    if (found == NULL) return -1;
    size_t length = strlen(found);
    if (length <= capacity) memcpy(out, found, length);
    free(found);
    return (int64_t)length;
}

int64_t mara_real_path(const char *path, char *out, uint64_t capacity) {
    return give(realpath(path, NULL), out, capacity);
}

int64_t mara_working_directory(char *out, uint64_t capacity) {
    char *room = NULL;
    for (size_t size = 512;; size *= 2) {
        char *larger = realloc(room, size);
        if (larger == NULL) break;
        room = larger;
        if (getcwd(room, size) != NULL) return give(room, out, capacity);
        if (errno != ERANGE) break;
    }
    int code = errno;
    free(room);
    errno = code;
    return -1;
}
