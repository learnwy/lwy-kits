#ifndef LWY_APP_VALUE_H
#define LWY_APP_VALUE_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

#define LWY_VALUE_ABI_REVISION 1u
/* All APIs are confined to one externally serialized context. Native pointers,
 * callbacks and allocator functions are trusted, correctly aligned C objects.
 * Handles are checked even after release; arbitrary pointers are not accepted. */
typedef struct lwy_value_context lwy_value_context;
typedef struct { uint64_t owner, slot, generation; } lwy_value;
typedef struct { uint64_t id, revision; } lwy_value_type;
typedef enum {
    LWY_VALUE_OK, LWY_VALUE_INVALID, LWY_VALUE_STALE, LWY_VALUE_TYPE,
    LWY_VALUE_REVISION, LWY_VALUE_CAPACITY, LWY_VALUE_RETAIN_OVERFLOW,
    LWY_VALUE_ALLOCATION, LWY_VALUE_DUPLICATE, LWY_VALUE_NOT_EQUATABLE,
    LWY_VALUE_BUDGET, LWY_VALUE_BUSY, LWY_VALUE_BOUNDS
} lwy_value_status;
typedef struct { lwy_value_status status; lwy_value value; } lwy_value_result;
typedef struct { lwy_value_status status; bool equal; } lwy_value_equality;
typedef enum {
    LWY_VALUE_UNIT, LWY_VALUE_BOOL, LWY_VALUE_LEAF, LWY_VALUE_LIST,
    LWY_VALUE_ARRAY, LWY_VALUE_TUPLE, LWY_VALUE_RECORD, LWY_VALUE_VARIANT,
    LWY_VALUE_MAP, LWY_VALUE_SET, LWY_VALUE_FUNCTION
} lwy_value_kind;
typedef void *(*lwy_value_allocate)(void *state, size_t bytes);
typedef void (*lwy_value_deallocate)(void *state, void *memory, size_t bytes);
typedef struct {
    void *state;
    lwy_value_allocate allocate;
    lwy_value_deallocate deallocate;
} lwy_value_allocator;
typedef struct {
    uint32_t abi_revision;
    uint64_t owner; /* Host-issued nonzero identity; never reuse across contexts. */
    size_t max_bytes, max_nodes, max_items, max_types;
    uint64_t max_retains, equality_steps;
    lwy_value_allocator allocator;
} lwy_value_config;
/* Leaf ports are consumer-owned pure contracts. Payloads are immutable copied
 * bytes with no pointers, handles, affine ownership or hidden finalizers. The
 * adapter defines representation/validation/Eq, including its semantic revision.
 * There is deliberately no default byte-equality implementation for numbers/text.
 * Callbacks cannot reenter the context; they debit *work before each step and
 * return BUDGET before exhaustion. They cannot reset or increase the counter. */
typedef struct {
    uint64_t contract_revision;
    lwy_value_status (*validate)(const void *bytes, size_t size, uint64_t *work);
    lwy_value_status (*equal)(const void *left, size_t left_size,
                             const void *right, size_t right_size,
                             uint64_t *work, bool *equal);
} lwy_value_leaf_port;
/* Register closed generated schemas in one batch (productive recursion allowed).
 * Admission rejects required cycles without a finite constructor, atomically.
 * Empty collections, zero arrays and code values supply finite bases. Productivity
 * is separate from Eq eligibility; all references still must resolve exactly.
 * Members: List/Array/Set one; Map key,value; Tuple/Record ordered fields;
 * Variant one per tag (id=revision=0 means no payload); Function args then result.
 * Unit/Bool/Leaf have no members. Array length is exact, including zero.
 * Functions have no Eq. No Resource/Task/Stream/State/Grant kind exists here. */
typedef struct {
    lwy_value_type type;
    lwy_value_kind kind;
    const lwy_value_type *members;
    size_t member_count, array_length;
    lwy_value_leaf_port leaf;
} lwy_value_schema;

typedef struct {
    lwy_value_status status;
    lwy_value_context *context;
} lwy_value_context_result;
lwy_value_context_result lwy_value_context_open(const lwy_value_config *config);
/* BUSY preserves the context while any value/group owner remains. */
lwy_value_status lwy_value_context_close(lwy_value_context **context);
lwy_value_status lwy_value_types_add(lwy_value_context *context,
                                   const lwy_value_schema *schemas, size_t count);
lwy_value_status lwy_value_check(lwy_value_context *context, lwy_value value,
                               lwy_value_type expected);
lwy_value_result lwy_value_retain(lwy_value_context *context, lwy_value value);
lwy_value_status lwy_value_release(lwy_value_context *context, lwy_value *value);
/* Move rejects self/occupied destination; failures preserve both operands. */
lwy_value_status lwy_value_move(lwy_value_context *context, lwy_value *source,
                              lwy_value *destination);
lwy_value_result lwy_value_unit(lwy_value_context *context, lwy_value_type type);
lwy_value_result lwy_value_bool(lwy_value_context *context, lwy_value_type type, bool value);
lwy_value_result lwy_value_leaf(lwy_value_context *context, lwy_value_type type,
                              const void *bytes, size_t size);
/* Borrows all inputs; on failure no output is published and aliases are intact.
 * For Variant, tag selects a no-payload or single-payload case. Otherwise tag=0.
 * Map/Set use collections.h constructors so duplicate policy cannot be bypassed. */
lwy_value_result lwy_value_construct(lwy_value_context *context, lwy_value_type type,
                                   uint64_t tag, const lwy_value *children, size_t count);
/* count is the number of owned edges (2 per Map entry). Function's internal
 * group edge is not a source capture; use the group APIs for captures. */
lwy_value_status lwy_value_inspect(lwy_value_context *context, lwy_value value,
                                 lwy_value_type expected, uint64_t *tag, size_t *count);
lwy_value_result lwy_value_child(lwy_value_context *context, lwy_value value,
                               lwy_value_type expected, size_t index);
/* Borrowed payload is valid while the caller retains value; never mutable. */
lwy_value_status lwy_value_leaf_view(lwy_value_context *context, lwy_value value,
                                   lwy_value_type expected, const void **bytes, size_t *size);
lwy_value_equality lwy_value_equal(lwy_value_context *context, lwy_value left, lwy_value right);

/* Group entry code is non-owning. Capture handles are copied snapshots, not slot
 * pointers. invoke receives a borrowed group locator for recursive member calls.
 * A callback returns one owned result (or an error with an empty result).
 * Functions are typed native callbacks, not interpreted application bytecode. */
typedef struct { lwy_value value; } lwy_value_group;
typedef lwy_value_result (*lwy_value_invoke)(lwy_value_context *, lwy_value_group,
                                          const lwy_value *, size_t);
typedef struct { lwy_value_type function_type; lwy_value_invoke invoke; } lwy_value_code;
typedef struct { lwy_value_status status; lwy_value_group group; } lwy_value_group_result;
lwy_value_group_result lwy_value_group_create(lwy_value_context *context,
    const lwy_value *captures, size_t count, const lwy_value_code *code, size_t entries);
lwy_value_status lwy_value_group_release(lwy_value_context *context, lwy_value_group *group);
lwy_value_result lwy_value_group_capture(lwy_value_context *context,
                                       lwy_value_group group, size_t index);
lwy_value_result lwy_value_group_member(lwy_value_context *context,
                                      lwy_value_group group, size_t entry);
lwy_value_result lwy_value_call(lwy_value_context *context, lwy_value function,
                               lwy_value_type expected, const lwy_value *arguments, size_t count);
#ifdef __cplusplus
}
#endif
#endif
