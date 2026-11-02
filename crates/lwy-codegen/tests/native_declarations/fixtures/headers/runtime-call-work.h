#ifndef LWY_APP_RUNTIME_CALL_WORK_H
#define LWY_APP_RUNTIME_CALL_WORK_H
#ifdef __cplusplus
extern "C" {
#endif
#include <lwy-app/runtime-call.h>
#include <lwy-app/value-work.h>
#define LWY_CALL_VALUE_WORK_ABI_REVISION 1u
typedef struct {
    lwy_work_report_v1 work;
    lwy_work_primary_v1 primary;
    lwy_call_status call_status;
    lwy_value_status value_status;
    lwy_value_work_reason_v1 value_reason;
} lwy_call_value_work_status_v1;
lwy_call_status lwy_call_fuel_read_active_v1(lwy_call_context,
    lwy_call_fuel_view *out);
lwy_call_value_work_status_v1 lwy_call_closure_make_work_v1(
    lwy_call_context, lwy_work_scope_v1, const lwy_value *captures,
    size_t capture_count, const lwy_call_key *code, size_t code_count,
    size_t member, lwy_value *empty);
lwy_call_value_work_status_v1 lwy_call_closure_widen_work_v1(
    lwy_call_context, lwy_work_scope_v1, lwy_value,
    lwy_value_type old_view, lwy_value_type new_view, lwy_value *empty);
lwy_call_value_work_status_v1 lwy_call_member_work_v1(
    lwy_call_context, lwy_work_scope_v1, size_t,
    lwy_value_type view, lwy_value *empty);
#ifdef __cplusplus
}
#endif
#endif
