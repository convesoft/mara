/* The program around the static library. A trap ends an exported call of a library that C entered, not
   the process, so a trapped step ends its request alone. A Blood executable cannot call its own exports
   through C. The library sees no arguments, so the only one is passed here. */
#include <stdio.h>
#include <string.h>
#include "mcp_fixture.h"

int main(int argc, char **argv) {
    if (argc != 2) {
        fputs("usage: mcp_fixture SESSION\n", stderr);
        return 2;
    }
    int status = mcp_fixture_main((const uint8_t *)argv[1], strlen(argv[1]));
    int trap = blood_last_trap_code();
    if (trap) {
        fprintf(stderr, "mcp_fixture: trap %d: %s\n", trap, blood_last_trap_msg());
        return 101;
    }
    return status;
}
