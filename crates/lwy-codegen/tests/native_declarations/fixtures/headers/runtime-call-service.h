#ifndef LWY_APP_RUNTIME_CALL_SERVICE_H
#define LWY_APP_RUNTIME_CALL_SERVICE_H
#include <lwy-app/runtime-call-types.h>
#ifdef __cplusplus
extern "C" {
#endif
enum { LWY_CALL_SERVICE_REUSABLE = 1, LWY_CALL_SERVICE_TERMINAL };
enum { LWY_CALL_CLEANUP_NOT_REQUIRED = 0, LWY_CALL_CLEANUP_COMPLETE,
       LWY_CALL_CLEANUP_FAILED, LWY_CALL_CLEANUP_UNKNOWN };
enum { LWY_CALL_EVIDENCE_NONE = 0, LWY_CALL_EVIDENCE_BYTES,
       LWY_CALL_EVIDENCE_VALUE };
enum { LWY_CALL_ACCOUNT_RESERVED = 1, LWY_CALL_ACCOUNT_RECONCILED,
       LWY_CALL_ACCOUNT_UNSTARTED_RELEASED };
enum { LWY_CALL_SERVICE_PUBLISH = 1, LWY_CALL_SERVICE_STOP };
enum { LWY_CALL_PROTOCOL_BEGIN = 1, LWY_CALL_PROTOCOL_OPERATION,
       LWY_CALL_PROTOCOL_END, LWY_CALL_PROTOCOL_CLOSE, LWY_CALL_PROTOCOL_CONTROL };
enum { LWY_CALL_PROTOCOL_FAILED = 1, LWY_CALL_PROTOCOL_UNKNOWN,
       LWY_CALL_PROTOCOL_REJECTED_NO_ACTION };
enum { LWY_CALL_STORAGE_OPEN = 1, LWY_CALL_STORAGE_RETAINED,
       LWY_CALL_STORAGE_CLOSED, LWY_CALL_STORAGE_RELEASE_CLAIMED,
       LWY_CALL_STORAGE_RELEASED };
enum { LWY_CALL_CLOSE_CONFIRMED = 1, LWY_CALL_CLOSE_BUSY,
       LWY_CALL_CLOSE_FAILED, LWY_CALL_CLOSE_UNKNOWN };
enum { LWY_CALL_CLEANUP_SOURCE_SERVICE_PHASE = 1,
       LWY_CALL_CLEANUP_SOURCE_RESOURCE, LWY_CALL_CLEANUP_SOURCE_RUNTIME };

typedef struct {
    lwy_runtime_id root_scope;
    lwy_runtime_cleanup_failure failure; /* Exact ScopeReport row, copied. */
    uint32_t source_kind;
    /* Populated only for SERVICE_PHASE; all zero for RESOURCE/RUNTIME. */
    lwy_call_service_receipt receipt;
    lwy_call_key service, phase, origin;
} lwy_call_cleanup_view;

/* Host-only; root_scope is the exact ID returned by create_source_root. */
lwy_call_status lwy_call_cleanup_read(lwy_runtime *, lwy_runtime_id root_scope,
    uint64_t cleanup_ordinal, lwy_call_cleanup_view *out);

typedef struct {
    bool known;
    lwy_runtime_primary_kind kind;
    lwy_runtime_terminal terminal;
    lwy_call_fault_kind fault;
    uint32_t runtime_code, service_code;
} lwy_call_service_primary;
typedef struct {
    lwy_call_key phase;
    uint32_t outcome, native_code;
} lwy_call_service_cleanup;
struct lwy_call_service_record {
    uint32_t struct_bytes, abi_revision;
    lwy_call_key contract;
    lwy_call_lease lease;
    lwy_call_service_storage storage;
    uint64_t provider_generation, provider_lease;
    bool operation_entered;
    uint32_t disposition, evidence_kind;
    lwy_call_service_primary primary;
    const lwy_call_units *consumed, *peaks;
    size_t consumed_count, peak_count;
    const lwy_call_service_cleanup *cleanup; /* Contract phase order. */
    size_t cleanup_count;
    uint64_t retained_bytes, retained_items; /* Immutable report-time snapshot. */
    const void *report_bytes; size_t report_size; /* Private canonical evidence. */
    const void *private_bytes; size_t private_size; /* Private original result. */
};
typedef struct {
    uint32_t stage, result, api_code;
} lwy_call_service_protocol_event;
typedef struct {
    lwy_call_service_storage storage;
    uint32_t state;
    uint64_t retained_bytes, retained_items; /* Current accounting, not snapshot. */
    size_t pending_controls;
} lwy_call_service_storage_view;
typedef struct {
    lwy_call_key service, origin;
    const lwy_call_service_record *sealed; /* NULL until a valid observation. */
    bool end_confirmed, conflict, source_finished;
    uint32_t accounting;
    const lwy_call_service_protocol_event *protocol;
    size_t protocol_count;
    lwy_call_service_storage_view storage;
} lwy_call_service_receipt_view;
typedef struct {
    uint32_t kind;
    const void *bytes; size_t size;
    lwy_value value; /* Borrowed; zero unless managed ordinary evidence. */
    lwy_call_key type;
} lwy_call_private_evidence_view;

typedef struct {
    lwy_call_key counter;
    uint64_t configured, spent, held, available;
} lwy_call_fuel_view;
/* Host-only copied snapshot, valid through close until root destruction. */
lwy_call_status lwy_call_fuel_read(lwy_runtime *, lwy_call_fuel_view *out);

lwy_call_status lwy_call_service_storage_register(lwy_runtime *, lwy_call_key service,
    uint64_t provider_generation, uint64_t bytes, uint64_t items,
    lwy_call_service_storage *empty);
lwy_call_status lwy_call_service_bind_invocation(lwy_call_context, lwy_call_lease,
    uint64_t provider_generation, uint64_t provider_lease);
lwy_call_status lwy_call_service_evidence_move(lwy_call_context, lwy_call_lease,
    lwy_call_slot *owned_ordinary);
lwy_call_status lwy_call_service_observe(lwy_runtime_mailbox *, lwy_call_key service,
    lwy_call_service_receipt, const lwy_call_service_record *);
lwy_call_status lwy_call_service_end(lwy_runtime_mailbox *, lwy_call_key service,
    lwy_call_service_receipt, const lwy_call_service_record *delivered);
lwy_call_status lwy_call_service_protocol(lwy_runtime_mailbox *, lwy_call_key service,
    lwy_call_service_receipt, const lwy_call_service_protocol_event *);
lwy_call_status lwy_call_service_finish(lwy_call_context, lwy_call_lease *,
    lwy_call_service_receipt, uint32_t *publish_or_stop);
lwy_call_status lwy_call_service_source_evidence(lwy_call_context,
    lwy_call_service_receipt, lwy_call_private_evidence_view *);
/* Host-only views: never implicit logging or source publication. */
lwy_call_status lwy_call_service_receipt_read(lwy_runtime *, lwy_call_service_receipt,
    lwy_call_service_receipt_view *);
lwy_call_status lwy_call_service_evidence_read(lwy_runtime *, lwy_call_service_receipt,
    lwy_call_private_evidence_view *);
lwy_call_status lwy_call_entry_receipts(lwy_runtime *, lwy_call_entry,
    const lwy_call_service_receipt **borrowed, size_t *count);

lwy_call_status lwy_call_service_control_open(lwy_runtime_mailbox *, lwy_call_key service,
    lwy_call_service_storage, lwy_call_service_receipt, uint32_t stage,
    lwy_call_service_control *empty);
lwy_call_status lwy_call_service_control_ack(lwy_runtime_mailbox *, lwy_call_key service,
    lwy_call_service_control *, uint32_t api_code);
lwy_call_status lwy_call_service_storage_close_report(lwy_runtime_mailbox *,
    lwy_call_key service, lwy_call_service_storage, lwy_call_service_control close_call,
    uint32_t result, uint32_t api_code);
lwy_call_status lwy_call_service_storage_release_ready(lwy_runtime *,
    lwy_call_key service, lwy_call_service_storage, lwy_call_storage_release *empty);
lwy_call_status lwy_call_service_storage_released(lwy_runtime_mailbox *,
    lwy_call_key service, lwy_call_storage_release *);
#ifdef __cplusplus
}
#endif
#endif
