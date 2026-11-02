#ifndef LWY_APP_RUNTIME_HOST_H
#define LWY_APP_RUNTIME_HOST_H
#include <lwy-app/runtime.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct {
    uint64_t operation, binding, declaration_revision, signature, effects;
    lwy_value_type input, success, error;
    bool mutating;
    size_t retained_bytes;
    uint64_t resource_kind; /* Nonzero requires the guarded factory port. */
} lwy_runtime_operation;
typedef struct {
    void *state;
    bool (*authorize)(void *, const lwy_runtime_operation *, lwy_runtime_id scope);
    /* Input borrowed; non-OK guarantees no registration or external action. */
    lwy_runtime_status (*start)(void *, lwy_runtime_mailbox *, lwy_runtime_id,
        const lwy_runtime_operation *, lwy_value input);
    void (*cancel)(void *, lwy_runtime_mailbox *, lwy_runtime_id);
} lwy_runtime_host;
typedef struct {
    lwy_runtime_operation declaration, binding;
    lwy_runtime_host host;
} lwy_runtime_binding;
/* Register the complete selected binding table before invoking any entry.
 * Registration is atomic; duplicate/unknown identity cannot select code later. */
lwy_runtime_status lwy_runtime_bindings_add(lwy_runtime *, const lwy_runtime_binding *, size_t);
lwy_runtime_status lwy_runtime_host_call(lwy_runtime *, lwy_runtime_id task,
    const lwy_runtime_operation *declaration, const lwy_runtime_operation *binding,
    const lwy_runtime_host *, lwy_value input, lwy_runtime_id *ticket);
/* Consumes payload on every path. First terminal wins; delivery generation is
 * rechecked at dequeue. Failed ingress cannot be retried with consumed data. */
lwy_runtime_status lwy_runtime_complete_ticket(lwy_runtime_mailbox *,
    lwy_runtime_id, lwy_runtime_outcome *owned);
/* An adapter supplies its declared typed error Value for outcome_unknown;
 * effect_known=false retains UNKNOWN independently of native buffer release. */
lwy_runtime_status lwy_runtime_complete_operation(lwy_runtime_mailbox *,
    lwy_runtime_id, lwy_runtime_outcome *owned, bool effect_known);
/* Final native barrier relinquishes callback rights. Idempotent; cancellation
 * alone is never release authority. False retains mutation uncertainty. */
lwy_runtime_status lwy_runtime_acknowledge(lwy_runtime_mailbox *,
    lwy_runtime_id, bool authoritative);
lwy_runtime_status lwy_runtime_enqueue_event(lwy_runtime_mailbox *,
    lwy_runtime_id, lwy_runtime_outcome *owned);
typedef struct {
    void *state;
    lwy_runtime_status (*arm)(void *, lwy_runtime_mailbox *, lwy_runtime_id, uint64_t nanos);
    void (*disarm)(void *, lwy_runtime_mailbox *, lwy_runtime_id);
    const char *interface_id, *operation_name;
    uint32_t interface_version;
    lwy_runtime_operation operation;
    bool (*authorize)(void *, const lwy_runtime_operation *, lwy_runtime_id scope);
} lwy_runtime_timer;
/* Exact physical port for host.runtime_timer.Timer.wait. Nanoseconds are
 * already range-checked by the compiled Duration conversion, never wall time. */
lwy_runtime_status lwy_runtime_timer_bind(lwy_runtime *, const lwy_runtime_timer *);
lwy_runtime_status lwy_runtime_deadline(lwy_runtime *, lwy_runtime_id task,
    uint64_t nanos, const lwy_runtime_timer *, lwy_runtime_id *timer_ticket);
#ifdef __cplusplus
}
#endif
#endif
