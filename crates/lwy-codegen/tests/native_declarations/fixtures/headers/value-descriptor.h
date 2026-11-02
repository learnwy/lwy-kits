#ifndef LWY_APP_VALUE_DESCRIPTOR_H
#define LWY_APP_VALUE_DESCRIPTOR_H
#include <lwy-app/value-work.h>
#ifdef __cplusplus
extern "C" {
#endif
#define LWY_VALUE_DESCRIPTOR_ABI_REVISION 1u
#define LWY_VALUE_DESCRIPTOR_SCHEMA_ABI_REVISION 1u
/* Descriptor Values own only immutable, typed child edges. They have no leaf
 * payload, callbacks, native pointers, Eq/Hash/Ord, StateData or wire schema.
 * These exclusions also apply through ordinary container schemas, even empty. */
typedef struct {
    uint32_t tag;
    const lwy_value_type *children;
    size_t child_count;
} lwy_value_descriptor_case_v1;
typedef struct {
    lwy_value_type type;
    lwy_value_link_key contract;
    const lwy_value_descriptor_case_v1 *cases;
    size_t case_count;
} lwy_value_descriptor_schema_v1;
typedef struct {
    lwy_value_type type;
    lwy_value_link_key contract;
    size_t case_count;
} lwy_value_descriptor_schema_view_v1;
typedef struct {
    uint32_t tag;
    size_t child_count;
} lwy_value_descriptor_case_view_v1;
/* Registered immutable schema, without a descriptor instance. These scalar
 * copies borrow no private storage and confer no Value/source/operation owner.
 * case_index follows registration order, not tag order; child types retain their
 * full revision. Copies are meaningful only with the original live context.
 * Native pointer/alignment/serialization and no-callback-reentry rules apply;
 * writable output must not overlap private context storage.
 * Check order: null/zero shape (INVALID), ID/revision (TYPE/REVISION), descriptor
 * class (TYPE), case bounds, child bounds (BOUNDS). Every failure preserves all
 * output bytes. Success assigns named fields; padding is not a schema identity.
 * Each call uses one bounded registered-type lookup then constant indexing,
 * without allocation, retain/release, Work consumption or callback invocation. */
lwy_value_status lwy_value_descriptor_schema_read_v1(
    lwy_value_context *context, lwy_value_type type,
    lwy_value_descriptor_schema_view_v1 *out);
lwy_value_status lwy_value_descriptor_schema_case_read_v1(
    lwy_value_context *context, lwy_value_type type, size_t case_index,
    lwy_value_descriptor_case_view_v1 *out);
lwy_value_status lwy_value_descriptor_schema_child_type_read_v1(
    lwy_value_context *context, lwy_value_type type, size_t case_index,
    size_t child_index, lwy_value_type *out);
typedef uint32_t lwy_value_type_class_v1;
enum {
    LWY_VALUE_TYPE_CLASS_ORDINARY_V1 = 1,
    LWY_VALUE_TYPE_CLASS_LINKED_V1 = 2,
    LWY_VALUE_TYPE_CLASS_DESCRIPTOR_V1 = 3
};
lwy_value_status lwy_value_type_class_read_v1(lwy_value_context *,
    lwy_value_type, lwy_value_type_class_v1 *out);
lwy_value_work_result_v1 lwy_value_descriptor_make_work_v1(
    lwy_value_context *, lwy_work_scope_v1, lwy_value_type,
    uint32_t tag, const lwy_value *children, size_t count);
lwy_value_status lwy_value_descriptor_read_v1(lwy_value_context *, lwy_value,
    lwy_value_type expected, uint32_t *tag, size_t *child_count);
/* Borrowed copy: no retain; valid only while the caller retains parent.
 * Never release the borrowed handle as an independent owner. Outputs change
 * only on success. Source-owned projections use the Work operation below. */
lwy_value_status lwy_value_descriptor_child_borrow_v1(lwy_value_context *,
    lwy_value parent, lwy_value_type expected, size_t index, lwy_value *out);
lwy_value_work_result_v1 lwy_value_descriptor_child_work_v1(lwy_value_context *,
    lwy_work_scope_v1, lwy_value, lwy_value_type expected, size_t index);
#ifdef __cplusplus
}
#endif
#endif
