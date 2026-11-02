//! Exact header/form association, independent of candidate rows.
use super::{ids::*, model::CNativeTypeFormV1 as F};
impl NativeTypeId {
    pub(super) fn definition(self) -> (HeaderId, F) {
        use NativeTypeId::*;
        let header = match self {
            lwy_value_context
            | lwy_value_status
            | lwy_value_kind
            | lwy_value
            | lwy_value_type
            | lwy_value_allocator
            | lwy_value_config
            | lwy_value_leaf_port
            | lwy_value_schema
            | lwy_value_context_result => HeaderId::Value,
            lwy_value_link_key | lwy_value_link_schema => HeaderId::Linked,
            lwy_runtime
            | lwy_runtime_status
            | lwy_runtime_terminal
            | lwy_runtime_id
            | lwy_runtime_limits
            | lwy_runtime_config
            | lwy_runtime_scope_report => HeaderId::Runtime,
            lwy_call_slot_view | lwy_call_completion_view => HeaderId::CallFrame,
            lwy_call_fuel_view => HeaderId::CallService,
            lwy_source_composition_identity_v1 | lwy_source_image_contract_v1 => {
                HeaderId::Composition
            }
            lwy_value_descriptor_case_v1 | lwy_value_descriptor_schema_v1 => HeaderId::Descriptor,
            lwy_value_leaf_reply_v1
            | lwy_value_leaf_work_port_v1
            | lwy_value_work_schema_v1
            | lwy_value_work_status_v1
            | lwy_value_work_result_v1 => HeaderId::ValueWork,
            lwy_call_value_work_status_v1 => HeaderId::CallWork,
            lwy_work_api_v1
            | lwy_work_primary_v1
            | lwy_work_allocator_v1
            | lwy_work_config_v1
            | lwy_work_scope_v1
            | lwy_work_report_v1
            | lwy_work_identity_v1 => HeaderId::Work,
            lwy_work_source_join_v1 | lwy_work_source_join_limits_v1 => HeaderId::WorkJoin,
            _ => HeaderId::CallTypes,
        };
        let form = match self {
            lwy_value_context | lwy_runtime | lwy_work_source_join_v1 => F::Opaque,
            lwy_value_status | lwy_value_kind | lwy_runtime_status | lwy_runtime_terminal => {
                F::Enum
            }
            lwy_call_key
            | lwy_call_status
            | lwy_call_fault_kind
            | lwy_value_leaf_reply_v1
            | lwy_work_api_v1
            | lwy_work_primary_v1 => F::Alias,
            _ => F::Record,
        };
        (header, form)
    }
}
