//! Actual syntax-helper bytes precede their externally derived revision and DTO.
use super::super::{owner::Owned, *};
use crate::semantic::{
    graph::*,
    render_control::*,
    request::*,
    symbol::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::*,
};
use TargetBindingReadErrorV1 as E;
/// Owned syntax helper artifact and exact deterministic logical contract.
/// Its recursive signature drains through the already reserved Wire cleanup.
pub struct FiniteSyntaxHelperV1 {
    artifact: ArtifactFile,
    contract: Owned<HelperContract>,
    requirement: HelperRequirement,
}
impl FiniteSyntaxHelperV1 {
    /// Actual canonical FiniteHelperBody bytes and their SHA-256.
    pub fn artifact(&self) -> &ArtifactFile {
        &self.artifact
    }
    /// Existing HelperContract DTO projected exactly from those bytes.
    pub fn contract(&self) -> &HelperContract {
        self.contract.get()
    }
    /// Exact selected operation requirement, excluded from its own transitive closure.
    pub fn requirement(&self) -> &HelperRequirement {
        &self.requirement
    }
}
/// Exact independently selected syntax helper dependencies.
pub struct FiniteSyntaxHelperInputsV1<'a> {
    /// Accepted projection revision, supplied outside the body.
    pub contract: &'a Revision,
    /// Real selected pre-emission package and dependencies.
    pub package: &'a TargetPackagePlanV1,
    /// Actual implementation package/interface selection.
    pub implementation: &'a NativePackageRef,
    /// Real selected dependency roots; body.transitive is their full closure.
    pub dependencies: &'a [HelperRequirement],
    /// Confined ordinary helper-body artifact path.
    pub path: &'a str,
    /// Genuine request-local uses, retained outside semantic identity.
    pub origins: &'a [OriginId],
}
pub(in crate::semantic::target_binding_plan) fn project(
    request: &TypeEmissionRequest,
    body: &FiniteHelperBodyV1,
    inputs: &FiniteSyntaxHelperInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<FiniteSyntaxHelperV1, E> {
    if body.schema != "lwy.finite-syntax-helper" || body.major != 1 || body.minor != 0 {
        return Err(R::Encoding.into());
    }
    k.path(inputs.path)?;
    if inputs.path == "lwy.target-type-resource.v1.json" {
        return Err(R::Integrity.into());
    }
    if !k.equal(&body.contract, inputs.contract)?
        || !k.equal(&body.public_entry, &inputs.implementation.public_entry)?
        || body.public_entry.is_empty()
    {
        return Err(R::HelperMismatch.into());
    }
    if !k.equal(inputs.implementation, &inputs.package.package)?
        && !k.contains(&inputs.package.dependencies, inputs.implementation)?
    {
        return Err(R::HelperMismatch.into());
    }
    let OperationIdentityV1::SyntaxFinite { basis, rule } = &body.key.operation else {
        return Err(E::IdentityMismatch);
    };
    if !k.equal(&basis.projection, inputs.contract)?
        || !k.equal(&basis.semantics, &body.algorithm_revision)?
        || !k.equal(&basis.semantics, &request.graph.semantics)?
    {
        return Err(E::IdentityMismatch);
    }
    let production = match rule {
        SyntaxRuleV1::FormatInterpolate => "FormatTemplateCall",
        SyntaxRuleV1::ArrayConstruct => "ArrayExpr",
        SyntaxRuleV1::TupleConstruct | SyntaxRuleV1::TupleProject => "TupleExpr",
    };
    let SyntaxSourceRefV1::Syntax { production: actual } = &basis.source;
    if !k
        .compare_bytes(actual.as_bytes(), production.as_bytes())
        .map_err(|_| R::Limit)?
        .is_eq()
    {
        return Err(E::IdentityMismatch);
    }
    if basis.grammar.path != "contracts/grammar-interface-freeze.md"
        || basis.intrinsic_rules.is_some() != (*rule == SyntaxRuleV1::FormatInterpolate)
    {
        return Err(E::IdentityMismatch);
    }
    if let Some(resource) = &basis.intrinsic_rules {
        if resource.path != "admission-rules.json" {
            return Err(E::IdentityMismatch);
        }
    }
    let key = super::key::canonical(&body.key, k)?;
    if !k.equal(key.get(), &body.key)? || !k.equal(&body.signature, &body.key.signature)? {
        return Err(E::SignatureMismatch);
    }
    if !body.signature.type_parameters.is_empty()
        || body.signature.call_mode != DeclCallMode::Sync
        || !body.signature.effects.is_empty()
        || body.signature.return_ownership != ReturnOwnership::Value
    {
        return Err(E::SignatureMismatch);
    }
    for p in &body.signature.parameters {
        k.unit()?;
        if p.ownership != Ownership::Value {
            return Err(E::SignatureMismatch);
        }
    }
    let stem = super::symbols::stem(&body.leaf, &body.key, k)?;
    let id_length = 11u64.checked_add(stem.len() as u64).ok_or(R::Limit)?;
    let mut id_bytes = k.buffer(id_length).map_err(|_| R::Limit)?;
    k.append(&mut id_bytes, b"lwy.finite.")
        .map_err(|_| R::Limit)?;
    k.append(&mut id_bytes, stem.as_bytes())
        .map_err(|_| R::Limit)?;
    let id =
        String::from_utf8(k.finish(id_bytes).map_err(|_| R::Limit)?).map_err(|_| R::Encoding)?;
    if inputs.dependencies.is_empty() {
        return Err(R::HelperMismatch.into());
    }
    for requirement in &body.transitive {
        if k.equal(&requirement.contract_id, &id)? {
            return Err(R::HelperMismatch.into());
        }
    }
    let used = super::super::closure::complete(
        &body.transitive,
        inputs.dependencies,
        &request.helper_contracts,
        k,
    )?;
    k.canonical(&body.data_revisions, |r| r)?;
    for revision in &body.data_revisions {
        let mut found = false;
        for index in &used {
            k.unit()?;
            if k.contains(&request.helper_contracts[*index].data_revisions, revision)? {
                found = true;
            }
        }
        if !found {
            return Err(R::HelperMismatch.into());
        }
    }
    for index in used {
        for revision in &request.helper_contracts[index].data_revisions {
            if !k.contains(&body.data_revisions, revision)? {
                return Err(R::HelperMismatch.into());
            }
        }
    }
    let bytes = k.key(body)?;
    let content = k.digest(&bytes).map_err(|_| R::Limit)?;
    let cleanup = Cleanup::new(bytes.len().checked_mul(4).ok_or(R::Limit)?)?;
    let revision = Revision {
        component: k.copy(&id)?,
        major: 1,
        minor: 0,
        patch: 0,
        content: k.copy(&content)?,
    };
    let requirement = HelperRequirement {
        contract_id: k.copy(&id)?,
        revision: k.copy(&revision)?,
        symbols: vec![String::from("operation")],
    };
    let public_entry = k.copy(&body.public_entry)?;
    let algorithm_revision = k.copy(&body.algorithm_revision)?;
    let data_revisions = k.copy(&body.data_revisions)?;
    let catalogue_leaves = vec![k.copy(&body.leaf)?];
    let transitive = k.copy(&body.transitive)?;
    let mut symbols = Vec::new();
    symbols.try_reserve_exact(1).map_err(|_| R::Limit)?;
    let symbol_id = String::from("operation");
    // Copy the sole recursive field last, then immediately install its cleanup owner.
    let signature = k.copy(&body.signature)?;
    symbols.push(HelperSymbol {
        id: symbol_id,
        signature,
        abi: None,
    });
    let contract = Owned::new(
        HelperContract {
            id,
            revision,
            public_entry,
            symbols,
            algorithm_revision,
            data_revisions,
            catalogue_leaves,
            transitive,
        },
        cleanup,
    );
    let artifact = ArtifactFile {
        path: super::symbols::copy_text(inputs.path, k)?,
        kind: ArtifactKind::Resource,
        bytes,
        content,
        media_type: String::from("application/vnd.lwy.finite-syntax-helper+json"),
        origin_ids: copy_origins(inputs.origins, k)?,
    };
    k.poll().map_err(|_| R::Limit)?;
    Ok(FiniteSyntaxHelperV1 {
        artifact,
        contract,
        requirement,
    })
}
fn copy_origins(origins: &[OriginId], k: &mut Kernel<'_, '_>) -> Result<Vec<OriginId>, E> {
    k.admit_items(origins.len() as u64).map_err(|_| R::Limit)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(origins.len())
        .map_err(|_| R::Limit)?;
    for origin in origins {
        k.unit()?;
        result.push(*origin);
    }
    Ok(result)
}
/// Encode real supplied syntax-helper inputs and derive their exact external revision.
/// This product is structural metadata and grants no checked or loaded-code authority.
pub fn finite_syntax_helper_with_work_v1(
    request: &TypeEmissionRequest,
    body: &FiniteHelperBodyV1,
    inputs: &FiniteSyntaxHelperInputsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<FiniteSyntaxHelperV1, SourceTypeRenderErrorV1> {
    owner.with_wire(
        request,
        |k| project(request, body, inputs, k),
        super::error::rejected,
    )
}
