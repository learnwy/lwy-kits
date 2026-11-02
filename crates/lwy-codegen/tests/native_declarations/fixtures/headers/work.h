#ifndef LWY_APP_WORK_H
#define LWY_APP_WORK_H
#ifdef __cplusplus
extern "C" {
#endif
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#define LWY_WORK_ABI_REVISION 1u
#define LWY_WORK_CHARGE_REVISION 1u
#define LWY_WORK_CAP_SHARED UINT64_C(1)
#define LWY_WORK_CAP_PARTIAL UINT64_C(2)
#define LWY_WORK_CAP_LEAF_POLL UINT64_C(4)
#define LWY_WORK_CAP_EXTERNAL UINT64_C(8)
#define LWY_WORK_CAPABILITIES_V1 UINT64_C(15)
typedef uint32_t lwy_work_api_v1;
enum {
    LWY_WORK_API_OK = 0, LWY_WORK_API_INVALID = 1,
    LWY_WORK_API_REVISION = 2, LWY_WORK_API_STALE = 3,
    LWY_WORK_API_BUSY = 4, LWY_WORK_API_REENTRY = 5,
    LWY_WORK_API_CAPACITY = 6, LWY_WORK_API_ALLOCATION = 7,
    LWY_WORK_API_CONTRACT = 8
};
typedef uint32_t lwy_work_stop_v1;
enum {
    LWY_WORK_RUN = 0, LWY_WORK_STOP_BUDGET = 1,
    LWY_WORK_STOP_CANCELLED = 2, LWY_WORK_STOP_ALLOCATION = 3,
    LWY_WORK_STOP_DEPTH = 4, LWY_WORK_STOP_CONTRACT = 5
};
typedef uint32_t lwy_work_owner_v1;
enum {
    LWY_WORK_VALUE = 1, LWY_WORK_LEAF = 2, LWY_WORK_NUMERIC = 3,
    LWY_WORK_TEXT = 4, LWY_WORK_CODEC = 5, LWY_WORK_BRIDGE = 6
};
typedef uint32_t lwy_work_primary_v1;
enum {
    LWY_WORK_PRIMARY_NONE = 0, LWY_WORK_PRIMARY_SUCCESS = 1,
    LWY_WORK_PRIMARY_FAILURE = 2
};
typedef struct {
    void *state;
    void *(*allocate)(void *, size_t);
    void (*deallocate)(void *, void *, size_t);
} lwy_work_allocator_v1;
typedef struct {
    uint32_t struct_bytes, abi_revision;
    uint64_t owner, funded, required_capabilities;
    uint32_t charge_revision, max_scopes, max_depth, reserved;
    lwy_work_allocator_v1 allocator;
    bool (*cancelled)(void *);
    void *cancel_state;
} lwy_work_config_v1;
typedef struct lwy_work_v1 lwy_work_v1;
typedef struct { lwy_work_v1 *work; uint64_t serial; } lwy_work_scope_v1;
typedef struct { lwy_work_v1 *work; uint64_t serial; } lwy_work_external_v1;
typedef struct {
    uint64_t total, value, leaf, numeric, text, codec, bridge;
} lwy_work_usage_v1;
typedef struct {
    lwy_work_api_v1 api;
    lwy_work_stop_v1 stop;
    bool cancellation_observed, complete;
    uint32_t peak_depth;
    uint64_t owner, scope, funded, held;
    lwy_work_usage_v1 used;
} lwy_work_report_v1;
typedef struct {
    uint32_t struct_bytes, abi_revision, charge_revision, reserved;
    uint64_t capabilities;
} lwy_work_identity_v1;
lwy_work_identity_v1 lwy_work_identity_read_v1(void);
lwy_work_report_v1 lwy_work_open_v1(const lwy_work_config_v1 *,
    lwy_work_scope_v1 *empty_root);
lwy_work_report_v1 lwy_work_scope_begin_v1(lwy_work_scope_v1 parent,
    uint64_t cap, lwy_work_scope_v1 *empty_child);
lwy_work_report_v1 lwy_work_scope_end_v1(lwy_work_scope_v1 *child);
lwy_work_report_v1 lwy_work_read_v1(lwy_work_scope_v1);
lwy_work_report_v1 lwy_work_poll_v1(lwy_work_scope_v1);
lwy_work_report_v1 lwy_work_take_v1(lwy_work_scope_v1,
    lwy_work_owner_v1, uint64_t units);
lwy_work_report_v1 lwy_work_stop_set_v1(lwy_work_scope_v1, lwy_work_stop_v1);
lwy_work_report_v1 lwy_work_depth_set_v1(lwy_work_scope_v1, uint32_t local_depth);
lwy_work_report_v1 lwy_work_external_begin_v1(lwy_work_scope_v1,
    lwy_work_owner_v1, uint64_t cap, lwy_work_external_v1 *empty);
lwy_work_report_v1 lwy_work_external_end_v1(lwy_work_external_v1 *,
    uint64_t actual);
lwy_work_report_v1 lwy_work_close_v1(lwy_work_scope_v1 *root);
#ifdef __cplusplus
}
#endif
#endif
