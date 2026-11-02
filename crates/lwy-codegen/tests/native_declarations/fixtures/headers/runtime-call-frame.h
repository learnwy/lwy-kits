#ifndef LWY_APP_RUNTIME_CALL_FRAME_H
#define LWY_APP_RUNTIME_CALL_FRAME_H
#include <lwy-app/runtime-call-types.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct {
    lwy_call_key type;
    uint32_t state, tag;
    bool has_payload;
} lwy_call_slot_view;
typedef struct {
    lwy_runtime_primary_kind primary_kind;
    uint32_t primary_origin, overall;
    bool primary_known;
    lwy_runtime_terminal terminal;
    lwy_call_fault_kind fault;
    uint32_t runtime_code;
    lwy_call_fault_payload fault_payload;
    lwy_call_service_receipt primary_service;
    lwy_call_slot result;
    lwy_runtime_scope_report report;
    const lwy_call_service_receipt *services;
    size_t service_count;
    const lwy_call_fault_payload *faults; /* Primary and retained child Faults. */
    size_t fault_count;
} lwy_call_completion_view;

lwy_call_status lwy_call_entry_prepare(lwy_runtime *, lwy_runtime_id root_scope,
    lwy_value function, lwy_value_type expected_view, lwy_call_entry *empty);
lwy_call_status lwy_call_entry_access(lwy_runtime *, lwy_call_entry,
    lwy_call_context *empty);
lwy_call_status lwy_call_entry_start(lwy_call_context);
lwy_call_status lwy_call_entry_completion(lwy_call_context,
    lwy_call_completion_view *);
lwy_call_status lwy_call_entry_cancel(lwy_runtime *, lwy_call_entry,
    lwy_runtime_terminal cause);
lwy_call_status lwy_call_entry_release(lwy_runtime *, lwy_call_entry *);

lwy_call_status lwy_call_prepare(lwy_call_context, lwy_value function,
    lwy_value_type expected_view, lwy_call_key call_origin, uint32_t mode,
    lwy_call_slot destination,
    lwy_call_pending *empty);
lwy_call_status lwy_call_argument(lwy_call_context, lwy_call_pending,
    size_t index, lwy_call_slot *empty);
lwy_call_status lwy_call_entry_argument(lwy_call_context, size_t,
    lwy_call_slot *empty);
lwy_call_status lwy_call_entry_borrow(lwy_call_context, size_t parameter,
    lwy_runtime_resource host_owned);
lwy_call_status lwy_call_host_resource_acquire(lwy_runtime *, lwy_call_key kind,
    void *native, size_t bytes, lwy_runtime_resource *empty);
lwy_call_status lwy_call_submit(lwy_call_context, lwy_call_pending *);
lwy_call_status lwy_call_abort(lwy_call_context, lwy_call_pending *);

lwy_call_status lwy_call_slot_read(lwy_call_context, lwy_call_slot,
    lwy_call_slot_view *);
lwy_call_status lwy_call_slot_put_value(lwy_call_context, lwy_call_slot,
    lwy_value borrowed);
lwy_call_status lwy_call_slot_get_value(lwy_call_context, lwy_call_slot,
    lwy_value *owned_empty);
lwy_call_status lwy_call_slot_take_value(lwy_call_context, lwy_call_slot *,
    lwy_value *owned_empty);
lwy_call_status lwy_call_slot_move(lwy_call_context, lwy_call_slot *source,
    lwy_call_slot destination);
lwy_call_status lwy_call_slot_case(lwy_call_context, lwy_call_slot empty,
    uint32_t tag, lwy_call_slot *payload_empty);
lwy_call_status lwy_call_slot_unwrap(lwy_call_context, lwy_call_slot *source,
    uint32_t *tag, lwy_call_slot *payload_empty);
lwy_call_status lwy_call_slot_drop(lwy_call_context, lwy_call_slot *);
lwy_call_status lwy_call_return(lwy_call_context, lwy_call_slot *source);
lwy_call_status lwy_call_runtime_fault(lwy_call_context, lwy_call_fault_kind,
    uint32_t runtime_code, lwy_call_key origin);
lwy_call_status lwy_call_source_fault(lwy_call_context, lwy_call_fault_kind,
    lwy_call_slot *owned_string, lwy_call_key origin);
lwy_call_status lwy_call_fault_read(lwy_call_context host_completion,
    lwy_call_fault_payload, lwy_call_fault_view *);
lwy_call_status lwy_call_intrinsic_finish(lwy_call_context,
    lwy_call_terminal_proof *, lwy_call_slot *owned_outcome);

lwy_call_status lwy_call_region_open(lwy_call_context, lwy_call_region *empty);
lwy_call_status lwy_call_region_exit(lwy_call_context, lwy_call_region *,
    lwy_call_slot *optional_owned_escape, lwy_call_slot destination);
lwy_call_status lwy_call_resource_import(lwy_call_context,
    lwy_runtime_resource *owned, lwy_call_slot empty);
lwy_call_status lwy_call_resource_export(lwy_call_context,
    lwy_call_slot *source, lwy_runtime_resource *empty);
lwy_call_status lwy_call_borrow_argument(lwy_call_context, lwy_call_pending,
    size_t index, lwy_call_slot owner);
lwy_call_status lwy_call_borrow_project(lwy_call_context, size_t parameter,
    lwy_call_borrow *empty);
lwy_call_status lwy_call_reborrow(lwy_call_context, lwy_call_pending,
    size_t index, lwy_call_borrow);
lwy_call_status lwy_call_task_await(lwy_call_context, lwy_call_slot *task,
    lwy_call_slot destination);
lwy_call_status lwy_call_task_cancel_join(lwy_call_context,
    lwy_call_slot *task, lwy_call_slot destination);
lwy_call_status lwy_call_yield(lwy_call_context);
lwy_call_status lwy_call_close_owned(lwy_call_context, lwy_call_slot *resource);
#ifdef __cplusplus
}
#endif
#endif
