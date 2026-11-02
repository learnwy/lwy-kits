#ifndef LWY_APP_WORK_SOURCE_JOIN_H
#define LWY_APP_WORK_SOURCE_JOIN_H
#include <lwy-app/work.h>
#ifdef __cplusplus
extern "C" {
#endif
#define LWY_WORK_SOURCE_JOIN_ABI_REVISION 1u
typedef struct lwy_work_source_join_v1 lwy_work_source_join_v1;
typedef struct {
    uint32_t struct_bytes, abi_revision;
    uint32_t reservations, attachments;
    size_t reservation_bytes, cleanup_bytes;
} lwy_work_source_join_limits_v1;
/* Borrow the actual original root. Ordinary refusal preserves *empty and stop.
 * All calls require external serialization. No caller memory owner is closed. */
lwy_work_api_v1 lwy_work_source_join_open_v1(lwy_work_scope_v1 original_root,
    const lwy_work_source_join_limits_v1 *,lwy_work_source_join_v1 **empty);
lwy_work_api_v1 lwy_work_source_join_close_v1(lwy_work_source_join_v1 **owned);
/* Availability of this implementation, independent of Work1 or Source admission. */
uint32_t lwy_work_source_join_revision_v1(void);
#ifdef __cplusplus
}
#endif
#endif
