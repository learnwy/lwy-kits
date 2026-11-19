//! Exact shape substitution schemas; the 23 cases share one maintained declaration.
use super::super::super::*;
use super::super::wire::*;
use super::{wire_read::Reader, wire_stack::Stack, wire_write::Writer};
use crate::semantic::{graph::*, request::*, target_types::*};
use TargetResourceReadErrorV1 as E;
macro_rules! shapes {
    ($shape:ty, $r:ty, $identity:ty, $field:ty, $case:ty, $call:ty) => {
        wire_enum!($shape;
            Scalar(kind:ScalarKind),Tuple(values:Vec<$r>),Array{element:$r,length:u64},List(value:$r),
            Map{key:$r,value:$r},Set(value:$r),Option(value:$r),Nullable(value:$r),Presence(value:$r),
            Result{ok:$r,error:$r},Outcome{success:$r,error:$r},Range(value:$r),Callable(value:$call),
            Record{identity:$identity,fields:Vec<$field>},Enum{identity:$identity,cases:Vec<EnumCase>},
            Union{identity:$identity,tag:String,cases:Vec<$case>},Newtype{identity:$identity,underlying:$r},
            Task{success:$r,error:$r},Resource(value:RenderSymbolId),Stream{element:$r,error:$r},
            RuntimeToken{kind:RuntimeTokenKind,resource:Option<$r>},Codec{value:$r,profile:CodecProfile},
            LibraryOpaque{identity:$identity,role:OpaqueRole,arguments:Vec<$r>,representation_contract:Revision}
        );
    };
}
shapes!(
    TypeShape,
    TypeId,
    ConcreteTypeIdentity,
    RenderedField,
    UnionCase,
    Callable
);
macro_rules! projected {
    ($r:ty) => {
        wire_record!(ProjectedIdentityV1<$r>; declaration:RenderSymbolId,type_arguments:Vec<$r>,const_arguments:Vec<u64>,argument_order:Vec<NominalArgumentV1>);
        wire_record!(ProjectedFieldV1<$r>; name:String,wire_name:String,ty:$r,optional:bool,visibility:Visibility,origin:OriginId);
        wire_record!(ProjectedUnionCaseV1<$r>; name:String,tag:String,fields:Vec<ProjectedFieldV1<$r>>,constructor_visibility:Visibility);
        wire_record!(ProjectedParameterV1<$r>; ty:$r,ownership:Ownership);
        wire_record!(ProjectedCallableV1<$r>; mode:CallMode,parameters:Vec<ProjectedParameterV1<$r>>,returns:$r,return_ownership:ReturnOwnership,effects:Vec<OperationRef>);
        shapes!(ProjectedTypeShapeV1<$r>,$r,ProjectedIdentityV1<$r>,ProjectedFieldV1<$r>,ProjectedUnionCaseV1<$r>,ProjectedCallableV1<$r>);
    };
}
projected!(TargetTypeRefV1);
projected!(DefinitionIdV1);
