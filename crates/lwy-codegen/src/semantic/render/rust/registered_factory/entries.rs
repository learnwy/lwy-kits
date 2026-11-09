use super::plan;
use crate::semantic::render::rust::emission_ir::ordinary_registration::TypeWitness;
use crate::semantic::render::rust::registered_factory::Constructor;
use crate::semantic::render::rust::{names, representation as rep, text::Text};
use crate::semantic::request::ByteRange;
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, closed_wire::Kernel},
};

pub(in crate::semantic::render::rust) fn source(
    r: &TypeEmissionRequest,
    constructors: &[Constructor<'_>],
    witnesses: &mut Vec<TypeWitness>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    o.push("pub(crate) mod factory;\nmod bodies;\nuse std::rc::Rc;\nuse lwy_app_core::{binding::*, value::{*, nominal::*}, execution::Work};\nuse lwy_app_core::std::numbers::NumberLimits;\nuse crate::{values::*, definitions::Definitions};\nuse bodies::*;\npub struct Entries { pub(crate) definitions: Rc<Definitions>, pub(crate) number_limits: Option<NumberLimits>,\n", k)?;
    for c in constructors {
        o.push(" pub(crate) e_", k)?;
        o.push(&c.name, k)?;
        o.push(": RegisteredLeaf<", k)?;
        plan::arguments(r, c, o, k)?;
        o.push(", ", k)?;
        o.push(&names::ty(c.node.id, k)?, k)?;
        o.push(", Rc<D_", k)?;
        o.push(&c.name, k)?;
        o.push(">, ", k)?;
        o.push(&names::ty(c.node.id, k)?, k)?;
        o.push("Marker>,\n", k)?;
    }
    o.push("}\n", k)?;
    let mut keyed = false;
    for node in &r.graph.nodes {
        k.unit()?;
        keyed |= matches!(node.shape, TypeShape::Set(_) | TypeShape::Map { .. });
    }
    if keyed {
        o.push("pub fn bind_registered_with_key_seed(work:&mut Work,store:&mut Store,limits:BindingLimits,independently_expected:&ModuleExpectation,key_seed:u64)->BindingCall<HostModule<Entries>>{factory::bind_with_inputs(work,store,limits,independently_expected,Some(key_seed),None)}\n", k)?;
    }
    o.push("/// Bind ordinary SDK entries with explicit numeric result limits and an optional key seed.\npub fn bind_registered_with_number_limits(work:&mut Work,store:&mut Store,limits:BindingLimits,independently_expected:&ModuleExpectation,key_seed:Option<u64>,number_limits:NumberLimits)->BindingCall<HostModule<Entries>>{factory::bind_with_inputs(work,store,limits,independently_expected,key_seed,Some(number_limits))}\n", k)?;
    o.push("impl Entries {\n", k)?;
    for n in &r.graph.nodes {
        k.unit()?;
        let getter = super::super::text::string(k, |o, k| {
            o.push("type_", k)?;
            o.push(&names::local(n.id, k)?, k)
        })?;
        let start = o.position();
        o.push(" pub fn ", k)?;
        o.push(&getter, k)?;
        o.push("(&self) -> Type<", k)?;
        rep::kind(r, n.id, o, k)?;
        o.push("> { self.definitions.s", k)?;
        o.unsigned(u64::from(n.id.0), k)?;
        o.push(".clone() }\n", k)?;
        if o.is_writing() {
            k.admit_items(1)?;
            witnesses.try_reserve(1).map_err(|_| E::Limit)?;
            witnesses.push(TypeWitness {
                ty: n.id,
                getter,
                span: ByteRange {
                    start,
                    end: o.position(),
                },
            });
        }
    }
    if r.graph
        .nodes
        .iter()
        .any(|n| matches!(n.shape, TypeShape::Scalar(ScalarKind::Json)))
    {
        o.push(" pub fn json(&self) -> &lwy_app_core::value::json::Jsons { &self.definitions.jsons }\n", k)?;
    }
    for c in constructors {
        o.push(" pub fn registered_", k)?;
        o.push(&c.name, k)?;
        o.push("(&self) -> impl TypedLeaf<Arguments = ", k)?;
        plan::arguments(r, c, o, k)?;
        o.push(", Result = ", k)?;
        o.push(&names::ty(c.node.id, k)?, k)?;
        o.push(", Marker = ", k)?;
        o.push(&names::ty(c.node.id, k)?, k)?;
        o.push("Marker> + Clone + use<> { self.e_", k)?;
        o.push(&c.name, k)?;
        o.push(".clone() }\n", k)?;
        let start = o.position();
        o.push(" pub fn ", k)?;
        o.push(&c.name, k)?;
        o.push("(&self, c: &mut CallContext<'_>", k)?;
        plan::parameters(r, c, o, k)?;
        o.push(") -> BindingCall<", k)?;
        o.push(&names::ty(c.node.id, k)?, k)?;
        o.push("> { let d = self.e_", k)?;
        o.push(&c.name, k)?;
        o.push(".definitions(c)?; bodies::call_", k)?;
        o.push(&c.name, k)?;
        o.push("(c, d", k)?;
        plan::flat_arguments(c, o, k)?;
        o.push(") }\n", k)?;
        o.declaration(
            c.node.id,
            if c.member.is_some() {
                crate::semantic::target_types::ValueOperationRoleV1::CaseMake
            } else {
                crate::semantic::target_types::ValueOperationRoleV1::Make
            },
            c.member,
            start,
            super::super::emission_ir::RustResultV1::BindingCall,
            super::super::emission_ir::RustContextV1::CallEntries,
            k,
        )?;
    }
    o.push("}\n", k)
}
