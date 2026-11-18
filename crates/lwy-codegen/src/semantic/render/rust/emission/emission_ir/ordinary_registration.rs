//! Actual ordinary factory registration and dispatch associations.
use super::*;

pub(in crate::semantic::render::rust) const FACTORY: &str = "src/bindings/factory.rs";
pub(in crate::semantic::render::rust) const ENTRIES: &str = "src/bindings.rs";
pub(in crate::semantic::render::rust) const BODIES: &str = "src/bindings/bodies.rs";

pub(in crate::semantic::render::rust) struct Registration {
    pub ty: TypeId,
    pub entry: String,
    pub member: String,
    pub helper: ByteRange,
    pub leaf: ByteRange,
    pub returned: ByteRange,
}
pub(in crate::semantic::render::rust) struct Implementation {
    pub ty: TypeId,
    pub entry: String,
    pub helper: ByteRange,
    pub dispatch: ByteRange,
}
pub(in crate::semantic::render::rust) struct TypeWitness {
    pub ty: TypeId,
    pub getter: String,
    pub span: ByteRange,
}
pub(in crate::semantic::render::rust) struct OrdinaryFactory {
    pub factory: ByteRange,
    pub factory_digest: Digest,
    pub bodies_digest: Digest,
    pub entries_digest: Digest,
    pub types: Vec<TypeWitness>,
    pub registrations: Vec<Registration>,
    pub implementations: Vec<Implementation>,
}

/// Actual registered ordinary port read from the original Rust emission.
/// Executable Source factory admission requires separately selected inputs.
pub struct RustOrdinaryRegistrationViewV1<'a> {
    /// Span of the factory declaration.
    pub factory: &'a ByteRange,
    /// Path of the artifact containing the registrations.
    pub registration_artifact: &'static str,
    /// Content identity of the registration artifact.
    pub registration_artifact_digest: &'a Digest,
    /// Member name in the returned entries struct.
    pub registered_member: &'a str,
    /// Span of the helper registration.
    pub helper_registration: &'a ByteRange,
    /// Span of the leaf registration.
    pub leaf_registration: &'a ByteRange,
    /// Span of the returned entry member.
    pub returned_member: &'a ByteRange,
    /// Path of the artifact containing the implementation.
    pub implementation_artifact: &'static str,
    /// Content identity of the implementation artifact.
    pub implementation_artifact_digest: &'a Digest,
    /// Span of the helper implementation.
    pub helper_implementation: &'a ByteRange,
    /// Span of the call dispatch.
    pub dispatch: &'a ByteRange,
}

impl RustTargetEmissionV1<'_> {
    /// Resolve an existing ordinary binding operation to its actual registration statements.
    pub fn ordinary_registration_with_work_v1(
        &self,
        operation: &TypeOperationV1,
        assembly: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<RustOrdinaryRegistrationViewV1<'_>, SourceTypeRenderErrorV1> {
        let actual = self.operation(operation, assembly, work)?;
        if actual.context != RustContextV1::CallEntries
            || actual.result != RustResultV1::BindingCall
        {
            return Err(rejected());
        }
        let owner = &self.ordinary_factory;
        let mut selected = None;
        for (registered, implementation) in owner.registrations.iter().zip(&owner.implementations) {
            work.unit()?;
            if registered.ty == operation.type_id
                && same(&registered.entry, &operation.target.name, work)?
            {
                if implementation.ty != registered.ty
                    || !same(&registered.entry, &implementation.entry, work)?
                    || selected.replace((registered, implementation)).is_some()
                {
                    return Err(rejected());
                }
            }
        }
        let (registered, implementation) = selected.ok_or_else(rejected)?;
        let view = assembly.read_with_work(work)?;
        let factory = [
            &owner.factory,
            &registered.helper,
            &registered.leaf,
            &registered.returned,
        ];
        let bodies = [&implementation.helper, &implementation.dispatch];
        for (path, digest, spans) in [
            (FACTORY, &owner.factory_digest, factory.as_slice()),
            (BODIES, &owner.bodies_digest, bodies.as_slice()),
        ] {
            let mut found = false;
            for file in &view.types.rendered.files {
                work.unit()?;
                if !same(path, &file.path, work)? {
                    continue;
                }
                if found
                    || &file.content != digest
                    || spans
                        .iter()
                        .any(|span| span.start >= span.end || span.end > file.bytes.len() as u64)
                {
                    return Err(rejected());
                }
                found = true;
            }
            if !found {
                return Err(rejected());
            }
        }
        work.poll()?;
        Ok(RustOrdinaryRegistrationViewV1 {
            factory: &owner.factory,
            registration_artifact: FACTORY,
            registration_artifact_digest: &owner.factory_digest,
            registered_member: &registered.member,
            helper_registration: &registered.helper,
            leaf_registration: &registered.leaf,
            returned_member: &registered.returned,
            implementation_artifact: BODIES,
            implementation_artifact_digest: &owner.bodies_digest,
            helper_implementation: &implementation.helper,
            dispatch: &implementation.dispatch,
        })
    }
}

/// Exact public Rust type and ordinary Store witness declaration on the original assembly.
pub struct RustOrdinaryTypeWitnessViewV1<'a> {
    /// Exact graph type of the witness.
    pub ty: TypeId,
    /// Emitted type symbol for the graph type.
    pub representation: &'a crate::semantic::symbol::TypeSymbol,
    /// Ordinary Store witness getter.
    pub witness_getter: &'a str,
    /// Path of the artifact containing the getter.
    pub artifact: &'static str,
    /// Content identity of the getter artifact.
    pub digest: &'a Digest,
    /// Span of the getter declaration.
    pub span: &'a ByteRange,
}

impl RustTargetEmissionV1<'_> {
    /// Read the emitted witness against the supplied assembly and request meter.
    pub fn ordinary_type_witness_with_work_v1<'a>(
        &'a self,
        ty: TypeId,
        assembly: &'a PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<RustOrdinaryTypeWitnessViewV1<'a>, SourceTypeRenderErrorV1> {
        use crate::semantic::symbol::SymbolRole;
        self.request_with_work(work)?;
        let actual = assembly.read_with_work(work)?;
        let mut witness = None;
        let mut symbol = None;
        let mut artifact = None;
        for candidate in &self.ordinary_factory.types {
            work.unit()?;
            if candidate.ty == ty && witness.replace(candidate).is_some() {
                return Err(rejected());
            }
        }
        for candidate in &actual.types.rendered.symbols {
            work.unit()?;
            if candidate.key.ty == ty
                && candidate.key.role == SymbolRole::Type
                && candidate.key.member.is_none()
                && symbol.replace(candidate).is_some()
            {
                return Err(rejected());
            }
        }
        for file in &actual.types.rendered.files {
            work.unit()?;
            if same(&file.path, ENTRIES, work)? && artifact.replace(file).is_some() {
                return Err(rejected());
            }
        }
        let representation = symbol.ok_or_else(rejected)?;
        work.with_wire(
            self.request,
            |k| {
                use crate::semantic::target_resource::TargetResourceReadErrorV1 as E;
                let expected = k
                    .find(&self.types.rendered.symbols, &representation.key, |row| {
                        &row.key
                    })?
                    .ok_or(E::MissingReference)?;
                if !k.equal(&expected.target, &representation.target)? {
                    return Err(E::ProjectionMismatch);
                }
                let path = &representation.target.artifact;
                let source = k
                    .find(&self.types.rendered.files, path, |file| &file.path)?
                    .ok_or(E::MissingReference)?;
                let observed = k
                    .find(&actual.types.rendered.files, path, |file| &file.path)?
                    .ok_or(E::MissingReference)?;
                if !k.equal(&source.content, &observed.content)? {
                    return Err(E::ProjectionMismatch);
                }
                Ok(())
            },
            crate::semantic::render::rust::admission::rejected,
        )?;
        let witness = witness.ok_or_else(rejected)?;
        let artifact = artifact.ok_or_else(rejected)?;
        if artifact.content != self.ordinary_factory.entries_digest
            || witness.span.start >= witness.span.end
            || witness.span.end > artifact.bytes.len() as u64
        {
            return Err(rejected());
        }
        work.poll()?;
        Ok(RustOrdinaryTypeWitnessViewV1 {
            ty,
            representation,
            witness_getter: &witness.getter,
            artifact: ENTRIES,
            digest: &self.ordinary_factory.entries_digest,
            span: &witness.span,
        })
    }
}
