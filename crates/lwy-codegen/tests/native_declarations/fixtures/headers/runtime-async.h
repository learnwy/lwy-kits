#ifndef LWY_APP_RUNTIME_ASYNC_H
#define LWY_APP_RUNTIME_ASYNC_H
#include <lwy-app/runtime.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct { uint64_t declaration; lwy_value snapshot; } lwy_runtime_async_input;
typedef enum { LWY_RT_ALL, LWY_RT_RACE } lwy_runtime_async_mode;
typedef struct {
    const lwy_runtime_outcome *outcomes; /* Borrowed in input order. */
    size_t count, winner;
    bool complete;
} lwy_runtime_async_result;
/* Inputs are copied snapshots at admission. Limit positive, race nonempty.
 * All members share the exact success/error/effect signature. */
lwy_runtime_status lwy_runtime_async_begin(lwy_runtime *, lwy_runtime_id scope,
    lwy_runtime_async_mode, const lwy_runtime_async_input *, size_t count,
    size_t limit, lwy_runtime_id *group);
/* Suspends the compiled parent; resume gets frame.group for typed read/release. */
lwy_runtime_status lwy_runtime_async_await(lwy_runtime *, lwy_runtime_id parent,
    lwy_runtime_id group);
lwy_runtime_status lwy_runtime_async_read(lwy_runtime *, lwy_runtime_id,
    lwy_runtime_async_result *);
lwy_runtime_status lwy_runtime_async_cancel(lwy_runtime *, lwy_runtime_id);
lwy_runtime_status lwy_runtime_async_release(lwy_runtime *, lwy_runtime_id *);
#ifdef __cplusplus
}
#endif
#endif
