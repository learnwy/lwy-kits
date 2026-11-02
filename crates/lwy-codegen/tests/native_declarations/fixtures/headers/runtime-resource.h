#ifndef LWY_APP_RUNTIME_RESOURCE_H
#define LWY_APP_RUNTIME_RESOURCE_H
#include <lwy-app/runtime-host.h>
#ifdef __cplusplus
extern "C" {
#endif
/* Only runtime-owned guards own native tokens. A copied locator is not an owner:
 * every move rotates its generation and invalidates all old locators. */
typedef struct { lwy_runtime_id id; } lwy_runtime_resource;
typedef struct {
    uint64_t kind, revision;
    void *state;
    void (*dispose)(void *, lwy_runtime_mailbox *, lwy_runtime_id resource, void *native);
} lwy_runtime_disposal;
lwy_runtime_status lwy_runtime_resource_kinds_add(lwy_runtime *, const lwy_runtime_disposal *, size_t);
lwy_runtime_status lwy_runtime_resource_acquire(lwy_runtime *, lwy_runtime_id task,
    const lwy_runtime_disposal *, void *native, size_t native_bytes,
    bool stream, lwy_runtime_resource *guard);
/* Factory admission reserves guard/native-byte/cleanup capacity BEFORE native
 * dispatch. A successful callback transfers native ownership into that guard.
 * Only OK consumes native ownership; rejection leaves it with the adapter.
 * Adoption moves the success into a destination frame before resuming code. */
lwy_runtime_status lwy_runtime_factory_call(lwy_runtime *, lwy_runtime_id task,
    const lwy_runtime_operation *, const lwy_runtime_operation *, const lwy_runtime_host *,
    lwy_value input, const lwy_runtime_disposal *, size_t native_bytes, bool stream,
    lwy_runtime_id *ticket);
lwy_runtime_status lwy_runtime_factory_complete(lwy_runtime_mailbox *, lwy_runtime_id,
    void *native);
lwy_runtime_status lwy_runtime_resource_return(lwy_runtime *, lwy_runtime_id task,
    lwy_runtime_resource *source, lwy_runtime_outcome *empty_return_slot);
lwy_runtime_status lwy_runtime_resource_adopt(lwy_runtime *, lwy_runtime_outcome *owned,
    lwy_runtime_id task, lwy_runtime_resource *empty_destination);
lwy_runtime_status lwy_runtime_resource_move(lwy_runtime *, lwy_runtime_resource *source,
    lwy_runtime_id destination_task, lwy_runtime_resource *empty_destination);
lwy_runtime_status lwy_runtime_resource_borrow(lwy_runtime *, lwy_runtime_resource,
    void **native);
lwy_runtime_status lwy_runtime_resource_unborrow(lwy_runtime *, lwy_runtime_resource);
lwy_runtime_status lwy_runtime_resource_close(lwy_runtime *, lwy_runtime_resource *);
/* Disposal is unconditional and may complete immediately; callback only records
 * an acknowledgement. Native memory is no longer accessed after acknowledgement. */
lwy_runtime_status lwy_runtime_resource_acknowledge(lwy_runtime_mailbox *,
    lwy_runtime_id, uint32_t failure_code);
/* One pending next; terminal none permanently ends a stream. The compiled
 * immediately-awaited operation owns the borrow until settle/cancel+ack. */
lwy_runtime_status lwy_runtime_stream_next(lwy_runtime *, lwy_runtime_resource);
lwy_runtime_status lwy_runtime_stream_settle(lwy_runtime *, lwy_runtime_resource, bool none);
lwy_runtime_status lwy_runtime_stream_request(lwy_runtime *, lwy_runtime_resource,
    lwy_runtime_id task, const lwy_runtime_operation *, const lwy_runtime_operation *,
    const lwy_runtime_host *, lwy_value, lwy_runtime_id *ticket);
lwy_runtime_status lwy_runtime_stream_complete(lwy_runtime_mailbox *, lwy_runtime_id ticket,
    lwy_runtime_outcome *owned, bool none);
#ifdef __cplusplus
}
#endif
#endif
