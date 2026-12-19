use crate::semantic::{
    graph::*,
    request::*,
    symbol::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

const HEADER: &str = "include/lwy-generated/bool.hpp";
const SOURCE: &str = "src/bool.cpp";
const NAMESPACE: &str = "lwy_generated";
const PROFILE: &str = "cpp20-appleclang21.0.0.21000334-libcxx220106-libsystem1359-arm64-apple-macos27.0-noeh-nortti-debug";

pub(in crate::semantic::render::cpp) fn emit(
    request: &TypeEmissionRequest,
    node: &TypeNode,
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<TargetTypesV1, E> {
    let app = validate_package(request, plan, k)?;
    if request.limits.artifact_files < 6 {
        return Err(E::Limit);
    }
    k.admit_items(12)?;
    let ty = format!("T{}", node.id.0);
    let clone = format!("{ty}_clone");
    for name in [ty.as_str(), clone.as_str(), NAMESPACE] {
        if name.len() > plan.symbol_limit as usize {
            return Err(E::SymbolMismatch);
        }
        k.ident(name)?;
    }
    let parts = [
        ("@TYPE@", ty.as_str()),
        ("@CLONE@", clone.as_str()),
        ("@APP_SHA@", app),
        ("OR", "||"),
    ];
    let mut files = Vec::new();
    files.try_reserve_exact(6).map_err(|_| E::Limit)?;
    let mut remaining = request.limits.artifact_bytes;
    let mut origins = k.copy(&request.origins)?;
    for (path, template, kind, role) in [
        (
            HEADER,
            include_str!("bool.hpp.in"),
            ArtifactKind::TargetSource,
            Some(MappingRole::Declaration),
        ),
        (
            SOURCE,
            include_str!("bool.cpp.in"),
            ArtifactKind::TargetSource,
            Some(MappingRole::GeneratedGlue),
        ),
        (
            "CMakeLists.txt",
            include_str!("CMakeLists.txt.in"),
            ArtifactKind::Manifest,
            None,
        ),
        (
            "cmake/LwyGeneratedCppConfig.cmake.in",
            include_str!("config.cmake.in"),
            ArtifactKind::Manifest,
            None,
        ),
        (
            "cmake/SelectedApp.cmake",
            include_str!("selected-app.cmake.in"),
            ArtifactKind::Manifest,
            None,
        ),
    ] {
        let (bytes, span) = expand(template, &parts, remaining, k)?;
        let file = artifact(
            path,
            bytes,
            kind,
            role.map(|_| node.origin),
            &mut remaining,
            k,
        )?;
        if let Some(role) = role {
            origins.mappings.try_reserve(1).map_err(|_| E::Limit)?;
            origins.mappings.push(GeneratedMapping {
                artifact: k.copy(&file.path)?,
                artifact_content: k.copy(&file.content)?,
                generated: span.ok_or(E::Encoding)?,
                origins: k.copy(&file.origin_ids)?,
                role,
            });
        }
        files.push(file);
    }
    k.limit_bytes(remaining);
    let map = k.key(&origins)?;
    files.push(artifact(
        "origins.json",
        map,
        ArtifactKind::OriginMap,
        None,
        &mut remaining,
        k,
    )?);
    let symbol = |name: String| EmittedSymbol {
        module: vec![NAMESPACE.into()],
        name,
        artifact: HEADER.into(),
    };
    let clone_target = symbol(clone);
    Ok(TargetTypesV1 {
        rendered: RenderedTypes {
            files,
            symbols: vec![
                TypeSymbol {
                    key: SymbolKey {
                        ty: node.id,
                        role: SymbolRole::Type,
                        member: None,
                    },
                    target: symbol(ty),
                },
                TypeSymbol {
                    key: SymbolKey {
                        ty: node.id,
                        role: SymbolRole::Clone,
                        member: None,
                    },
                    target: k.copy(&clone_target)?,
                },
            ],
            alias_symbols: vec![],
            helper_requirements: vec![],
            origins,
        },
        api: TargetTypeApiV1 {
            schema: "lwy.target-type-api".into(),
            major: 1,
            minor: 0,
            dialect: Dialect::Cpp,
            operations: vec![TypeOperationV1 {
                type_id: node.id,
                role: ValueOperationRoleV1::Clone,
                member: None,
                target: clone_target,
                signature: ConcreteTargetSignatureV1 {
                    context: TargetContextV1::Call,
                    parameters: vec![TargetParameterV1 {
                        r#type: TargetTypeRefV1::Graph(node.id),
                        ownership: Ownership::Borrow,
                    }],
                    returns: TargetTypeRefV1::Graph(node.id),
                    return_ownership: ReturnOwnership::Owned,
                    convention: TargetConventionV1::Leaf,
                },
                visibility: TargetVisibilityV1::Public,
                ownership: vec![Ownership::Borrow],
                return_ownership: ReturnOwnership::Owned,
            }],
            frames: vec![],
            requirements: vec![],
        },
    })
}

pub(in crate::semantic::render::cpp) fn validate_package<'a>(
    request: &TypeEmissionRequest,
    plan: &'a TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a str, E> {
    let revision = &plan.profile.revision;
    let profile_content = k.digest(include_bytes!("profile.txt"))?;
    if (revision.major, revision.minor, revision.patch) != (1, 0, 0)
        || !k
            .compare_bytes(revision.component.as_bytes(), b"lwy.cpp.ordinary-profile")?
            .is_eq()
        || !k.equal(&profile_content, &revision.content)?
    {
        return Err(E::RequestMismatch);
    }
    if !k
        .compare_bytes(plan.profile.id.as_bytes(), PROFILE.as_bytes())?
        .is_eq()
    {
        return Err(E::RequestMismatch);
    }
    package(request, plan, k)
}

// General Source profiles carry their independently selected full host revision.
// The Source bridge and private assembly bind that revision to original inputs;
// the ordinary Bool profile must not be substituted for it here.
pub(in crate::semantic::render::cpp) fn validate_generated_package<'a>(
    request: &TypeEmissionRequest,
    plan: &'a TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a str, E> {
    let revision = &plan.profile.revision;
    if plan.profile.id.is_empty()
        || revision.component.is_empty()
        || revision.major == 0
        || revision.content.0.len() != 64
    {
        return Err(E::RequestMismatch);
    }
    for byte in revision.content.0.bytes() {
        k.unit()?;
        if !byte.is_ascii_digit() && !(b'a'..=b'f').contains(&byte) {
            return Err(E::Encoding);
        }
    }
    package(request, plan, k)
}
fn package<'a>(
    request: &TypeEmissionRequest,
    plan: &'a TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a str, E> {
    let [app] = plan.dependencies.as_slice() else {
        return Err(E::RequestMismatch);
    };
    for (value, expected) in [
        (plan.package.identity.as_str(), "LwyGeneratedCpp"),
        (plan.package.version.as_str(), "0.1.0"),
        (plan.package.public_entry.as_str(), NAMESPACE),
        (app.identity.as_str(), "LwyAppCpp"),
        (app.version.as_str(), "0.1.0"),
        (app.public_entry.as_str(), "LwyApp::Cpp"),
    ] {
        if !k
            .compare_bytes(value.as_bytes(), expected.as_bytes())?
            .is_eq()
        {
            return Err(E::RequestMismatch);
        }
    }
    if plan.package.ecosystem != PackageEcosystemV1::Cmake
        || app.ecosystem != PackageEcosystemV1::Cmake
        || app.content.0.len() != 64
    {
        return Err(E::RequestMismatch);
    }
    for byte in app.content.0.bytes() {
        k.unit()?;
        if !(byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
            return Err(E::Encoding);
        }
    }
    let [module] = request.module_names.as_slice() else {
        return Err(E::ProjectionMismatch);
    };
    let [entry] = module.target.as_slice() else {
        return Err(E::ProjectionMismatch);
    };
    let [root] = plan.module_roots.as_slice() else {
        return Err(E::ProjectionMismatch);
    };
    if !k
        .compare_bytes(entry.as_bytes(), NAMESPACE.as_bytes())?
        .is_eq()
        || !k
            .compare_bytes(root.path.as_bytes(), b"include/lwy-generated")?
            .is_eq()
        || !k.equal(&root.module, &module.module)?
    {
        return Err(E::ProjectionMismatch);
    }
    Ok(&app.content.0)
}

pub(in crate::semantic::render::cpp) fn artifact(
    path: &str,
    bytes: Vec<u8>,
    kind: ArtifactKind,
    origin: Option<OriginId>,
    remaining: &mut u64,
    k: &mut Kernel<'_, '_>,
) -> Result<ArtifactFile, E> {
    *remaining = remaining.checked_sub(bytes.len() as u64).ok_or(E::Limit)?;
    k.path(path)?;
    Ok(ArtifactFile {
        path: path.into(),
        content: k.digest(&bytes)?,
        bytes,
        kind,
        media_type: if kind == ArtifactKind::OriginMap {
            "application/json"
        } else {
            "text/plain; charset=utf-8"
        }
        .into(),
        origin_ids: origin.into_iter().collect(),
    })
}

pub(in crate::semantic::render::cpp) fn expand(
    template: &str,
    parts: &[(&str, &str); 4],
    remaining: u64,
    k: &mut Kernel<'_, '_>,
) -> Result<(Vec<u8>, Option<ByteRange>), E> {
    // Templates are fixed and ASCII. Only the admitted decimal names and APP digest are inserted.
    let mut size = 0u64;
    let mut marks = [None; 2];
    let mut fragments = template.split('|');
    let mut next = || {
        fragments.next().map(|fragment| {
            parts
                .iter()
                .find(|(token, _)| *token == fragment)
                .map_or(fragment, |(_, value)| value)
        })
    };
    let mut pieces = Vec::new();
    for fragment in std::iter::from_fn(&mut next) {
        if let Some(index) = ["@BEGIN@", "@END@"]
            .iter()
            .position(|marker| *marker == fragment)
        {
            marks[index] = Some(size);
        } else {
            size = size.checked_add(fragment.len() as u64).ok_or(E::Limit)?;
            k.admit_items(1)?;
            pieces.try_reserve(1).map_err(|_| E::Limit)?;
            pieces.push(fragment);
        }
    }
    if size > remaining {
        return Err(E::Limit);
    }
    let mut buffer = k.buffer(size)?;
    for piece in pieces {
        k.append(&mut buffer, piece.as_bytes())?;
    }
    let span = match marks {
        [Some(start), Some(end)] if start < end => Some(ByteRange { start, end }),
        [None, None] => None,
        _ => return Err(E::Encoding),
    };
    Ok((k.finish(buffer)?, span))
}
