#ifndef LWY_APP_RUNTIME_H
#define LWY_APP_RUNTIME_H
#include <lwy-app/value.h>
#ifdef __cplusplus
extern "C" {
#endif
#define LWY_RUNTIME_ABI_REVISION 2u
typedef struct lwy_runtime lwy_runtime;
typedef struct lwy_runtime_mailbox lwy_runtime_mailbox;
typedef enum { LWY_RT_TASK_ID=1, LWY_RT_SCOPE_ID, LWY_RT_TICKET_ID,
    LWY_RT_RESOURCE_ID, LWY_RT_GROUP_ID } lwy_runtime_id_kind;
typedef struct { uint64_t owner, slot, generation; uint32_t kind; } lwy_runtime_id;
typedef enum {
    LWY_RT_OK, LWY_RT_INVALID, LWY_RT_STALE, LWY_RT_CAPACITY,
    LWY_RT_BUDGET, LWY_RT_BUSY, LWY_RT_TYPE, LWY_RT_REENTRY,
    LWY_RT_ALLOCATION, LWY_RT_DUPLICATE
} lwy_runtime_status;
typedef enum {
    LWY_RT_SUCCESS, LWY_RT_FAILURE, LWY_RT_CANCELLED, LWY_RT_DENIED,
    LWY_RT_DEADLINE, LWY_RT_UNAVAILABLE, LWY_RT_FAULT
} lwy_runtime_terminal;
typedef enum {
    LWY_RT_NO_FAULT, LWY_RT_BUDGET_EXCEEDED, LWY_RT_STACK_LIMIT, LWY_RT_ADAPTER_CONTRACT,
    LWY_RT_INVALID_FOREIGN_VALUE, LWY_RT_CLEANUP_FAILED,
    LWY_RT_SHUTDOWN_INCOMPLETE
} lwy_runtime_fault;
/* Success/failure own one ordinary Value; other tags own none. */
typedef struct {
    lwy_runtime_terminal terminal;
    lwy_runtime_fault fault;
    lwy_value value;
    lwy_runtime_id resource; /* Owned success guard, mutually exclusive with Value. */
} lwy_runtime_outcome;
typedef struct {
    uint64_t declaration, signature, effects;
    lwy_value_type input, success, error;
} lwy_runtime_signature;
typedef struct {
    lwy_runtime *runtime;
    lwy_runtime_id task;
    void *storage;
    lwy_value snapshot; /* Borrowed immutable snapshot. */
    const lwy_runtime_outcome *event; /* Borrowed for this callback only. */
    lwy_runtime_id group; /* Nonzero on a queued async-group resume. */
} lwy_runtime_frame;
typedef void (*lwy_runtime_resume)(lwy_runtime_frame *);
typedef struct {
    lwy_runtime_signature signature;
    lwy_runtime_resume entry, resume;
    size_t frame_bytes;
    uint64_t owned_result_kind; /* Zero means ordinary Value-only success. */
} lwy_runtime_code;
typedef struct {
    size_t tasks, scopes, tickets, resources, queue, operations;
    size_t frame_bytes, native_bytes;
    uint64_t fuel, call_depth;
    size_t group_items; /* Retained group inputs/results, ordinary_items units. */
    size_t cleanup_items; /* History plus one reserved future close per resource. */
} lwy_runtime_limits;
typedef enum {
    LWY_RT_NOT_DISPATCHED, LWY_RT_DISPATCHED, LWY_RT_ACKNOWLEDGED,
    LWY_RT_UNKNOWN
} lwy_runtime_operation_phase;
typedef struct {
    uint64_t ordinal, operation, binding;
    lwy_runtime_id task;
    lwy_runtime_operation_phase phase;
    lwy_runtime_terminal terminal;
} lwy_runtime_operation_receipt;
typedef struct {
    uint64_t ordinal, kind;
    lwy_runtime_fault cause;
    uint32_t code;
} lwy_runtime_cleanup_failure;
typedef struct {
    const lwy_runtime_operation_receipt *operations;
    size_t operation_count;
    const lwy_runtime_cleanup_failure *cleanup;
    size_t cleanup_count, retained_native_items, retained_native_bytes;
    bool shutdown_complete;
    size_t reserved_native_bytes, retained_runtime_bytes;
} lwy_runtime_scope_report;
typedef enum { LWY_RT_SOURCE_RESULT, LWY_RT_SOURCE_OUTCOME, LWY_RT_PRIMARY_FAULT } lwy_runtime_primary_kind;
typedef struct {
    lwy_runtime_primary_kind kind;
    lwy_runtime_outcome primary; /* Borrowed until release_completion. */
    lwy_runtime_fault overall_fault;
    lwy_runtime_scope_report report;
} lwy_runtime_completion;
typedef struct {
    uint32_t abi_revision;
    uint64_t owner;
    lwy_value_context *values;
    lwy_value_allocator allocator;
    lwy_runtime_limits limits;
    const lwy_runtime_code *code;
    size_t code_count;
} lwy_runtime_config;
/* All APIs, including mailbox ingress and Value ownership, require external
 * serialization on ONE host queue. Workers must marshal there. No thread-safe
 * ordinary counters are implied. Trusted code/port tables live until close.
 * No exception/longjmp may cross this ABI. */
lwy_runtime_status lwy_runtime_create_root(const lwy_runtime_config *,
    lwy_runtime **, lwy_runtime_id *root);
lwy_runtime_status lwy_runtime_scope_open(lwy_runtime *, lwy_runtime_id parent,
    lwy_runtime_id *scope);
lwy_runtime_status lwy_runtime_scope_close(lwy_runtime *, lwy_runtime_id, bool forced);
lwy_runtime_status lwy_runtime_invoke_entry(lwy_runtime *, lwy_runtime_id scope,
    uint64_t declaration, lwy_value snapshot, lwy_runtime_id *task);
lwy_runtime_status lwy_runtime_spawn_child(lwy_runtime *, lwy_runtime_id scope,
    uint64_t declaration, lwy_value snapshot, lwy_runtime_id *task);
lwy_runtime_status lwy_runtime_work(lwy_runtime *, lwy_runtime_id task, uint64_t work);
lwy_runtime_status lwy_runtime_call_enter(lwy_runtime *, lwy_runtime_id task);
lwy_runtime_status lwy_runtime_call_leave(lwy_runtime *, lwy_runtime_id task);
lwy_runtime_status lwy_runtime_yield(lwy_runtime *, lwy_runtime_id task);
lwy_runtime_status lwy_runtime_finish(lwy_runtime *, lwy_runtime_id task,
    lwy_runtime_outcome *owned);
lwy_runtime_status lwy_runtime_request_cancel(lwy_runtime *, lwy_runtime_id task,
    lwy_runtime_terminal cause);
/* BUSY preserves token/output; success consumes exactly once. */
/* Compiled suspension: consumes a direct child's token, then queues exactly one
 * resume with its Outcome after terminal cleanup. The callback returns at once. */
lwy_runtime_status lwy_runtime_await(lwy_runtime *, lwy_runtime_id parent,
    lwy_runtime_id *child);
lwy_runtime_status lwy_runtime_join(lwy_runtime *, lwy_runtime_id *task,
    lwy_runtime_outcome *owned);
lwy_runtime_status lwy_runtime_dispatch(lwy_runtime *, size_t steps, size_t *ran);
lwy_runtime_status lwy_runtime_read_completion(lwy_runtime *, lwy_runtime_id,
    lwy_runtime_completion *);
lwy_runtime_status lwy_runtime_release_completion(lwy_runtime *, lwy_runtime_id *);
/* Idempotent barrier. BUSY retains native-owned storage; OK retains this arena
 * so the returned report remains readable. Destroy is the explicit final drop. */
lwy_runtime_status lwy_runtime_close(lwy_runtime **, lwy_runtime_scope_report *);
lwy_runtime_status lwy_runtime_destroy(lwy_runtime **);
void lwy_runtime_outcome_release(lwy_runtime *, lwy_runtime_outcome *);
lwy_runtime_mailbox *lwy_runtime_ingress(lwy_runtime *);
#ifdef __cplusplus
}
#endif
#endif
