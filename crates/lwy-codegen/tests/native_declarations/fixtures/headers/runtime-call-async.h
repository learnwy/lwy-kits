#ifndef LWY_APP_RUNTIME_CALL_ASYNC_H
#define LWY_APP_RUNTIME_CALL_ASYNC_H
#include <lwy-app/runtime-call-types.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct {
    const lwy_call_slot *outcomes; /* Borrowed, input order, ordinary payloads. */
    size_t count, winner;
    bool complete;
    lwy_call_terminal_proof terminal_proof; /* Deadline control terminal only. */
    lwy_call_slot control_outcome; /* Exact outer awaited type; otherwise zero. */
} lwy_call_group_view;
lwy_call_status lwy_call_async_begin(lwy_call_context, lwy_call_region,
    lwy_runtime_async_mode, const lwy_value *functions, size_t count,
    lwy_value_type static_view, size_t positive_limit, lwy_call_group *empty);
lwy_call_status lwy_call_deadline_begin(lwy_call_context, lwy_call_region,
    lwy_value function, lwy_value_type static_view, uint64_t nanos,
    lwy_call_group *empty);
lwy_call_status lwy_call_group_await(lwy_call_context, lwy_call_group);
lwy_call_status lwy_call_group_read(lwy_call_context, lwy_call_group,
    lwy_call_group_view *);
lwy_call_status lwy_call_group_cancel(lwy_call_context, lwy_call_group);
lwy_call_status lwy_call_group_release(lwy_call_context, lwy_call_group *);
#ifdef __cplusplus
}
#endif
#endif
