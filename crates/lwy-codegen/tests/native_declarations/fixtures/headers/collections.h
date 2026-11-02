#ifndef LWY_APP_COLLECTIONS_H
#define LWY_APP_COLLECTIONS_H
#include <lwy-app/value.h>
#ifdef __cplusplus
extern "C" {
#endif
/* Maps borrow alternating key/value handles. Duplicate semantic keys reject.
 * Sets borrow elements and keep the first equal occurrence. All updates are
 * functional; replacement preserves position and remove/reinsert appends. */
lwy_value_result lwy_value_map(lwy_value_context *, lwy_value_type,
                              const lwy_value *entries, size_t count);
lwy_value_result lwy_value_set(lwy_value_context *, lwy_value_type,
                              const lwy_value *items, size_t count);
typedef struct { lwy_value_status status; bool found; lwy_value value; } lwy_value_lookup;
lwy_value_lookup lwy_value_map_get(lwy_value_context *, lwy_value map,
                                   lwy_value_type expected, lwy_value key);
lwy_value_result lwy_value_map_put(lwy_value_context *, lwy_value map,
    lwy_value_type expected, lwy_value key, lwy_value value);
lwy_value_result lwy_value_map_remove(lwy_value_context *, lwy_value map,
                                     lwy_value_type expected, lwy_value key);
lwy_value_result lwy_value_set_insert(lwy_value_context *, lwy_value set,
                                     lwy_value_type expected, lwy_value item);
lwy_value_result lwy_value_set_remove(lwy_value_context *, lwy_value set,
                                     lwy_value_type expected, lwy_value item);
/* Projection is an owned List with caller-supplied exact List schema. Entries
 * uses a List of caller-supplied two-field Tuple schema. */
typedef enum { LWY_VALUE_KEYS, LWY_VALUE_VALUES, LWY_VALUE_ENTRIES } lwy_value_projection;
lwy_value_result lwy_value_map_project(lwy_value_context *, lwy_value map,
    lwy_value_type expected, lwy_value_projection projection,
    lwy_value_type list_type, lwy_value_type tuple_type);
lwy_value_result lwy_value_set_values(lwy_value_context *, lwy_value set,
                                    lwy_value_type expected, lwy_value_type list_type);
#ifdef __cplusplus
}
#endif
#endif
