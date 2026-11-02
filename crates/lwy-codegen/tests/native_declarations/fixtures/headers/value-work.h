#ifndef LWY_APP_VALUE_WORK_H
#define LWY_APP_VALUE_WORK_H
#ifdef __cplusplus
extern "C" {
#endif
#include <lwy-app/work.h>
#include <lwy-app/collections.h>
#include <lwy-app/value-linked.h>
#define LWY_VALUE_WORK_ABI_REVISION 1u
typedef uint32_t lwy_value_work_reason_v1;
enum {
    LWY_VALUE_WORK_NONE = 0, LWY_VALUE_WORK_SIZE = 1,
    LWY_VALUE_WORK_DUPLICATE = 2, LWY_VALUE_WORK_BOUNDS = 3,
    LWY_VALUE_WORK_FOREIGN = 4, LWY_VALUE_WORK_STORAGE = 5,
    LWY_VALUE_WORK_STOPPED = 6
};
typedef uint32_t lwy_value_leaf_reply_v1;
enum {
    LWY_VALUE_LEAF_VALID = 0, LWY_VALUE_LEAF_INVALID = 1,
    LWY_VALUE_LEAF_STOPPED = 2
};
typedef struct {
    uint32_t struct_bytes, abi_revision;
    lwy_value_leaf_port legacy;
    lwy_value_leaf_reply_v1 (*validate)(lwy_work_scope_v1,
        const void *, size_t);
    lwy_value_leaf_reply_v1 (*equal)(lwy_work_scope_v1,
        const void *, size_t, const void *, size_t, bool *);
} lwy_value_leaf_work_port_v1;
typedef struct {
    lwy_value_type type;
    lwy_value_leaf_work_port_v1 port;
} lwy_value_work_binding_v1;
typedef struct {
    lwy_value_schema schema;
    lwy_value_leaf_work_port_v1 port; /* All zero for non-Leaf. */
} lwy_value_work_schema_v1;
typedef struct {
    lwy_work_report_v1 work;
    lwy_work_primary_v1 primary;
    lwy_value_status value_status;
    lwy_value_work_reason_v1 reason;
} lwy_value_work_status_v1;
typedef struct {
    lwy_value_work_status_v1 status;
    lwy_value value;
} lwy_value_work_result_v1;
typedef struct {
    lwy_value_work_status_v1 status;
    bool equal, primary_equal;
} lwy_value_work_equality_v1;
typedef struct {
    lwy_value_work_status_v1 status;
    bool found, primary_found;
    lwy_value value;
} lwy_value_work_lookup_v1;
typedef struct {
    lwy_value_work_status_v1 status;
    lwy_value_group group;
} lwy_value_work_group_result_v1;
typedef struct {
    lwy_value_context *context;
    lwy_work_scope_v1 scope;
    uint64_t serial;
} lwy_value_work_use_v1;
lwy_value_work_status_v1 lwy_value_work_use_begin_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value_work_use_v1 *empty);
lwy_value_work_status_v1 lwy_value_work_use_end_v1(lwy_value_work_use_v1 *);
lwy_value_status lwy_value_types_add_work_v1(lwy_value_context *,
    const lwy_value_work_schema_v1 *, size_t);
lwy_value_status lwy_value_work_bind_v1(lwy_value_context *,
    const lwy_value_work_binding_v1 *, size_t);
lwy_value_status lwy_value_work_port_read_v1(lwy_value_context *,
    lwy_value_type, lwy_value_leaf_work_port_v1 *out);
lwy_value_work_result_v1 lwy_value_unit_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value_type);
lwy_value_work_result_v1 lwy_value_bool_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value_type, bool);
lwy_value_work_result_v1 lwy_value_leaf_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value_type, const void *, size_t);
lwy_value_work_result_v1 lwy_value_construct_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value_type, uint64_t tag,
    const lwy_value *, size_t);
lwy_value_work_equality_v1 lwy_value_equal_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value, lwy_value);
lwy_value_work_result_v1 lwy_value_map_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value_type, const lwy_value *, size_t);
lwy_value_work_result_v1 lwy_value_set_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value_type, const lwy_value *, size_t);
lwy_value_work_lookup_v1 lwy_value_map_get_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value, lwy_value_type, lwy_value);
lwy_value_work_result_v1 lwy_value_map_put_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value, lwy_value_type, lwy_value, lwy_value);
lwy_value_work_result_v1 lwy_value_map_remove_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value, lwy_value_type, lwy_value);
lwy_value_work_result_v1 lwy_value_set_insert_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value, lwy_value_type, lwy_value);
lwy_value_work_result_v1 lwy_value_set_remove_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value, lwy_value_type, lwy_value);
lwy_value_work_result_v1 lwy_value_map_project_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value, lwy_value_type, lwy_value_projection,
    lwy_value_type list_type, lwy_value_type tuple_type);
lwy_value_work_result_v1 lwy_value_set_values_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value, lwy_value_type, lwy_value_type list_type);
lwy_value_work_group_result_v1 lwy_value_group_create_work_v1(lwy_value_context *,
    lwy_work_scope_v1, const lwy_value *, size_t, const lwy_value_code *, size_t);
lwy_value_work_group_result_v1 lwy_value_link_group_create_work_v1(lwy_value_context *,
    lwy_work_scope_v1, const lwy_value *, size_t, const lwy_value_link_entry *, size_t);
lwy_value_work_result_v1 lwy_value_group_member_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value_group, size_t);
lwy_value_work_status_v1 lwy_value_function_open_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value, lwy_value_type, lwy_value_function_view *empty);
lwy_value_work_result_v1 lwy_value_function_widen_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value, lwy_value_type, lwy_value_type);
#ifdef __cplusplus
}
#endif
#endif
