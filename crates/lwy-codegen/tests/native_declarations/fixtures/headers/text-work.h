#ifndef LWY_APP_TEXT_WORK_H
#define LWY_APP_TEXT_WORK_H
#ifdef __cplusplus
extern "C" {
#endif
#include <lwy-app/value-work.h>
#include <lwy-app/regex.h>
#define LWY_TEXT_VALUE_WORK_ABI_REVISION 1u
lwy_value_leaf_work_port_v1 lwy_bytes_leaf_work_port_v1(void);
lwy_value_leaf_work_port_v1 lwy_text_string_leaf_work_port_v1(void);
lwy_value_leaf_work_port_v1 lwy_regex_leaf_work_port_v1(void);
lwy_work_report_v1 lwy_bytes_compare_work_v1(lwy_work_scope_v1,
    lwy_text_view, lwy_text_view, int *out);
lwy_value_work_status_v1 lwy_regex_payload_inspect_work_v1(
    lwy_work_scope_v1, lwy_text_view, lwy_regex_payload_info *out);
typedef struct {
    lwy_work_report_v1 work;
    lwy_work_primary_v1 primary;
    lwy_text_status text_status;
    lwy_value_status value_status;
    lwy_value_work_reason_v1 value_reason;
} lwy_regex_work_status_v1;
lwy_regex_work_status_v1 lwy_regex_value_from_compiled_work_v1(
    lwy_text_env *, lwy_value_context *, lwy_work_scope_v1,
    lwy_value_type, const lwy_regex *, lwy_value *out);
lwy_regex_work_status_v1 lwy_regex_value_compile_work_v1(
    lwy_text_env *, lwy_value_context *, lwy_work_scope_v1,
    lwy_value_type, lwy_text_view, lwy_regex_options,
    lwy_regex_limits, lwy_value *out);
lwy_regex_work_status_v1 lwy_regex_value_open_work_v1(
    lwy_text_env *, lwy_value_context *, lwy_work_scope_v1,
    lwy_value, lwy_value_type, lwy_regex_limits, lwy_regex **empty);
#ifdef __cplusplus
}
#endif
#endif
