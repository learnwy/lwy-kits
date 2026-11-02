#ifndef LWY_APP_VALUE_COMPOSITION_H
#define LWY_APP_VALUE_COMPOSITION_H
#include <lwy-app/value-descriptor.h>
#ifdef __cplusplus
extern "C" {
#endif
#define LWY_VALUE_COMPOSITION_ABI_REVISION 1u
/* One namespace and one commit for all rows and Work ports. Inputs are borrowed
 * and copied; forward references resolve across the complete batch and existing
 * types. Failure preserves all previous schemas and registers nothing.
 * No type identity is overwritten. Types live until Value-context close. */
lwy_value_status lwy_value_composition_types_add_v1(lwy_value_context *,
    const lwy_value_work_schema_v1 *ordinary, size_t ordinary_count,
    const lwy_value_link_schema *linked, size_t linked_count,
    const lwy_value_descriptor_schema_v1 *descriptors, size_t descriptor_count);
#ifdef __cplusplus
}
#endif
#endif
