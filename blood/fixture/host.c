/* The program around the static library. A trap ends an exported call of a library that C entered, not
   the process, so a trapped step ends its request alone. A Blood executable cannot call its own exports
   through C. The library sees no arguments, so they are passed here, each ending in a NUL. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "fixture.h"

int main(int argc, char **argv) {
    size_t size = 0;
    for (int i = 1; i < argc; i++) size += strlen(argv[i]) + 1;
    char *all = malloc(size + 1), *at = all;
    if (!all) return 1;
    for (int i = 1; i < argc; i++) {
        size_t length = strlen(argv[i]) + 1;
        memcpy(at, argv[i], length);
        at += length;
    }
    int status = fixture_main((const uint8_t *)all, size);
    int trap = blood_last_trap_code();
    if (trap) {
        fprintf(stderr, "fixture: trap %d: %s\n", trap, blood_last_trap_msg());
        return 101;
    }
    return status;
}
