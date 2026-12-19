use super::*;
pub(in crate::semantic::render::typescript::factory::factory_source) fn span(
    label: u32,
    spans: &[TypeScriptMarkedSpanV1],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ByteRange, SourceTypeRenderErrorV1> {
    for candidate in spans {
        owner.unit()?;
        if candidate.label == label {
            return Ok(ByteRange {
                start: candidate.span.start,
                end: candidate.span.end,
            });
        }
    }
    owner.reject(rejected(E::SymbolMismatch))
}
pub(in crate::semantic::render::typescript::factory::factory_source) fn actual_declaration(
    target: &TargetSymbol,
    path: &String,
    origin: OriginId,
    kind: GeneratedBodyDeclarationKindV1,
    label: u32,
    spans: &[TypeScriptMarkedSpanV1],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<GeneratedBodyDeclarationV1, SourceTypeRenderErrorV1> {
    let span = span(label, spans, owner)?;
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            Ok(GeneratedBodyDeclarationV1 {
                target: k.copy(target)?,
                emitted: EmittedSymbol {
                    module: k.copy(&target.module)?,
                    name: k.copy(&target.name)?,
                    artifact: k.copy(path)?,
                },
                span,
                origin,
                visibility: if kind == GeneratedBodyDeclarationKindV1::FactoryExport {
                    TargetVisibilityV1::Public
                } else {
                    TargetVisibilityV1::OwnerModule
                },
                kind,
            })
        },
        rejected,
    )
}
