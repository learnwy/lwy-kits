use crate::semantic::render::rust::{names, text::Text};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(in crate::semantic::render::rust) fn source(
    r: &TypeEmissionRequest,
    n: &TypeNode,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let name = names::ty(n.id, k)?;
    o.push("pub enum ", k)?;
    o.push(&name, k)?;
    o.push("Marker {}\npub struct ", k)?;
    o.push(&name, k)?;
    o.push(" { pub(crate) inner: NominalValue<", k)?;
    o.push(&name, k)?;
    o.push("Marker> }\nimpl ", k)?;
    o.push(&name, k)?;
    o.push(" {\n pub fn bind_registered(work: &mut Work, store: &mut Store, limits: BindingLimits, independently_expected: &ModuleExpectation) -> BindingCall<HostModule<crate::Entries>> { crate::bindings::factory::bind(work, store, limits, independently_expected) }\n", k)?;
    o.push(" pub fn as_core(&self) -> &Value<Nominal<", k)?;
    o.push(&name, k)?;
    o.push("Marker>> { self.inner.as_core() }\n", k)?;
    o.push(" pub fn into_core(self) -> Value<Nominal<", k)?;
    o.push(&name, k)?;
    o.push("Marker>> { self.inner.into_core() }\n", k)?;
    o.push(" pub fn try_clone(&self, work: &mut Work) -> HostCall<Self> { self.inner.try_clone(work).map(|r| r.map(|inner| Self { inner })) }\n pub fn release(self) { self.inner.release(); }\n", k)?;
    if matches!(n.shape, TypeShape::Enum { .. } | TypeShape::Union { .. }) {
        o.push(
            "pub fn view(&self, work: &mut Work, entries: &crate::Entries) -> HostCall<",
            k,
        )?;
        o.push(&name, k)?;
        o.push("View> { crate::values::", k)?;
        o.push(&names::operation(n.id, "view", None, k)?, k)?;
        o.push("(work, entries, self) }\n", k)?;
    }
    o.push("}\n", k)?;
    let start = o.position();
    let clone = names::operation(n.id, "clone", None, k)?;
    o.push("pub fn ", k)?;
    o.push(&clone, k)?;
    o.push("(work: &mut Work, value: &", k)?;
    o.push(&name, k)?;
    o.push(") -> HostCall<", k)?;
    o.push(&name, k)?;
    o.push("> { value.try_clone(work) }\n", k)?;
    o.declaration(
        n.id,
        crate::semantic::target_types::ValueOperationRoleV1::Clone,
        None,
        start,
        crate::semantic::render::rust::emission::emission_ir::RustResultV1::HostCall,
        crate::semantic::render::rust::emission::emission_ir::RustContextV1::Work,
        k,
    )?;
    let start = o.position();
    o.push("pub fn ", k)?;
    o.push(&names::operation(n.id, "release", None, k)?, k)?;
    o.push("(value: ", k)?;
    o.push(&name, k)?;
    o.push(") { value.release(); }\n", k)?;
    o.declaration(
        n.id,
        crate::semantic::target_types::ValueOperationRoleV1::Release,
        None,
        start,
        crate::semantic::render::rust::emission::emission_ir::RustResultV1::Release,
        crate::semantic::render::rust::emission::emission_ir::RustContextV1::None,
        k,
    )?;
    super::members::source(r, n, o, k)
}
