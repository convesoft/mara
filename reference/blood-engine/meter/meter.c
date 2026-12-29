/* The Blood counterpart of the Rust test's `#[global_allocator]`: a malloc family that counts the
 * bytes requested and not yet freed, and passes the work to glibc. An executable that defines these
 * functions replaces glibc's at link time, which glibc supports ("Replacing malloc" in its manual);
 * the list of functions is the one given there. Linux with glibc only.
 *
 * Each block has a 16-byte header right before the pointer that the caller gets. */
#define _GNU_SOURCE
#include <errno.h>
#include <malloc.h>
#include <stdatomic.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <unistd.h>

extern void *__libc_malloc(size_t);
extern void __libc_free(void *);

struct header { size_t size; void *base; };
_Static_assert(sizeof(struct header) == 16, "keeps malloc's 16-byte alignment");

static _Atomic uint64_t live;

uint64_t meter_live_bytes(void) { return atomic_load_explicit(&live, memory_order_relaxed); }

static struct header *header_of(void *p) { return (struct header *)p - 1; }

/* `align` is a power of two. */
static void *take(size_t align, size_t size) {
    if (align < 16) align = 16;
    size_t extra = sizeof(struct header) + (align > 16 ? align : 0);
    if (size > PTRDIFF_MAX || extra > PTRDIFF_MAX - size) { errno = ENOMEM; return NULL; }
    void *base = __libc_malloc(size + extra);
    if (!base) return NULL;
    uintptr_t at = ((uintptr_t)base + sizeof(struct header) + align - 1) & ~(uintptr_t)(align - 1);
    *header_of((void *)at) = (struct header){ size, base };
    atomic_fetch_add_explicit(&live, size, memory_order_relaxed);
    return (void *)at;
}

void *malloc(size_t size) { return take(16, size); }

void free(void *p) {
    if (!p) return;
    struct header h = *header_of(p);
    atomic_fetch_sub_explicit(&live, h.size, memory_order_relaxed);
    __libc_free(h.base);
}

void *calloc(size_t count, size_t size) {
    size_t total;
    if (__builtin_mul_overflow(count, size, &total)) { errno = ENOMEM; return NULL; }
    void *p = take(16, total);
    return p ? memset(p, 0, total) : NULL;
}

void *realloc(void *p, size_t size) {
    if (!p) return malloc(size);
    if (size == 0) { free(p); return NULL; }
    void *fresh = take(16, size);
    if (!fresh) return NULL;
    size_t old = header_of(p)->size;
    memcpy(fresh, p, old < size ? old : size);
    free(p);
    return fresh;
}

static int power_of_two(size_t n) { return n && !(n & (n - 1)); }

void *memalign(size_t align, size_t size) {
    if (!power_of_two(align) || align > PTRDIFF_MAX / 2) { errno = EINVAL; return NULL; }
    return take(align, size);
}

void *aligned_alloc(size_t align, size_t size) { return memalign(align, size); }

int posix_memalign(void **out, size_t align, size_t size) {
    if (!power_of_two(align) || align % sizeof(void *) || align > PTRDIFF_MAX / 2) return EINVAL;
    int saved = errno;
    void *p = take(align, size);
    errno = saved;
    if (!p) return ENOMEM;
    *out = p;
    return 0;
}

void *valloc(size_t size) { return take((size_t)sysconf(_SC_PAGESIZE), size); }

void *pvalloc(size_t size) {
    size_t page = (size_t)sysconf(_SC_PAGESIZE);
    if (size > PTRDIFF_MAX) { errno = ENOMEM; return NULL; }
    return take(page, (size + page - 1) & ~(page - 1));
}

size_t malloc_usable_size(void *p) { return p ? header_of(p)->size : 0; }
