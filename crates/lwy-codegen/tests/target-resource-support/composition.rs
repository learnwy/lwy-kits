use super::*;
use lwy_codegen::semantic::render_control::*;
use std::cell::Cell;
pub struct CompositionProbe(pub Cell<RenderControlStateV1>, pub Cell<u64>);
impl RenderControlProbeV1 for CompositionProbe {
    fn poll(&self) -> RenderControlStateV1 {
        self.1.set(self.1.get() + 1);
        self.0.get()
    }
}
pub fn composition_options(
    request: &TypeEmissionRequest,
    projection: &TargetResourceProjectionV1,
) -> TargetRenderOptionsV1 {
    let package = NativePackageRef {
        ecosystem: PackageEcosystemV1::Npm,
        identity: "fixture".into(),
        version: "1.0.0".into(),
        content: digest(b"fixture package"),
        public_entry: "fixture".into(),
    };
    let mut result = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "fixture".into(),
                revision: projection.binding.profile.clone(),
            },
            package: package.clone(),
            module_roots: vec![],
            dependencies: vec![],
            symbol_limit: 256,
        },
        bindings: vec![],
        opaque: vec![],
        layouts: vec![],
    };
    for import in &projection.helper_imports {
        let contract = request
            .helper_contracts
            .iter()
            .find(|contract| contract.id == import.key.contract_id)
            .unwrap();
        let mut target_package = package.clone();
        target_package.public_entry = import.public_entry.clone();
        result.package.dependencies.push(target_package.clone());
        result.bindings.push(TargetHelperBindingV1 {
            requirement: types_requirement(contract),
            symbol_id: import.key.symbol.clone(),
            declaration: import.declaration.clone(),
            target: TargetSymbol {
                package: target_package,
                module: import.module.clone(),
                name: import.name.clone(),
                kind: TargetSymbolKindV1::Function,
            },
            abi: BoundaryAbi::LanguageModule {
                contract: contract.revision.clone(),
            },
            convention: import.convention,
            contract: contract.revision.clone(),
        });
    }
    result
}
fn types_requirement(contract: &HelperContract) -> HelperRequirement {
    HelperRequirement {
        contract_id: contract.id.clone(),
        revision: contract.revision.clone(),
        symbols: contract
            .symbols
            .iter()
            .map(|symbol| symbol.id.clone())
            .collect(),
    }
}
