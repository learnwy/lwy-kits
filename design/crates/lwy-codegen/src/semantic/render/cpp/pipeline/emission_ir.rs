//! Private evidence from the C++ writer, separate from Source and loader authority.
mod composition;
use crate::semantic::{
    graph::*, render_control::*, request::*, symbol::*, target_resource::*, target_types::*,
};
/// Physical extra input printed by the actual C++ operation writer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CppArgumentsV1 {
    /// The logical graph arguments, borrowed through the bound family.
    Values,
    /// Private original compiled code reference; legal only at a checked Code use.
    Code,
    /// Literal carrier admitted by the original scalar owner.
    Literal(ScalarKind),
    /// A homogeneous borrowed sequence and caller-prepaid handle staging.
    Sequence,
    /// Validated fixed-integer range carrier; count stays u64.
    Range,
    /// Two homogeneous borrowed columns, real Key and caller-prepaid staging.
    Map,
    /// Borrowed items, real Key and caller-prepaid staging.
    Set,
    /// Original registration witness with an explicit seed.
    Key,
    /// Original registered ordering provider.
    Order,
}
/// Actual physical result of a C++ declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CppResultV1 {
    /// result<GraphValue,value_failure>, including full original native failures.
    ValueCall,
    /// source_result<T> on the original Source execution/parent Work.
    SourceCall,
    /// Native cleanup status; no producing value or Work is fabricated.
    Release,
    /// result<lwy_value_order_v1,value_protocol_failure>.
    OrderCall,
}
/// Actual operation borrowed from its privately retained writer output.
pub struct CppOperationViewV1<'a> {
    /// Exact emitted logical operation.
    pub operation: &'a TypeOperationV1,
    /// Actual SDK/compiled-code port written by this declaration branch.
    pub port: crate::semantic::render::cpp::graph::ports::CppValuePortV1,
    /// Original graph provenance of this actual declaration.
    pub origin: OriginId,
    /// Complete declaration/body byte range in the returned header.
    pub span: ByteRange,
    /// Additional physical argument convention.
    pub arguments: CppArgumentsV1,
    /// Actual result envelope.
    pub result: CppResultV1,
    /// Actual private compiled-code carrier, when the physical argument is Code.
    pub code_type: Option<&'a EmittedSymbol>,
}
/// Exact factory body emitted by the original recursive schema-family writer.
pub struct CppFamilyFactoryV1 {
    /// Actual emitted factory symbol.
    pub target: EmittedSymbol,
    /// Declaration and body bounds in the emitted header.
    pub span: ByteRange,
    /// Original provenance attached to the factory declaration.
    pub origin: OriginId,
}
pub(in crate::semantic::render::cpp) struct Declaration {
    pub(in crate::semantic::render::cpp) operation: TypeOperationV1,
    pub(in crate::semantic::render::cpp) port:
        crate::semantic::render::cpp::graph::ports::CppValuePortV1,
    pub(in crate::semantic::render::cpp) origin: OriginId,
    pub(in crate::semantic::render::cpp) span: ByteRange,
    pub(in crate::semantic::render::cpp) arguments: CppArgumentsV1,
    pub(in crate::semantic::render::cpp) result: CppResultV1,
    pub(in crate::semantic::render::cpp) artifact: Digest,
    pub(in crate::semantic::render::cpp) code_type: Option<EmittedSymbol>,
}
pub(in crate::semantic::render::cpp) type GraphEmission = (
    TargetTypesV1,
    Vec<Declaration>,
    Vec<crate::semantic::render::cpp::writing::scalar_views::ScalarDeclaration>,
    Vec<CppFamilyFactoryV1>,
    Vec<crate::semantic::target_resource::SymbolBindingV1>,
);

/// Output of the real graph writer. Raw metadata replacements grant no writer provenance.
pub struct CppTargetEmissionV1<'a> {
    symbol_limit: u32,
    request: &'a TypeEmissionRequest,
    package: TargetPackagePlanV1,
    pub(in crate::semantic::render::cpp) storage: Vec<super::storage::StorageDeclaration>,
    types: TargetTypesV1,
    declarations: Vec<Declaration>,
    scalar_views: Vec<crate::semantic::render::cpp::writing::scalar_views::ScalarDeclaration>,
    factories: Vec<CppFamilyFactoryV1>,
    pub(in crate::semantic::render::cpp) spans: Vec<SymbolBindingV1>,
}
impl<'a> CppTargetEmissionV1<'a> {
    pub(in crate::semantic::render::cpp) fn new(
        request: &'a TypeEmissionRequest,
        graph: GraphEmission,
        storage: Vec<super::storage::StorageDeclaration>,
        symbol_limit: u32,
        package: TargetPackagePlanV1,
    ) -> Self {
        let (types, declarations, scalar_views, factories, spans) = graph;
        Self {
            request,
            package,
            factories,
            spans,
            storage,
            symbol_limit,
            types,
            declarations,
            scalar_views,
        }
    }
    /// Actual output for the original shared assembly owner.
    pub fn types(&self) -> &TargetTypesV1 {
        &self.types
    }
    /// Original selected full profile, separate from emitted declaration names.
    pub fn selected_profile(&self) -> &ProfileId {
        &self.package.profile
    }
    /// Actual selected package/dependency plan used by this writer.
    pub fn selected_package(&self) -> &TargetPackagePlanV1 {
        &self.package
    }
    /// Borrow the factory declarations retained by the actual writer.
    pub fn family_factories(&self) -> &[CppFamilyFactoryV1] {
        &self.factories
    }
    /// A later Source assembly must preserve the original physical package pins.
    pub fn check_package_with_work_v1(
        &self,
        package: &TargetPackagePlanV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        work.with_wire(
            self.request,
            |k| {
                if k.equal(&self.package, package)? {
                    Ok(())
                } else {
                    Err(TargetResourceReadErrorV1::RequestMismatch)
                }
            },
            super::driver::wire_error,
        )
    }
    /// Exact generated-name limit selected by this original package writer.
    pub fn symbol_limit(&self) -> u32 {
        self.symbol_limit
    }
    /// Actual compiler-private family composition accessor emitted in Types.
    pub fn source_values(&self) -> EmittedSymbol {
        EmittedSymbol {
            module: vec!["lwy_generated".into(), "Types".into()],
            name: "source_values".into(),
            artifact: "include/lwy-generated/types.hpp".into(),
        }
    }
    /// Actual compiler-private numeric owner accessor emitted in Types.
    pub fn source_numbers(&self) -> EmittedSymbol {
        EmittedSymbol {
            module: vec!["lwy_generated".into(), "Types".into()],
            name: "source_numbers".into(),
            artifact: "include/lwy-generated/types.hpp".into(),
        }
    }
    /// Resolve the real scalar reader through this same prepared type/header.
    pub fn scalar_reader(
        &self,
        symbol: &TypeSymbol,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<
        crate::semantic::render::cpp::writing::scalar_views::CppScalarViewV1<'_>,
        SourceTypeRenderErrorV1,
    > {
        let original = self.type_symbol(symbol, prepared, work)?;
        for reader in &self.scalar_views {
            work.unit()?;
            if reader.ty == original.key.ty {
                return Ok(
                    crate::semantic::render::cpp::writing::scalar_views::CppScalarViewV1 {
                        ty: reader.ty,
                        target: &reader.target,
                        span: reader.span.clone(),
                    },
                );
            }
        }
        work.reject(super::driver::wire_error(
            TargetResourceReadErrorV1::MissingReference,
        ))
    }
    /// Actual forward declaration whose definitions the Source body writer owns.
    pub fn source_module(&self) -> EmittedSymbol {
        EmittedSymbol {
            module: vec!["lwy_generated".into()],
            name: "SourceModule".into(),
            artifact: "include/lwy-generated/types.hpp".into(),
        }
    }
    /// Join an original prepared type symbol to the real generated wrapper artifact.
    pub fn type_symbol(
        &self,
        symbol: &TypeSymbol,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&TypeSymbol, SourceTypeRenderErrorV1> {
        work.poll()?;
        if !std::ptr::eq(self.request, work.request()) {
            return work.reject(super::driver::wire_error(
                TargetResourceReadErrorV1::RequestMismatch,
            ));
        }
        let output = prepared.read_with_work(work)?;
        let mut borrowed = false;
        for s in &output.types.rendered.symbols {
            work.unit()?;
            if std::ptr::eq(s, symbol) {
                borrowed = true;
                break;
            }
        }
        if !borrowed {
            return work.reject(super::driver::wire_error(
                TargetResourceReadErrorV1::RequestMismatch,
            ));
        }
        for actual in &self.types.rendered.symbols {
            work.unit()?;
            for part in actual
                .target
                .module
                .iter()
                .chain(&symbol.target.module)
                .chain(actual.key.member.iter())
                .chain(symbol.key.member.iter())
            {
                work.admit_items(part.len() as u64)?;
            }
            work.admit_items(
                (actual.target.name.len()
                    + symbol.target.name.len()
                    + actual.target.artifact.len()
                    + symbol.target.artifact.len()) as u64,
            )?;
            if actual != symbol {
                continue;
            }
            for file in &output.types.rendered.files {
                if !work
                    .compare_bytes(file.path.as_bytes(), symbol.target.artifact.as_bytes())?
                    .is_eq()
                {
                    continue;
                }
                for emitted in &self.types.rendered.files {
                    if work
                        .compare_bytes(emitted.path.as_bytes(), file.path.as_bytes())?
                        .is_eq()
                        && work
                            .compare_bytes(emitted.content.0.as_bytes(), file.content.0.as_bytes())?
                            .is_eq()
                    {
                        return Ok(actual);
                    }
                }
            }
            return work.reject(super::driver::wire_error(
                TargetResourceReadErrorV1::Integrity,
            ));
        }
        work.reject(super::driver::wire_error(
            TargetResourceReadErrorV1::MissingReference,
        ))
    }
    /// Read a real declaration after joining the original prepared operation and artifact.
    pub fn operation(
        &self,
        operation: &TypeOperationV1,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppOperationViewV1<'_>, SourceTypeRenderErrorV1> {
        work.poll()?;
        if !std::ptr::eq(self.request, work.request()) {
            return work.reject(super::driver::wire_error(
                TargetResourceReadErrorV1::RequestMismatch,
            ));
        }
        let output = prepared.read_with_work(work)?;
        let mut original = false;
        for op in &output.types.api.operations {
            work.unit()?;
            if std::ptr::eq(op, operation) {
                original = true;
                break;
            }
        }
        if !original {
            return work.reject(super::driver::wire_error(
                TargetResourceReadErrorV1::RequestMismatch,
            ));
        }
        for d in &self.declarations {
            work.admit_items(
                (d.operation.signature.parameters.len() + operation.signature.parameters.len())
                    as u64,
            )?;
            if !matches!(operation.signature.returns, TargetTypeRefV1::Graph(_))
                || operation
                    .signature
                    .parameters
                    .iter()
                    .any(|p| !matches!(p.r#type, TargetTypeRefV1::Graph(_)))
            {
                continue;
            }
            work.admit_items(
                (d.operation.target.name.len()
                    + operation.target.name.len()
                    + d.operation.target.artifact.len()
                    + operation.target.artifact.len()) as u64,
            )?;
            for p in d
                .operation
                .target
                .module
                .iter()
                .chain(&operation.target.module)
                .chain(d.operation.member.iter())
                .chain(operation.member.iter())
            {
                work.admit_items(p.len() as u64)?;
            }
            if d.operation != *operation {
                continue;
            }
            for file in &output.types.rendered.files {
                work.unit()?;
                if work
                    .compare_bytes(file.path.as_bytes(), operation.target.artifact.as_bytes())?
                    .is_eq()
                    && work
                        .compare_bytes(file.content.0.as_bytes(), d.artifact.0.as_bytes())?
                        .is_eq()
                    && d.span.start < d.span.end
                    && d.span.end <= file.bytes.len() as u64
                {
                    return Ok(CppOperationViewV1 {
                        operation: &d.operation,
                        port: d.port,
                        origin: d.origin,
                        span: d.span.clone(),
                        arguments: d.arguments,
                        result: d.result,
                        code_type: d.code_type.as_ref(),
                    });
                }
            }
            return work.reject(super::driver::wire_error(
                TargetResourceReadErrorV1::Integrity,
            ));
        }
        work.reject(super::driver::wire_error(
            TargetResourceReadErrorV1::MissingReference,
        ))
    }
}
