/* Starts the static library that `scripts/blood program` builds from `mara.release` or `mara.debug`. Blood
   contains a trap only in an exported call of a library, so a request that traps ends alone only below a C
   entry (ADR-PORT-CALLS). The library sees no arguments, so they are passed here, each ending in a NUL. */
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mara.h"

/* As Rust's runtime does before `main`: a standard stream that the caller closed becomes `/dev/null`. The
   next file that the program opens would else take its number, and be read or written as that stream. */
static void open_closed_streams(void) {
    for (int stream = 0; stream < 3; stream++) {
        /* An open takes the lowest free number, which is this one. */
        if (fcntl(stream, F_GETFD) == -1 && errno == EBADF && open("/dev/null", O_RDWR) == -1) abort();
    }
}

int main(int argc, char **argv) {
    open_closed_streams();
    /* As in Rust: a closed reader is a failed write and no signal, also for the reason of a trap below. */
    signal(SIGPIPE, SIG_IGN);
    size_t size = 0;
    for (int i = 1; i < argc; i++) size += strlen(argv[i]) + 1;
    char *arguments = malloc(size + 1), *end = arguments;
    if (!arguments) {
        fputs("mara: no memory for the arguments\n", stderr);
        return 1;
    }
    for (int i = 1; i < argc; i++) {
        size_t length = strlen(argv[i]) + 1;
        memcpy(end, argv[i], length);
        end += length;
    }
    int status = mara_main((const uint8_t *)arguments, size);
    int trap = blood_last_trap_code();
    free(arguments);
    if (trap) {
        /* The status of a trap in an executable of Blood, and of a panic in Rust. */
        fprintf(stderr, "mara: %s\n", blood_last_trap_msg());
        return 101;
    }
    return status;
}
