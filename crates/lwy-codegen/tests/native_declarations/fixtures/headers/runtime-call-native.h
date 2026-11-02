#ifndef LWY_APP_RUNTIME_CALL_NATIVE_H
#define LWY_APP_RUNTIME_CALL_NATIVE_H
#include <lwy-app/runtime-call-types.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct {
    lwy_runtime_mailbox *mailbox;
    lwy_runtime_id ticket;
    uint64_t activation;
} lwy_call_native_input;
typedef struct {
    void *state;
    bool (*authorize)(void *, const lwy_call_operation_ref *,
        lwy_call_key binding, lwy_runtime_id scope);
    /* Non-OK: no native ownership, completion or external action occurred. */
    lwy_call_status (*start)(void *, lwy_call_native_input);
    void (*cancel)(void *, lwy_runtime_mailbox *, lwy_runtime_id ticket);
} lwy_call_host_port;
typedef struct {
    lwy_call_key operation, binding, signature;
    lwy_call_key outcome; /* Exact CAP Outcome<T,E>, including sync operations. */
    const lwy_runtime_operation *legacy_operation; /* Optional exact bridge. */
    uint64_t declaration_revision, implementation_revision;
    uint32_t mode, native_role;
    bool mutating;
    size_t retained_bytes, acquisition_bytes;
    lwy_call_key resource_kind; /* Zero unless guarded success acquisition. */
    lwy_call_host_port host;
} lwy_call_binding;
enum { LWY_CALL_NATIVE_OPERATION = 1, LWY_CALL_NATIVE_STREAM_NEXT };
typedef struct {
    lwy_call_key resource_kind, element, error, next_binding;
} lwy_call_stream_kind;

lwy_call_status lwy_call_bindings_add(lwy_runtime *, const lwy_call_binding *, size_t);
lwy_call_status lwy_call_stream_kinds_add(lwy_runtime *,
    const lwy_call_stream_kind *, size_t);
lwy_call_status lwy_call_stream_next_begin(lwy_call_context, lwy_call_borrow,
    lwy_call_slot destination);
lwy_call_status lwy_call_grant_project(lwy_call_context, lwy_call_key operation,
    lwy_call_grant *empty);
lwy_call_status lwy_call_operation_prepare(lwy_call_context, lwy_call_grant,
    uint32_t mode, lwy_call_slot destination, lwy_call_pending *empty);
lwy_call_status lwy_call_native_value(lwy_call_native_input, size_t parameter,
    lwy_value *borrowed);
lwy_call_status lwy_call_native_borrow(lwy_call_native_input, size_t parameter,
    lwy_call_key resource_kind, void **native);
lwy_call_status lwy_call_native_move_parameter(lwy_runtime_mailbox *,
    lwy_runtime_id ticket, size_t parameter, lwy_call_slot destination);
lwy_call_status lwy_call_native_result(lwy_runtime_mailbox *, lwy_runtime_id ticket,
    lwy_runtime_terminal success_or_failure, lwy_call_slot *empty);
lwy_call_status lwy_call_native_put_value(lwy_runtime_mailbox *, lwy_runtime_id ticket,
    lwy_call_slot empty, lwy_value *owned);
lwy_call_status lwy_call_native_case(lwy_runtime_mailbox *, lwy_runtime_id ticket,
    lwy_call_slot empty, uint32_t tag, lwy_call_slot *payload_empty);
lwy_call_status lwy_call_native_acquire(lwy_runtime_mailbox *, lwy_runtime_id ticket,
    lwy_call_slot empty, lwy_call_key kind, void *native, size_t bytes);
lwy_call_status lwy_call_native_complete(lwy_runtime_mailbox *, lwy_runtime_id ticket,
    lwy_runtime_terminal, lwy_call_slot *optional_payload, bool effect_known);
/* Existing lwy_runtime_acknowledge/resource_acknowledge are the native barriers. */

lwy_call_status lwy_call_work(lwy_call_context, uint64_t positive_units);
lwy_call_status lwy_call_check_cancel(lwy_call_context);
lwy_call_status lwy_call_lease_reserve(lwy_call_context,
    lwy_call_key service, lwy_call_service_storage, lwy_call_key origin,
    const lwy_call_units *, size_t, lwy_call_lease *empty,
    lwy_call_service_receipt *receipt_empty);
lwy_call_status lwy_call_lease_read(lwy_call_context, lwy_call_lease,
    lwy_call_units *out, size_t capacity, size_t *count);
#ifdef __cplusplus
}
#endif
#endif
