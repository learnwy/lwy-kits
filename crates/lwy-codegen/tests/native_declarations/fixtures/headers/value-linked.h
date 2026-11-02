#ifndef LWY_APP_VALUE_LINKED_H
#define LWY_APP_VALUE_LINKED_H
#include <lwy-app/value.h>

#ifdef __cplusplus
extern "C" {
#endif
#define LWY_VALUE_LINKED_ABI_REVISION 1u

typedef struct { uint64_t image, id, revision; } lwy_value_link_key;
typedef struct {
    lwy_value_type type;
    lwy_value_link_key contract;
    const lwy_value_type *widen_to;
    size_t widen_count;
} lwy_value_link_schema;
typedef struct {
    lwy_value_type declared_type;
    lwy_value_link_key code;
} lwy_value_link_entry;
typedef struct { uint64_t owner, slot, generation; } lwy_value_function_lease;
typedef struct {
    lwy_value_function_lease lease; /* Checked one-shot owner of this projection. */
    lwy_value_group group; /* Borrowed through lease; do not group_release it. */
    size_t member;
    lwy_value_type declared_type, view_type;
    lwy_value_link_key code, contract;
} lwy_value_function_view;

lwy_value_status lwy_value_link_types_add(lwy_value_context *,
    const lwy_value_link_schema *, size_t);
lwy_value_status lwy_value_link_type_read(lwy_value_context *, lwy_value_type,
    const lwy_value_link_schema **borrowed);
lwy_value_status lwy_value_type_schema(lwy_value_context *, lwy_value_type,
    const lwy_value_schema **borrowed);
lwy_value_group_result lwy_value_link_group_create(lwy_value_context *,
    const lwy_value *captures, size_t capture_count,
    const lwy_value_link_entry *, size_t member_count);
lwy_value_status lwy_value_function_open(lwy_value_context *, lwy_value,
    lwy_value_type expected_view, lwy_value_function_view *empty);
lwy_value_status lwy_value_function_view_close(lwy_value_context *,
    lwy_value_function_view *);
lwy_value_result lwy_value_function_widen(lwy_value_context *, lwy_value,
    lwy_value_type expected_old_view, lwy_value_type new_view);
#ifdef __cplusplus
}
#endif
#endif
