//! Real typed fragment bytes retain provenance through one physical module file.
use super::*;
use crate::semantic::render::typescript::support::test_support::Continue;
use crate::semantic::render::typescript::text::*;
use crate::semantic::{
    render_control::*,
    target_resource::{SourceTargetWorkV1, wire::closed_wire::Cleanup},
    validate::*,
};

fn fragment(
    path: &str,
    name: &str,
    value: &str,
    origin: OriginId,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> ArtifactFile {
    let text = emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &[
                TypeScriptTokenV1::CompilerSyntax("export declare const "),
                TypeScriptTokenV1::Identifier(name),
                TypeScriptTokenV1::CompilerSyntax(":"),
                TypeScriptTokenV1::StringLiteral(value),
                TypeScriptTokenV1::CompilerSyntax(";\n"),
            ],
            origin,
        }],
        owner,
    )
    .unwrap();
    ArtifactFile {
        path: path.into(),
        content: owner.digest(&text.bytes).unwrap(),
        bytes: text.bytes,
        kind: ArtifactKind::Header,
        media_type: "text/typescript".into(),
        origin_ids: vec![origin],
    }
}

#[test]
fn joining_at_the_file_limit_updates_the_existing_digest_without_moving_its_spans() {
    let mut request = crate::semantic::render::typescript::text::tests::request();
    request.limits.artifact_files = 1;
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let first = fragment("module.d.ts", "first", "π", OriginId(1), &mut owner);
    let second = fragment("module.d.ts", "second", "🦀", OriginId(2), &mut owner);
    let first_length = first.bytes.len() as u64;
    let second_bytes = second.bytes.clone();
    let mut output = TypeDraft::empty(Cleanup::new(0).unwrap());
    super::super::type_artifact(&mut output, first, Some(OriginId(1)), &mut owner).unwrap();
    let prefix_span = output.read().rendered.origins.mappings[0].generated.clone();
    let placed = append_header(&mut output, second, &mut owner).unwrap();
    let result = output.read();
    let file = result
        .rendered
        .files
        .iter()
        .find(|file| file.path == "module.d.ts")
        .unwrap();
    assert_eq!(&file.bytes[placed.offset as usize..], second_bytes);
    assert_eq!(placed.offset, first_length);
    assert_eq!(file.content, owner.digest(&file.bytes).unwrap());
    assert_eq!(file.content, placed.content);
    assert_eq!(file.origin_ids, [OriginId(1), OriginId(2)]);
    let prefix = &result.rendered.origins.mappings[0];
    assert_eq!(prefix.generated, prefix_span);
    assert_eq!(prefix.artifact_content, file.content);
}

#[test]
fn a_folded_path_collision_cannot_append_to_a_different_physical_module() {
    let request = crate::semantic::render::typescript::text::tests::request();
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let first = fragment("module.d.ts", "first", "π", OriginId(1), &mut owner);
    let second = fragment("Module.d.ts", "second", "🦀", OriginId(2), &mut owner);
    let original = first.bytes.clone();
    let mut output = TypeDraft::empty(Cleanup::new(0).unwrap());
    super::super::type_artifact(&mut output, first, Some(OriginId(1)), &mut owner).unwrap();
    assert!(matches!(
        append_header(&mut output, second, &mut owner),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::NameCollision,
            ..
        }))
    ));
    assert_eq!(output.read().rendered.files[0].bytes, original);
}

#[test]
fn appending_counts_the_whole_joined_file_against_the_original_byte_ceiling() {
    let mut request = crate::semantic::render::typescript::text::tests::request();
    request.limits.artifact_bytes = 70;
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let first = fragment(
        "module.d.ts",
        "first",
        "longer_first_payload",
        OriginId(1),
        &mut owner,
    );
    let second = fragment(
        "module.d.ts",
        "second",
        "longer_second_payload",
        OriginId(2),
        &mut owner,
    );
    assert!(
        first.bytes.len() as u64 <= request.limits.artifact_bytes
            && second.bytes.len() as u64 <= request.limits.artifact_bytes
    );
    assert!(first.bytes.len() as u64 + second.bytes.len() as u64 > request.limits.artifact_bytes);
    let original = first.bytes.clone();
    let mut output = TypeDraft::empty(Cleanup::new(0).unwrap());
    // Mapping metadata itself uses the original artifact-byte ceiling too. This
    // test isolates file adoption, so no unrelated mapping allocation is needed.
    super::super::type_artifact(&mut output, first, None, &mut owner).unwrap();
    assert!(matches!(
        append_header(&mut output, second, &mut owner),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::Limit,
            ..
        }))
    ));
    assert_eq!(output.read().rendered.files[0].bytes, original);
}
