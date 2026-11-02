//! Finite spellings. Candidate strings never become imports or executable code.
macro_rules! ids {
    ($name:ident { $($id:ident => $text:expr),+ $(,)? }) => {
        #[doc = concat!("Closed ", stringify!($name), " catalogue.")]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        #[allow(non_camel_case_types)]
        pub enum $name { $(#[doc = $text] $id),+ }
        impl $name {
            /// Complete compiled set; wire sets use ASCII spelling order.
            pub const ALL: &'static [Self] = &[$(Self::$id),+];
            /// Trusted public spelling, never copied from input.
            pub fn spelling(self) -> &'static str { match self { $(Self::$id => $text),+ } }
        }
    };
}
pub(super) use ids;
ids!(HeaderId {
    Collections=>"collections.h", Regex=>"regex.h", RuntimeAsync=>"runtime-async.h",
    CallAsync=>"runtime-call-async.h", CallFrame=>"runtime-call-frame.h",
    CallNative=>"runtime-call-native.h", CallService=>"runtime-call-service.h",
    CallTypes=>"runtime-call-types.h", CallWork=>"runtime-call-work.h", Call=>"runtime-call.h",
    RuntimeHost=>"runtime-host.h", RuntimeResource=>"runtime-resource.h", Runtime=>"runtime.h",
    Composition=>"source-composition.h", TextWork=>"text-work.h", Text=>"text.h",
    ValueComposition=>"value-composition.h", Descriptor=>"value-descriptor.h",
    Linked=>"value-linked.h", ValueWork=>"value-work.h", Value=>"value.h",
    WorkJoin=>"work-source-join.h", Work=>"work.h"
});
impl HeaderId {
    /// Include path from a closed compiled mapping.
    pub fn include(self) -> &'static str {
        match self {
            Self::Collections => "lwy-app/collections.h",
            Self::Regex => "lwy-app/regex.h",
            Self::RuntimeAsync => "lwy-app/runtime-async.h",
            Self::CallAsync => "lwy-app/runtime-call-async.h",
            Self::CallFrame => "lwy-app/runtime-call-frame.h",
            Self::CallNative => "lwy-app/runtime-call-native.h",
            Self::CallService => "lwy-app/runtime-call-service.h",
            Self::CallTypes => "lwy-app/runtime-call-types.h",
            Self::CallWork => "lwy-app/runtime-call-work.h",
            Self::Call => "lwy-app/runtime-call.h",
            Self::RuntimeHost => "lwy-app/runtime-host.h",
            Self::RuntimeResource => "lwy-app/runtime-resource.h",
            Self::Runtime => "lwy-app/runtime.h",
            Self::Composition => "lwy-app/source-composition.h",
            Self::TextWork => "lwy-app/text-work.h",
            Self::Text => "lwy-app/text.h",
            Self::ValueComposition => "lwy-app/value-composition.h",
            Self::Descriptor => "lwy-app/value-descriptor.h",
            Self::Linked => "lwy-app/value-linked.h",
            Self::ValueWork => "lwy-app/value-work.h",
            Self::Value => "lwy-app/value.h",
            Self::WorkJoin => "lwy-app/work-source-join.h",
            Self::Work => "lwy-app/work.h",
        }
    }
}
ids!(CSourceHelperApi {
    SourceCallV4=>"SourceCallV4", SourceCompositionV1=>"SourceCompositionV1",
    ValueCompositionV1=>"ValueCompositionV1", ValueDescriptorV1=>"ValueDescriptorV1",
    SourceStateV1=>"SourceStateV1", PlanDescriptorV1=>"PlanDescriptorV1", ViewDescriptorV1=>"ViewDescriptorV1"
});
ids!(CSourceSupportApiV1 {
    CallValueWorkV1=>"CallValueWorkV1", RuntimeV2=>"RuntimeV2", TextValueWorkV1=>"TextValueWorkV1",
    ValueV1=>"ValueV1", ValueWorkV1=>"ValueWorkV1", WorkSourceJoinV1=>"WorkSourceJoinV1", WorkV1=>"WorkV1"
});
ids!(NativeTypeId {
    lwy_value_context=>"lwy_value_context", lwy_value_status=>"lwy_value_status", lwy_value_kind=>"lwy_value_kind",
    lwy_value=>"lwy_value", lwy_value_type=>"lwy_value_type", lwy_value_allocator=>"lwy_value_allocator",
    lwy_value_config=>"lwy_value_config", lwy_value_leaf_port=>"lwy_value_leaf_port",
    lwy_value_schema=>"lwy_value_schema", lwy_value_context_result=>"lwy_value_context_result",
    lwy_value_link_key=>"lwy_value_link_key", lwy_value_link_schema=>"lwy_value_link_schema",
    lwy_runtime=>"lwy_runtime", lwy_runtime_status=>"lwy_runtime_status", lwy_runtime_terminal=>"lwy_runtime_terminal",
    lwy_runtime_id=>"lwy_runtime_id", lwy_runtime_limits=>"lwy_runtime_limits", lwy_runtime_config=>"lwy_runtime_config",
    lwy_runtime_scope_report=>"lwy_runtime_scope_report", lwy_call_key=>"lwy_call_key",
    lwy_call_status=>"lwy_call_status", lwy_call_fault_kind=>"lwy_call_fault_kind",
    lwy_call_context=>"lwy_call_context", lwy_call_slot=>"lwy_call_slot", lwy_call_pending=>"lwy_call_pending",
    lwy_call_entry=>"lwy_call_entry", lwy_call_shape=>"lwy_call_shape", lwy_call_parameter=>"lwy_call_parameter",
    lwy_call_signature=>"lwy_call_signature", lwy_call_effect_set=>"lwy_call_effect_set", lwy_call_origin=>"lwy_call_origin",
    lwy_call_event=>"lwy_call_event", lwy_call_frame_view=>"lwy_call_frame_view", lwy_call_code=>"lwy_call_code",
    lwy_call_limits=>"lwy_call_limits", lwy_call_registry=>"lwy_call_registry", lwy_call_cancel_port=>"lwy_call_cancel_port",
    lwy_runtime_source_config=>"lwy_runtime_source_config", lwy_call_slot_view=>"lwy_call_slot_view",
    lwy_call_completion_view=>"lwy_call_completion_view", lwy_call_fuel_view=>"lwy_call_fuel_view",
    lwy_source_composition_identity_v1=>"lwy_source_composition_identity_v1", lwy_source_image_contract_v1=>"lwy_source_image_contract_v1",
    lwy_value_descriptor_case_v1=>"lwy_value_descriptor_case_v1", lwy_value_descriptor_schema_v1=>"lwy_value_descriptor_schema_v1",
    lwy_value_leaf_reply_v1=>"lwy_value_leaf_reply_v1", lwy_value_leaf_work_port_v1=>"lwy_value_leaf_work_port_v1",
    lwy_value_work_schema_v1=>"lwy_value_work_schema_v1", lwy_value_work_status_v1=>"lwy_value_work_status_v1",
    lwy_value_work_result_v1=>"lwy_value_work_result_v1", lwy_call_value_work_status_v1=>"lwy_call_value_work_status_v1",
    lwy_work_api_v1=>"lwy_work_api_v1", lwy_work_primary_v1=>"lwy_work_primary_v1",
    lwy_work_allocator_v1=>"lwy_work_allocator_v1", lwy_work_config_v1=>"lwy_work_config_v1",
    lwy_work_scope_v1=>"lwy_work_scope_v1", lwy_work_report_v1=>"lwy_work_report_v1", lwy_work_identity_v1=>"lwy_work_identity_v1",
    lwy_work_source_join_v1=>"lwy_work_source_join_v1", lwy_work_source_join_limits_v1=>"lwy_work_source_join_limits_v1"
});
ids!(CallbackId {
    Resume=>"lwy_call_resume", Cancelled=>"lwy_call_cancel_port.cancelled",
    Allocate=>"lwy_value_allocate", Deallocate=>"lwy_value_deallocate",
    LeafValidate=>"lwy_value_leaf_port.validate", LeafEqual=>"lwy_value_leaf_port.equal",
    WorkLeafValidate=>"lwy_value_leaf_work_port_v1.validate", WorkLeafEqual=>"lwy_value_leaf_work_port_v1.equal",
    WorkAllocate=>"lwy_work_allocator_v1.allocate", WorkDeallocate=>"lwy_work_allocator_v1.deallocate",
    WorkCancelled=>"lwy_work_config_v1.cancelled"
});
