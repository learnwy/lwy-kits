#ifndef LWY_APP_RUNTIME_CALL_TYPES_H
#define LWY_APP_RUNTIME_CALL_TYPES_H
#include <lwy-app/value-linked.h>
#include <lwy-app/runtime-resource.h>
#include <lwy-app/runtime-async.h>
#define LWY_SOURCE_CALL_ABI_REVISION 4u
#define LWY_RUNTIME_SOURCE_CONFIG_REVISION 5u
#define LWY_CALL_SERVICE_RECORD_ABI_REVISION 3u
#ifdef __cplusplus
extern "C" {
#endif
typedef lwy_value_link_key lwy_call_key;
typedef struct { lwy_runtime_id id; } lwy_call_slot;
typedef struct { lwy_runtime_id id; } lwy_call_pending;
typedef struct { lwy_runtime_id id; } lwy_call_region;
typedef struct { lwy_runtime_id id; } lwy_call_group;
typedef struct { lwy_runtime_id id; } lwy_call_entry;
typedef struct { lwy_runtime_id id; } lwy_call_grant;
typedef struct { lwy_runtime_id id; } lwy_call_borrow;
typedef struct { lwy_runtime_id id; } lwy_call_lease;
typedef struct { lwy_runtime_id id; } lwy_call_service_receipt;
typedef struct { lwy_runtime_id id; } lwy_call_service_storage;
typedef struct { lwy_runtime_id id; } lwy_call_service_control;
typedef struct { lwy_runtime_id id; } lwy_call_storage_release;
typedef struct { lwy_runtime_id id; } lwy_call_fault_payload;
typedef struct { lwy_runtime_id id; } lwy_call_terminal_proof;
typedef struct lwy_call_service_record lwy_call_service_record;
typedef struct {
    lwy_runtime *runtime;
    lwy_runtime_id frame;
    uint64_t activation;
} lwy_call_context;

typedef uint32_t lwy_call_status;
enum {
    LWY_CALL_OK = 0, LWY_CALL_INVALID, LWY_CALL_STALE, LWY_CALL_TYPE,
    LWY_CALL_REVISION, LWY_CALL_BINDING, LWY_CALL_DUPLICATE,
    LWY_CALL_CAPACITY, LWY_CALL_ALLOCATION, LWY_CALL_BUDGET,
    LWY_CALL_CANCELLED, LWY_CALL_DEPTH, LWY_CALL_REENTRY,
    LWY_CALL_BUSY, LWY_CALL_DENIED, LWY_CALL_REPLAY, LWY_CALL_CONFLICT,
    LWY_CALL_NOT_FOUND, LWY_CALL_FOREIGN
};
enum {
    LWY_CALL_VALUE = 1, LWY_CALL_RESOURCE, LWY_CALL_STREAM,
    LWY_CALL_TASK, LWY_CALL_OPTION, LWY_CALL_RESULT, LWY_CALL_OUTCOME,
    LWY_CALL_NEVER
};
enum { LWY_CALL_BY_VALUE = 1, LWY_CALL_OWN, LWY_CALL_BORROW };
enum { LWY_CALL_SYNC = 1, LWY_CALL_ASYNC };
enum { LWY_CALL_DO_SYNC = 1, LWY_CALL_DO_AWAIT, LWY_CALL_DO_SPAWN };
enum { LWY_CALL_EVENT_ENTRY = 1, LWY_CALL_EVENT_RESULT,
       LWY_CALL_EVENT_YIELD, LWY_CALL_EVENT_REGION, LWY_CALL_EVENT_GROUP,
       LWY_CALL_EVENT_CLOSE };
typedef uint32_t lwy_call_fault_kind;
enum {
    LWY_CALL_NO_FAULT = 0, LWY_CALL_FAULT_BUDGET, LWY_CALL_FAULT_DEPTH,
    LWY_CALL_FAULT_ALLOCATION, LWY_CALL_FAULT_ADAPTER,
    LWY_CALL_FAULT_FOREIGN, LWY_CALL_FAULT_ASSERTION, LWY_CALL_FAULT_EXPLICIT,
    LWY_CALL_FAULT_COMPARATOR, LWY_CALL_FAULT_CLEANUP,
    LWY_CALL_FAULT_SHUTDOWN, LWY_CALL_FAULT_NATIVE_EXCEPTION,
    LWY_CALL_FAULT_SERVICE
};
enum { LWY_CALL_PRIMARY_CALL = 1, LWY_CALL_PRIMARY_SERVICE };
enum {
    LWY_CALL_OVERALL_SUCCESS = 0, LWY_CALL_OVERALL_DOMAIN_FAILURE,
    LWY_CALL_OVERALL_CANCELLED, LWY_CALL_OVERALL_DENIED,
    LWY_CALL_OVERALL_DEADLINE, LWY_CALL_OVERALL_UNAVAILABLE,
    LWY_CALL_OVERALL_FAULT, LWY_CALL_OVERALL_CLEANUP_FAILED,
    LWY_CALL_OVERALL_SHUTDOWN_INCOMPLETE, LWY_CALL_OVERALL_PROTOCOL_FAILURE
};
enum { LWY_CALL_EMPTY = 0, LWY_CALL_BUILDING, LWY_CALL_READY,
       LWY_CALL_MOVED, LWY_CALL_LOANED, LWY_CALL_RETIRING };
enum { LWY_CALL_NONE = 0, LWY_CALL_SOME = 1 };
enum { LWY_CALL_OK_CASE = 0, LWY_CALL_ERR_CASE = 1 };
/* Outcome tags use LWY_RT_SUCCESS through LWY_RT_UNAVAILABLE, never FAULT. */

typedef struct {
    lwy_call_key type;
    uint32_t kind, reserved;
    lwy_value_type value_type; /* VALUE only. */
    lwy_call_key success, error; /* Envelope/Task; Stream element/error. */
    lwy_call_key resource_kind; /* RESOURCE only; Stream kind is guard metadata. */
} lwy_call_shape;
typedef struct { lwy_call_key type; uint32_t ownership, reserved; } lwy_call_parameter;
typedef struct {
    lwy_call_key key;
    const char *interface_id;
    uint32_t interface_version;
    const char *operation_name;
    uint64_t declaration_revision;
} lwy_call_operation_ref;
typedef struct {
    lwy_call_key key;
    const lwy_call_key *operations; /* Canonical sorted, duplicate-free keys. */
    size_t count;
} lwy_call_effect_set;
typedef struct {
    lwy_call_key key;
    lwy_value_type value_type; /* Linked Fn/AsyncFn ordinary type. */
    uint32_t mode, result_ownership;
    const lwy_call_parameter *parameters;
    size_t parameter_count;
    lwy_call_key result, effects;
    /* ASYNC only: exact Result<T,E>, Outcome<T,E>, Task<T,E> shapes. */
    lwy_call_key awaited, task;
} lwy_call_signature;
typedef struct {
    lwy_call_key key, code, source_revision;
    uint64_t byte_start, byte_end;
} lwy_call_origin;
typedef struct {
    lwy_call_fault_kind kind;
    uint32_t runtime_code; /* Fixed Runtime code; zero for source String faults. */
    lwy_call_key origin;
    lwy_value source_code; /* Borrowed exact String, or zero for Runtime faults. */
} lwy_call_fault_view;
typedef struct {
    uint32_t kind, reserved;
    lwy_call_slot result; /* Borrowed locator; payload owned by destination. */
    lwy_call_group group;
    uint32_t close_code; /* CLOSE only: zero success, registered nonzero failure. */
    lwy_call_terminal_proof terminal_proof; /* Restricted intrinsic event only. */
} lwy_call_event;
typedef struct {
    lwy_runtime_id task;
    lwy_call_region region;
    lwy_call_key implementation_signature, view_signature;
    lwy_call_key call_origin; /* Validated source call site; zero for host entry. */
    void *storage;
    size_t storage_bytes;
    const lwy_call_slot *parameters;
    size_t parameter_count;
    lwy_call_event event;
} lwy_call_frame_view;
typedef void (*lwy_call_resume)(lwy_call_context);
typedef struct {
    lwy_call_key code, signature;
    lwy_call_resume entry, resume; /* Exactly this C function type. */
    const lwy_value_type *captures;
    size_t capture_count, storage_bytes, storage_alignment;
    const lwy_call_key *locals; /* Fixed managed slot plan, not raw owners. */
    size_t local_count;
    lwy_call_key frame_layout, charge_schedule;
    uint32_t intrinsic, reserved;
} lwy_call_code;
enum { LWY_CALL_INTRINSIC_NONE = 0, LWY_CALL_INTRINSIC_STREAM_NEXT,
       LWY_CALL_INTRINSIC_DEADLINE };
typedef struct {
    lwy_call_key phase, failure_code;
    uint64_t report_kind; /* Registered stable ScopeReport identity, not data. */
} lwy_call_service_cleanup_phase;
typedef struct {
    lwy_call_key key;
    const void *object; /* Exact consumer-defined typed service object. */
    size_t object_bytes;
    /* Pure validation at composition, no source callback or external action. */
    lwy_call_status (*validate)(const void *, size_t,
        lwy_call_key root_fuel_counter, lwy_call_key charge_schedule);
    /* Idempotent, no allocation/fuel required; only mailbox reconciliation. */
    void (*cancel_lease)(const void *, lwy_runtime_mailbox *, lwy_call_lease);
    lwy_call_key receipt_contract;
    size_t max_report_bytes, max_private_bytes;
    size_t max_live_controls; /* Includes mandatory cancel/end/close capacity. */
    const lwy_call_service_cleanup_phase *cleanup_phases;
    size_t cleanup_phase_count;
    lwy_call_key evidence_type; /* Optional managed ordinary evidence shape. */
    lwy_call_status (*validate_record)(const void *, const lwy_call_service_record *);
} lwy_call_service;
typedef struct { lwy_call_key counter; uint64_t units; } lwy_call_units;
typedef struct {
    size_t frames, slots, pending_calls, loans, projections, leases, groups, group_items;
    size_t registry_bytes, arena_bytes, cleanup_bytes;
    size_t streams, event_bytes;
    size_t service_receipts, service_storages, service_controls;
    size_t service_report_bytes, service_private_bytes, fault_payloads;
    lwy_call_key root_fuel_counter; /* Sole alias of base.limits.fuel. */
    const lwy_call_units *helper_limits;
    size_t helper_limit_count;
    lwy_call_key charge_schedule, cleanup_policy;
} lwy_call_limits;
typedef struct {
    lwy_call_key key;
    lwy_runtime_disposal disposal; /* Existing physical guard/disposal owner. */
    lwy_call_key close_code; /* Exact compiled async own close intrinsic. */
} lwy_call_resource_kind;
typedef struct {
    const lwy_call_shape *shapes; size_t shape_count;
    const lwy_call_signature *signatures; size_t signature_count;
    const lwy_call_effect_set *effects; size_t effect_count;
    const lwy_call_operation_ref *operations; size_t operation_count;
    const lwy_call_code *code; size_t code_count;
    const lwy_call_resource_kind *resource_kinds; size_t resource_kind_count;
    const lwy_call_origin *origins; size_t origin_count;
    lwy_call_key source_string; /* Trusted edition String shape, exact Value type. */
} lwy_call_registry;
typedef struct {
    void *state;
    /* Pure bounded probe; host owns synchronization of its signal. */
    bool (*cancelled)(void *, lwy_runtime_id task);
} lwy_call_cancel_port;
typedef struct {
    uint32_t abi_revision, struct_bytes;
    lwy_runtime_config base; /* Existing v2 physical config, revision = 2. */
    lwy_call_registry calls;
    lwy_call_limits call_limits;
    const lwy_call_service *services;
    size_t service_count;
    lwy_call_key entry_effects; /* Host-admitted maximum static root view. */
    lwy_call_cancel_port cancellation;
} lwy_runtime_source_config;

lwy_call_status lwy_runtime_create_source_root(const lwy_runtime_source_config *,
    lwy_runtime **empty, lwy_runtime_id *root_scope);
lwy_call_status lwy_call_frame_read(lwy_call_context, lwy_call_frame_view *);
lwy_call_status lwy_call_values(lwy_call_context, lwy_value_context **borrowed);
lwy_call_status lwy_call_origin_read(lwy_runtime *, lwy_call_key,
    lwy_call_origin *); /* Host-only immutable registry view copied out. */
lwy_call_status lwy_call_local(lwy_call_context, size_t, lwy_call_slot *empty);
lwy_call_status lwy_call_function_make(lwy_runtime *, const lwy_value *captures,
    size_t capture_count, const lwy_call_key *code, size_t code_count,
    size_t member, lwy_value *empty);
lwy_call_status lwy_call_function_widen(lwy_runtime *, lwy_value,
    lwy_value_type old_view, lwy_value_type new_view, lwy_value *empty);
lwy_call_status lwy_call_closure_make(lwy_call_context,
    const lwy_value *captures, size_t capture_count, const lwy_call_key *code,
    size_t code_count, size_t member, lwy_value *empty);
lwy_call_status lwy_call_closure_widen(lwy_call_context, lwy_value,
    lwy_value_type old_view, lwy_value_type new_view, lwy_value *empty);
lwy_call_status lwy_call_capture(lwy_call_context, size_t, lwy_value *empty);
lwy_call_status lwy_call_member(lwy_call_context, size_t,
    lwy_value_type expected_view, lwy_value *empty);
lwy_call_status lwy_call_service_read(lwy_call_context, lwy_call_key,
    const void **borrowed, size_t *bytes);
#ifdef __cplusplus
}
#endif
#endif
