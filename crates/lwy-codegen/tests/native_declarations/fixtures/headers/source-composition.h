#ifndef LWY_APP_SOURCE_COMPOSITION_H
#define LWY_APP_SOURCE_COMPOSITION_H
#include <lwy-app/runtime-call.h>
#include <lwy-app/value-composition.h>
#ifdef __cplusplus
extern "C" {
#endif
#define LWY_SOURCE_COMPOSITION_REVISION 1u
#define LWY_SOURCE_IMAGE_CONTRACT_REVISION 1u
struct lwy_call_state_slot_binding_v1;
typedef struct {
    uint32_t struct_bytes, composition_revision;
    uint32_t value_abi, linked_abi, runtime_abi;
    uint32_t source_helper, source_config, service_record;
    uint32_t value_composition, value_descriptor, source_state;
} lwy_source_composition_identity_v1;
/* Generated image metadata, not self-authenticating native authority. The host
 * admits full input/key identities and loaded-image collisions. The registry is
 * exactly the bound generated table. A pure image needs no source-state code.
 * Root admission copies registry metadata. Code and typed service objects stay
 * alive until the last root is destroyed. Closing a generated caller-owned
 * bundle never unregisters Value types or unloads callbacks. */
typedef struct {
    uint32_t struct_bytes, abi_revision;
    uint64_t image;
    uint8_t input_digest[32], key_inventory_digest[32];
    const lwy_call_registry *registry;
    const struct lwy_call_state_slot_binding_v1 *state_slot_bindings;
    size_t state_slot_binding_count;
    uint8_t state_slot_binding_digest[32];
} lwy_source_image_contract_v1;
lwy_source_composition_identity_v1 lwy_source_composition_identity_read_v1(void);
#ifdef __cplusplus
}
#endif
#endif
