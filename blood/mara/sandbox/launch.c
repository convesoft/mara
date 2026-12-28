/* The Linux calls that start Soufflé confined, for launch.blood. Blood chooses the policy and
 * prepares all memory before `fork`. The child makes only async-signal-safe calls and either
 * executes Soufflé inside every restriction or reports the step that failed and ends. */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <signal.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

/* Both architectures share these numbers. Older headers lack them. */
#define CALL_CLOSE_RANGE 436
#define CALL_CREATE_RULESET 444
#define CALL_ADD_RULE 445
#define CALL_RESTRICT_SELF 446

#define RULESET_VERSION 1u
#define RULE_PATH_BENEATH 1
#define RANGE_CLOEXEC 4u

struct ruleset {
    uint64_t files, network, scopes;
};

struct rule {
    uint64_t access;
    int32_t object;
} __attribute__((packed));

/* `Plan` of launch.blood. */
struct plan {
    uint64_t memory_bytes, output_bytes;
    int32_t input, output, errors, ruleset;
    uint32_t arguments, instructions, own_pid;
    int32_t umask;
};

/* `Step` of launch.blood. */
enum step { PREPARE, DESCRIPTORS, PRIVILEGES, DOMAIN, FILTER, EXECUTE };

struct report {
    int32_t step, code;
};

enum { MAX_ARGUMENTS = 15, MAX_INSTRUCTIONS = 64 };

/* `Architecture` of policy.blood; 0 where Mara has no filter. */
int32_t mara_sandbox_architecture(void) {
#if defined(__x86_64__) && defined(__LP64__)
    return 1;
#elif defined(__aarch64__) && defined(__AARCH64EL__)
    return 2;
#else
    return 0;
#endif
}

/* The highest Landlock ABI of the kernel. */
int32_t mara_sandbox_landlock_abi(void) {
    return (int32_t)syscall(CALL_CREATE_RULESET, NULL, (size_t)0, RULESET_VERSION);
}

/* A new ruleset, close-on-exec as the kernel makes it. */
int32_t mara_sandbox_ruleset(uint64_t files, uint64_t network, uint64_t scopes) {
    struct ruleset rights = {files, network, scopes};
    return (int32_t)syscall(CALL_CREATE_RULESET, &rights, sizeof rights, 0u);
}

static void close_keeping_errno(int fd) {
    int code = errno;
    if (fd >= 0) close(fd);
    errno = code;
}

/* Allows `access` beneath the directory, or on the file, at `path`. `opened` tells which of the
 * two calls failed. */
int32_t mara_sandbox_allow(int32_t ruleset, const char *path, uint64_t access, int32_t *opened) {
    int object = open(path, O_PATH | O_CLOEXEC);
    *opened = object >= 0;
    if (object < 0) return -1;
    struct rule rule = {access, object};
    long added = syscall(CALL_ADD_RULE, ruleset, RULE_PATH_BENEATH, &rule, 0u);
    close_keeping_errno(object);
    return added == 0 ? 0 : -1;
}

/* Writes the path of `path` without links into `real`, and returns its length. */
int64_t mara_sandbox_resolve(const char *path, char *real, uint64_t capacity) {
    char *found = realpath(path, NULL);
    if (found == NULL) return -1;
    size_t length = strlen(found);
    if (length > capacity) {
        free(found);
        errno = ENAMETOOLONG;
        return -1;
    }
    memcpy(real, found, length);
    free(found);
    return (int64_t)length;
}

static _Noreturn void refuse(int out, enum step step) {
    struct report report = {step, errno};
    /* Less than PIPE_BUF into an empty pipe, so the kernel writes all of it. */
    while (write(out, &report, sizeof report) < 0 && errno == EINTR) {}
    _exit(127);
}

static int limit(int resource, uint64_t bytes) {
    struct rlimit both = {bytes, bytes};
    return setrlimit(resource, &both);
}

static _Noreturn void enter(const struct plan *plan, const int *held, int out, pid_t parent,
                            const char *directory, char *const *arguments,
                            struct sock_filter *program) {
    static char *const no_environment[] = {NULL};
    /* The kernel kills Soufflé when the thread that started it ends. A parent that ended before
     * this call is no longer the parent. */
    if (prctl(PR_SET_PDEATHSIG, SIGKILL) != 0) refuse(out, PREPARE);
    if (getppid() != parent) {
        errno = ESRCH;
        refuse(out, PREPARE);
    }
    for (int to = 0; to < 3; to++)
        if (dup2(held[to], to) < 0) refuse(out, PREPARE);
    if (chdir(directory) != 0) refuse(out, PREPARE);
    if (limit(RLIMIT_AS, plan->memory_bytes) != 0) refuse(out, PREPARE);
    if (limit(RLIMIT_FSIZE, plan->output_bytes) != 0) refuse(out, PREPARE);
    /* A soft core limit of 1 byte, not 0: a piped `core_pattern` then starts no handler
     * (ADR-LIMIT-STOPS-NOT-CRASHES). An inherited hard limit of 0 stays, and never fails a run. */
    struct rlimit core;
    if (getrlimit(RLIMIT_CORE, &core) == 0 && core.rlim_max >= 1) {
        core.rlim_cur = 1;
        (void)setrlimit(RLIMIT_CORE, &core);
    }
    /* `exec` keeps an ignored signal ignored. These two end Soufflé at a limit or a closed pipe. */
    if (signal(SIGXFSZ, SIG_DFL) == SIG_ERR || signal(SIGPIPE, SIG_DFL) == SIG_ERR)
        refuse(out, PREPARE);
    if (plan->umask >= 0) umask((mode_t)plan->umask);
    /* The daemon blocks the signals that stop it, and a child inherits the mask. */
    sigset_t none;
    sigemptyset(&none);
    if (sigprocmask(SIG_SETMASK, &none, NULL) != 0) refuse(out, PREPARE);

    /* Close-on-exec, not closed, because `out` reports a failed `exec`. */
    if (syscall(CALL_CLOSE_RANGE, 3u, ~0u, RANGE_CLOEXEC) != 0) refuse(out, DESCRIPTORS);
    if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0) refuse(out, PRIVILEGES);
    if (syscall(CALL_RESTRICT_SELF, held[3], 0u) != 0) refuse(out, DOMAIN);
    program[plan->own_pid].k = (uint32_t)getpid();
    struct sock_fprog filter = {(unsigned short)plan->instructions, program};
    if (syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, 0u, &filter) != 0) refuse(out, FILTER);
    execve(arguments[0], arguments, no_environment);
    refuse(out, EXECUTE);
}

/* 1 when the child `pid` ended, with its exit status or, negated, its signal in `ended`; 0 while
 * it runs and `block` is 0. */
int32_t mara_sandbox_reap(int32_t pid, int32_t block, int32_t *ended) {
    int status;
    pid_t got;
    do got = waitpid(pid, &status, block ? 0 : WNOHANG);
    while (got < 0 && errno == EINTR);
    if (got <= 0) return (int32_t)got;
    *ended = WIFSIGNALED(status) ? -WTERMSIG(status) : WEXITSTATUS(status);
    return 1;
}

/* Only for a child that was not reaped, whose number no other process can have. */
int32_t mara_sandbox_kill(int32_t pid) {
    return kill(pid, SIGKILL);
}

/* Starts `souffle` confined as `plan` says and returns its process ID once it executes. After a
 * failure no child is left, and `step` names what failed. `arguments` holds NUL-terminated
 * strings one after another; `filter` holds `struct sock_filter`s. */
int32_t mara_sandbox_start(const char *souffle, const char *directory, const char *arguments,
                           const struct plan *plan, const uint8_t *filter, int32_t *step) {
    char *list[MAX_ARGUMENTS + 2] = {(char *)souffle};
    struct sock_filter program[MAX_INSTRUCTIONS];
    int held[4] = {plan->input, plan->output, plan->errors, plan->ruleset};
    int report[2] = {-1, -1}, made[2];
    pid_t pid = -1;
    *step = PREPARE;
    if (plan->arguments > MAX_ARGUMENTS || plan->instructions > MAX_INSTRUCTIONS ||
        plan->own_pid >= plan->instructions) {
        errno = EINVAL;
        return -1;
    }
    for (uint32_t at = 0; at < plan->arguments; at++) {
        list[at + 1] = (char *)arguments;
        arguments += strlen(arguments) + 1;
    }
    memcpy(program, filter, plan->instructions * sizeof *program);

    /* Copies above the standard streams, which the child replaces one after another. */
    int copied = 0;
    while (copied < 4) {
        int copy = fcntl(held[copied], F_DUPFD_CLOEXEC, 3);
        if (copy < 0) break;
        held[copied++] = copy;
    }
    if (copied == 4 && pipe2(made, O_CLOEXEC) == 0) {
        report[0] = fcntl(made[0], F_DUPFD_CLOEXEC, 3);
        if (report[0] >= 0) report[1] = fcntl(made[1], F_DUPFD_CLOEXEC, 3);
        close_keeping_errno(made[0]);
        close_keeping_errno(made[1]);
        if (report[1] >= 0) {
            pid_t parent = getpid();
            pid = fork();
            if (pid == 0) enter(plan, held, report[1], parent, directory, list, program);
        }
    }
    close_keeping_errno(report[1]);
    while (copied > 0) close_keeping_errno(held[--copied]);
    if (pid < 0) {
        close_keeping_errno(report[0]);
        return -1;
    }

    /* `exec` closes the pipe, so that nothing arrives from a child that started. */
    struct report failed;
    ssize_t got;
    do got = read(report[0], &failed, sizeof failed);
    while (got < 0 && errno == EINTR);
    if (got == 0) {
        close(report[0]);
        return pid;
    }
    if (got != sizeof failed) failed = (struct report){PREPARE, got < 0 ? errno : EIO};
    close(report[0]);
    int32_t ended;
    kill(pid, SIGKILL);
    mara_sandbox_reap(pid, 1, &ended);
    *step = failed.step;
    errno = failed.code;
    return -1;
}
