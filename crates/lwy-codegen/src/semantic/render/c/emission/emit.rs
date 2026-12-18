//! Atomic C17 renderer orchestration and selected helper admission.
use crate::semantic::render::c::{
    context::*,
    names,
    output::Ledger,
    structure::{artifact, layout::Layouts},
};
use crate::semantic::{graph::*, request::*, symbol::*, validate::*};
use std::collections::{BTreeMap, BTreeSet};
#[path = "value.rs"]
mod value;
#[path = "schema.rs"]
mod schema;
#[path = "codec_group.rs"]
mod codec_group;
#[path = "product.rs"]
mod product;
/// Render complete C17 source/header/host metadata or reject without partial files.
/// Contextual callables and opaque library representations retain explicit
/// public-helper qualification dependencies.
pub fn render_c(
    request: &TypeEmissionRequest,
    options: &CRenderOptions<'_>,
) -> Result<RenderedTypes, RenderRejected> {
    let mut ledger = Ledger::new(&request.limits, options.cancelled);
    let ns = names::namespace(request, options, &mut ledger)?;
    let valid = validate_request(request)?;
    render(valid, options, ledger, ns)
}
/// Render using the same trusted closed-opaque admission route as validation.
pub fn render_c_with_context(
    request: &TypeEmissionRequest,
    options: &CRenderOptions<'_>,
    context: &RenderValidationContext,
) -> Result<RenderedTypes, RenderRejected> {
    let mut ledger = Ledger::new(&request.limits, options.cancelled);
    let ns = names::namespace(request, options, &mut ledger)?;
    let valid = validate_request_with_context(request, context)?;
    render(valid, options, ledger, ns)
}
fn render<'a>(
    valid: ValidatedRequest<'_>,
    options: &CRenderOptions<'a>,
    mut ledger: Ledger<'a>,
    ns: String,
) -> Result<RenderedTypes, RenderRejected> {
    let r = valid.request();
    ledger.charge(1)?;
    if r.dialect != Dialect::C
        || options.abi.calling_convention != CallingConvention::C
        || !matches!(options.abi.pointer_bits, 32 | 64)
        || options.abi.byte_bits != 8
        || options.abi.layout != AbiLayout::OpaqueV1
    {
        return Err(mismatch(ValidationIssue::Export));
    }
    if r.limits.artifact_files < 3 {
        return Err(failure(RenderRejectCode::Limit, ValidationIssue::Limits));
    }
    let layouts = Layouts::new(&valid, &mut ledger)?;
    let header = format!("{ns}.h");
    let source = format!("{ns}.c");
    let mut e = Emitter {
        valid: &valid,
        options,
        layouts,
        ns: ns.clone(),
        header: header.clone(),
        source,
        h: String::new(),
        c: String::new(),
        ledger,
        used: BTreeMap::new(),
        api: crate::semantic::render::c::CModuleApi {
            schema: "lwy.c.module.v1".into(),
            module: ns.clone(),
            header: header.clone(),
            presence_type: format!("{}_presence", names::token(&ns, "presence")),
            registration: None,
            codec_bundles: vec![],
            value_types: vec![],
            native_exports: vec![],
            execution_context: None,
        },
        rendered: RenderedTypes {
            files: vec![],
            symbols: vec![],
            alias_symbols: vec![],
            helper_requirements: vec![],
            origins: r.origins.clone(),
        },
    };
    e.prelude()?;
    e.abi_guard()?;
    e.values()?;
    e.codecs()?;
    e.exports()?;
    e.h("#endif\n")?;
    let required = crate::semantic::render::c::structure::coverage::required(&valid, &e.layouts)?;
    validate_symbols(
        &valid,
        &required,
        &e.rendered.symbols,
        &e.rendered.alias_symbols,
    )?;
    e.finish_helpers()?;
    let bound = 512
        + e.api.module.len()
        + e.api.header.len()
        + e.api.presence_type.len()
        + e.api.registration.as_ref().map_or(0, String::len)
        + e.api.execution_context.as_ref().map_or(0, String::len)
        + e.api.value_types.len() * 128
        + e.api
            .native_exports
            .iter()
            .map(|e| e.name.len() + e.validate.len() + 64)
            .sum::<usize>()
        + e.api
            .codec_bundles
            .iter()
            .map(|b| b.bundle_type.len() + b.close.len() + 128)
            .sum::<usize>();
    if bound as u64 > e.ledger.bytes {
        return Err(failure(RenderRejectCode::Limit, ValidationIssue::Limits));
    }
    e.ledger.charge(bound)?;
    let api = serde_json::to_string(&e.api).map_err(|_| mismatch(ValidationIssue::Schema))?;
    let mut manifest = String::new();
    e.ledger.push(&mut manifest, &api)?;
    artifact::assemble(
        &valid,
        e.rendered,
        vec![
            (e.header, ArtifactKind::Header, e.h),
            (e.source, ArtifactKind::TargetSource, e.c),
            (
                format!("{}.c-api.json", e.ns),
                ArtifactKind::Manifest,
                manifest,
            ),
        ],
        &mut e.ledger,
    )
}
pub(in crate::semantic::render::c) struct Emitter<'a, 'b> {
    pub valid: &'a ValidatedRequest<'a>,
    pub options: &'a CRenderOptions<'b>,
    pub layouts: Layouts,
    pub ns: String,
    pub header: String,
    pub source: String,
    pub h: String,
    pub c: String,
    pub ledger: Ledger<'b>,
    pub used: BTreeMap<CHelperApi, BTreeSet<String>>,
    pub rendered: RenderedTypes,
    pub api: crate::semantic::render::c::CModuleApi,
}
impl Emitter<'_, '_> {
    pub fn h(&mut self, s: &str) -> Result<(), RenderRejected> {
        self.ledger.push(&mut self.h, s)
    }
    pub fn c(&mut self, s: &str) -> Result<(), RenderRejected> {
        self.ledger.push(&mut self.c, s)
    }
    pub fn decl(&mut self, args: std::fmt::Arguments<'_>) -> Result<(), RenderRejected> {
        self.ledger.formatted(&mut self.h, args)
    }
    pub fn code(&mut self, args: std::fmt::Arguments<'_>) -> Result<(), RenderRejected> {
        self.ledger.formatted(&mut self.c, args)
    }
    pub fn type_name(&self, id: TypeId) -> String {
        names::token(&self.ns, &format!("native.type:{}", id.0))
    }
    pub fn symbol(
        &mut self,
        ty: TypeId,
        role: SymbolRole,
        member: Option<&str>,
        suffix: &str,
    ) -> Result<String, RenderRejected> {
        self.ledger.charge(1)?;
        let name = names::token(
            &self.ns,
            &format!("symbol:{ty:?}:{role:?}:{member:?}:{suffix}"),
        );
        self.rendered.symbols.push(TypeSymbol {
            key: SymbolKey {
                ty,
                role,
                member: member.map(String::from),
            },
            target: EmittedSymbol {
                module: vec![self.ns.clone()],
                name: name.clone(),
                artifact: self.header.clone(),
            },
        });
        Ok(name)
    }
    pub fn use_helper(&mut self, api: CHelperApi, symbol: &str) -> Result<(), RenderRejected> {
        self.ledger.charge(1)?;
        let bindings: Vec<_> = self
            .options
            .helpers
            .iter()
            .filter(|b| b.api == api)
            .collect();
        let [binding] = bindings.as_slice() else {
            return Err(missing());
        };
        let contract = &binding.contract;
        let actual = self
            .valid
            .request()
            .helper_contracts
            .iter()
            .find(|c| c.id == contract.id)
            .ok_or_else(missing)?;
        if actual != contract || contract.public_entry != api.entry() {
            return Err(mismatch(ValidationIssue::Helper));
        }
        let s = contract
            .symbols
            .iter()
            .find(|s| s.id == symbol)
            .ok_or_else(missing)?;
        if s.abi.as_ref() != Some(&self.options.abi) {
            return Err(mismatch(ValidationIssue::Export));
        }
        self.used.entry(api).or_default().insert(symbol.into());
        Ok(())
    }
    fn finish_helpers(&mut self) -> Result<(), RenderRejected> {
        let mut merged: BTreeMap<String, HelperRequirement> = BTreeMap::new();
        let mut pending = Vec::new();
        for (api, symbols) in &self.used {
            let contract = &self
                .options
                .helpers
                .iter()
                .find(|b| b.api == *api)
                .ok_or_else(missing)?
                .contract;
            pending.push(HelperRequirement {
                contract_id: contract.id.clone(),
                revision: contract.revision.clone(),
                symbols: symbols.iter().cloned().collect(),
            });
        }
        while let Some(requirement) = pending.pop() {
            self.ledger.charge(1 + requirement.symbols.len())?;
            let contract = self
                .valid
                .request()
                .helper_contracts
                .iter()
                .find(|c| c.id == requirement.contract_id)
                .ok_or_else(missing)?;
            if let Some(prior) = merged.get_mut(&requirement.contract_id) {
                if prior.revision != requirement.revision {
                    return Err(mismatch(ValidationIssue::Helper));
                }
                prior.symbols.extend(requirement.symbols);
                prior.symbols.sort();
                prior.symbols.dedup();
            } else {
                pending.extend(contract.transitive.iter().cloned());
                merged.insert(requirement.contract_id.clone(), requirement);
            }
        }
        self.rendered.helper_requirements = merged.into_values().collect();
        Ok(())
    }
    fn prelude(&mut self) -> Result<(), RenderRejected> {
        let guard = format!("{}_H", self.ns.to_ascii_uppercase());
        let header = self.header.clone();
        self.decl(format_args!("/* Generated C17 structural API. Host serializes contexts. */\n#ifndef {guard}\n#define {guard}\n#include <limits.h>\n#include <lwy-app/value.h>\n"))?;
        self.code(format_args!("#include \"{header}\"\n"))?;
        self.decl(format_args!("_Static_assert(CHAR_BIT == 8, \"byte ABI\");\n_Static_assert(sizeof(void *) * CHAR_BIT == {}, \"pointer ABI\");\n_Static_assert(LWY_VALUE_ABI_REVISION == 1, \"Value ABI\");\n",self.options.abi.pointer_bits))?;
        let endian = match self.options.abi.endianness {
            Endianness::Little => "__ORDER_LITTLE_ENDIAN__",
            Endianness::Big => "__ORDER_BIG_ENDIAN__",
        };
        self.decl(format_args!("#if !defined(__BYTE_ORDER__) || !defined({endian})\n#error C build must declare native byte order\n#elif __BYTE_ORDER__ != {endian}\n#error C byte order ABI mismatch\n#endif\n"))?;
        Ok(())
    }
}
