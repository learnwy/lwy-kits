//! Independent C36 catalogue. This table never comes from the resource being checked.
use super::{ids::*, model::*};
#[derive(Clone, Copy)]
pub(super) struct Ref {
    pub base: CNativeBaseV1,
    pub base_const: bool,
    pub pointers: &'static [CNativePointerCvV1],
}
pub(super) struct Prototype {
    pub result: Ref,
    pub parameters: &'static [Ref],
}
macro_rules! t {
    (void) => { Ref { base:CNativeBaseV1::Void, base_const:false, pointers:&[] } };
    (bool) => { Ref { base:CNativeBaseV1::Bool, base_const:false, pointers:&[] } };
    (size_t) => { Ref { base:CNativeBaseV1::Size, base_const:false, pointers:&[] } };
    (uint32_t) => { Ref { base:CNativeBaseV1::U32, base_const:false, pointers:&[] } };
    (uint64_t) => { Ref { base:CNativeBaseV1::U64, base_const:false, pointers:&[] } };
    (p $id:ident) => { Ref { pointers:&[CNativePointerCvV1::Mutable], ..t!($id) } };
    (c $id:ident) => { Ref { base_const:true, ..t!(p $id) } };
    (pp $id:ident) => { Ref { pointers:&[CNativePointerCvV1::Mutable,CNativePointerCvV1::Mutable], ..t!($id) } };
    ($id:ident) => { Ref { base:CNativeBaseV1::Nominal(NativeTypeId::$id), base_const:false, pointers:&[] } };
}
macro_rules! functions {
    ($($id:ident: $header:ident, ($($r:tt)+) => [$([$($p:tt)+]),*];)+) => {
        ids!(FunctionId { $($id => stringify!($id)),+ });
        impl FunctionId {
            /// Original declaring header.
            pub fn header(self) -> HeaderId { match self { $(Self::$id=>HeaderId::$header),+ } }
            pub(super) fn prototype(self) -> Prototype { match self { $(Self::$id=>Prototype {
                result:t!($($r)+),parameters:&[$(t!($($p)+)),*]
            }),+ } }
        }
    };
}
functions! {
    lwy_source_composition_identity_read_v1:Composition,(lwy_source_composition_identity_v1)=>[];
    lwy_value_composition_types_add_v1:ValueComposition,(lwy_value_status)=>[[p lwy_value_context],[c lwy_value_work_schema_v1],[size_t],[c lwy_value_link_schema],[size_t],[c lwy_value_descriptor_schema_v1],[size_t]];
    lwy_runtime_create_source_root:CallTypes,(lwy_call_status)=>[[c lwy_runtime_source_config],[pp lwy_runtime],[p lwy_runtime_id]];
    lwy_call_frame_read:CallTypes,(lwy_call_status)=>[[lwy_call_context],[p lwy_call_frame_view]];
    lwy_call_values:CallTypes,(lwy_call_status)=>[[lwy_call_context],[pp lwy_value_context]];
    lwy_call_local:CallTypes,(lwy_call_status)=>[[lwy_call_context],[size_t],[p lwy_call_slot]];
    lwy_call_function_make:CallTypes,(lwy_call_status)=>[[p lwy_runtime],[c lwy_value],[size_t],[c lwy_call_key],[size_t],[size_t],[p lwy_value]];
    lwy_call_closure_make:CallTypes,(lwy_call_status)=>[[lwy_call_context],[c lwy_value],[size_t],[c lwy_call_key],[size_t],[size_t],[p lwy_value]];
    lwy_call_capture:CallTypes,(lwy_call_status)=>[[lwy_call_context],[size_t],[p lwy_value]];
    lwy_call_closure_make_work_v1:CallWork,(lwy_call_value_work_status_v1)=>[[lwy_call_context],[lwy_work_scope_v1],[c lwy_value],[size_t],[c lwy_call_key],[size_t],[size_t],[p lwy_value]];
    lwy_call_work:CallNative,(lwy_call_status)=>[[lwy_call_context],[uint64_t]];
    lwy_call_check_cancel:CallNative,(lwy_call_status)=>[[lwy_call_context]];
    lwy_call_entry_prepare:CallFrame,(lwy_call_status)=>[[p lwy_runtime],[lwy_runtime_id],[lwy_value],[lwy_value_type],[p lwy_call_entry]];
    lwy_call_entry_access:CallFrame,(lwy_call_status)=>[[p lwy_runtime],[lwy_call_entry],[p lwy_call_context]];
    lwy_call_entry_start:CallFrame,(lwy_call_status)=>[[lwy_call_context]];
    lwy_call_entry_completion:CallFrame,(lwy_call_status)=>[[lwy_call_context],[p lwy_call_completion_view]];
    lwy_call_entry_cancel:CallFrame,(lwy_call_status)=>[[p lwy_runtime],[lwy_call_entry],[lwy_runtime_terminal]];
    lwy_call_entry_release:CallFrame,(lwy_call_status)=>[[p lwy_runtime],[p lwy_call_entry]];
    lwy_call_prepare:CallFrame,(lwy_call_status)=>[[lwy_call_context],[lwy_value],[lwy_value_type],[lwy_call_key],[uint32_t],[lwy_call_slot],[p lwy_call_pending]];
    lwy_call_argument:CallFrame,(lwy_call_status)=>[[lwy_call_context],[lwy_call_pending],[size_t],[p lwy_call_slot]];
    lwy_call_entry_argument:CallFrame,(lwy_call_status)=>[[lwy_call_context],[size_t],[p lwy_call_slot]];
    lwy_call_submit:CallFrame,(lwy_call_status)=>[[lwy_call_context],[p lwy_call_pending]];
    lwy_call_abort:CallFrame,(lwy_call_status)=>[[lwy_call_context],[p lwy_call_pending]];
    lwy_call_slot_read:CallFrame,(lwy_call_status)=>[[lwy_call_context],[lwy_call_slot],[p lwy_call_slot_view]];
    lwy_call_slot_put_value:CallFrame,(lwy_call_status)=>[[lwy_call_context],[lwy_call_slot],[lwy_value]];
    lwy_call_slot_get_value:CallFrame,(lwy_call_status)=>[[lwy_call_context],[lwy_call_slot],[p lwy_value]];
    lwy_call_slot_take_value:CallFrame,(lwy_call_status)=>[[lwy_call_context],[p lwy_call_slot],[p lwy_value]];
    lwy_call_slot_move:CallFrame,(lwy_call_status)=>[[lwy_call_context],[p lwy_call_slot],[lwy_call_slot]];
    lwy_call_slot_drop:CallFrame,(lwy_call_status)=>[[lwy_call_context],[p lwy_call_slot]];
    lwy_call_return:CallFrame,(lwy_call_status)=>[[lwy_call_context],[p lwy_call_slot]];
    lwy_call_runtime_fault:CallFrame,(lwy_call_status)=>[[lwy_call_context],[lwy_call_fault_kind],[uint32_t],[lwy_call_key]];
    lwy_value_context_open:Value,(lwy_value_context_result)=>[[c lwy_value_config]];
    lwy_value_context_close:Value,(lwy_value_status)=>[[pp lwy_value_context]];
    lwy_value_check:Value,(lwy_value_status)=>[[p lwy_value_context],[lwy_value],[lwy_value_type]];
    lwy_value_release:Value,(lwy_value_status)=>[[p lwy_value_context],[p lwy_value]];
    lwy_value_inspect:Value,(lwy_value_status)=>[[p lwy_value_context],[lwy_value],[lwy_value_type],[p uint64_t],[p size_t]];
    lwy_value_bool_work_v1:ValueWork,(lwy_value_work_result_v1)=>[[p lwy_value_context],[lwy_work_scope_v1],[lwy_value_type],[bool]];
    lwy_value_work_port_read_v1:ValueWork,(lwy_value_status)=>[[p lwy_value_context],[lwy_value_type],[p lwy_value_leaf_work_port_v1]];
    lwy_text_string_leaf_work_port_v1:TextWork,(lwy_value_leaf_work_port_v1)=>[];
    lwy_runtime_dispatch:Runtime,(lwy_runtime_status)=>[[p lwy_runtime],[size_t],[p size_t]];
    lwy_runtime_close:Runtime,(lwy_runtime_status)=>[[pp lwy_runtime],[p lwy_runtime_scope_report]];
    lwy_runtime_destroy:Runtime,(lwy_runtime_status)=>[[pp lwy_runtime]];
    lwy_call_fuel_read:CallService,(lwy_call_status)=>[[p lwy_runtime],[p lwy_call_fuel_view]];
    lwy_call_fuel_read_active_v1:CallWork,(lwy_call_status)=>[[lwy_call_context],[p lwy_call_fuel_view]];
    lwy_work_identity_read_v1:Work,(lwy_work_identity_v1)=>[];
    lwy_work_open_v1:Work,(lwy_work_report_v1)=>[[c lwy_work_config_v1],[p lwy_work_scope_v1]];
    lwy_work_read_v1:Work,(lwy_work_report_v1)=>[[lwy_work_scope_v1]];
    lwy_work_poll_v1:Work,(lwy_work_report_v1)=>[[lwy_work_scope_v1]];
    lwy_work_close_v1:Work,(lwy_work_report_v1)=>[[p lwy_work_scope_v1]];
    lwy_work_source_join_open_v1:WorkJoin,(lwy_work_api_v1)=>[[lwy_work_scope_v1],[c lwy_work_source_join_limits_v1],[pp lwy_work_source_join_v1]];
    lwy_work_source_join_close_v1:WorkJoin,(lwy_work_api_v1)=>[[pp lwy_work_source_join_v1]];
    lwy_work_source_join_revision_v1:WorkJoin,(uint32_t)=>[];
}
impl CallbackId {
    /// Original declaring header.
    pub fn header(self) -> HeaderId {
        match self {
            Self::Resume | Self::Cancelled => HeaderId::CallTypes,
            Self::Allocate | Self::Deallocate | Self::LeafValidate | Self::LeafEqual => {
                HeaderId::Value
            }
            Self::WorkLeafValidate | Self::WorkLeafEqual => HeaderId::ValueWork,
            _ => HeaderId::Work,
        }
    }
    pub(super) fn prototype(self) -> Prototype {
        macro_rules! p { (($($r:tt)+); $([$($a:tt)+]),*) => {
            Prototype {result:t!($($r)+),parameters:&[$(t!($($a)+)),*]}
        }}
        match self {
            Self::Resume => p!((void);[lwy_call_context]),
            Self::Cancelled => p!((bool);[p void],[lwy_runtime_id]),
            Self::Allocate | Self::WorkAllocate => p!((p void);[p void],[size_t]),
            Self::Deallocate | Self::WorkDeallocate => p!((void);[p void],[p void],[size_t]),
            Self::LeafValidate => p!((lwy_value_status);[c void],[size_t],[p uint64_t]),
            Self::LeafEqual => {
                p!((lwy_value_status);[c void],[size_t],[c void],[size_t],[p uint64_t],[p bool])
            }
            Self::WorkLeafValidate => {
                p!((lwy_value_leaf_reply_v1);[lwy_work_scope_v1],[c void],[size_t])
            }
            Self::WorkLeafEqual => {
                p!((lwy_value_leaf_reply_v1);[lwy_work_scope_v1],[c void],[size_t],[c void],[size_t],[p bool])
            }
            Self::WorkCancelled => p!((bool);[p void]),
        }
    }
}
