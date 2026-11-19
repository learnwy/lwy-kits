use super::*;
#[test]
fn non_value_readback_needs_external_context_and_rejects_consistent_candidate_b() {
    let fixture = HashFixture::new();
    let resource = fixture.assemble(&fixture.approved).unwrap();
    assert!(
        std::str::from_utf8(&resource.bytes)
            .unwrap()
            .contains("internal_hasher_borrow")
    );
    let expected = admission(
        &resource,
        fixture.projection.binding.clone(),
        fixture.request.limits.clone(),
    );
    let bundle = Bundle(fixture.types.rendered.files.clone());
    assert!(matches!(
        read_target_type_resource_v1(&resource.bytes, &expected, &bundle),
        Err(TargetResourceReadErrorV1::Encoding)
    ));
    fixture.with_input(&fixture.approved, |input, _, _| {
        let external = TargetResourceAdmissionWithInternalHasherV1 {
            base: &expected,
            internal_hasher: input,
        };
        let reopened =
            read_target_type_resource_with_internal_hasher_v1(&resource.bytes, &external, &bundle)
                .unwrap();
        let id = reopened
            .resolve(&fixture.types.api.operations[0].signature.parameters[1].r#type)
            .unwrap();
        assert!(matches!(
            reopened.definition(id).unwrap().body,
            DefinitionBodyV1::InternalHasherBorrow { .. }
        ));
    });
    let mut changed = HashFixture::new();
    changed.approved = revision("representation-B");
    let candidate = changed.assemble(&changed.approved).unwrap();
    let candidate_admission = admission(
        &candidate,
        fixture.projection.binding.clone(),
        fixture.request.limits.clone(),
    );
    fixture.with_input(&fixture.approved, |input, _, _| {
        assert!(
            read_target_type_resource_with_internal_hasher_v1(
                &candidate.bytes,
                &TargetResourceAdmissionWithInternalHasherV1 {
                    base: &candidate_admission,
                    internal_hasher: input
                },
                &bundle
            )
            .is_err()
        );
    });
}
#[test]
fn strict_minor_body_pairing_and_four_field_wire_arity() {
    let fixture = HashFixture::new();
    let resource = fixture.assemble(&fixture.approved).unwrap();
    fixture.with_input(&fixture.approved, |input, _, _| {
        let original: serde_json::Value = serde_json::from_slice(&resource.bytes).unwrap();
        for mutation in 0..9 {
            let mut value = original.clone();
            match mutation {
                0 => value["minor"] = serde_json::Value::String("0".into()),
                1 => value["minor"] = serde_json::Value::String("2".into()),
                2 | 3 => {
                    let body = value["definitions"]
                        .as_array_mut()
                        .unwrap()
                        .iter_mut()
                        .find(|d| d["body"]["tag"] == "internal_hasher_borrow")
                        .unwrap();
                    let fields = body["body"]["fields"].as_array_mut().unwrap();
                    if mutation == 2 {
                        fields.pop();
                    } else {
                        fields.push(serde_json::Value::Null);
                    }
                }
                5 | 6 | 7 | 8 => {
                    let body = value["definitions"]
                        .as_array_mut()
                        .unwrap()
                        .iter_mut()
                        .find(|d| d["body"]["tag"] == "internal_hasher_borrow")
                        .unwrap();
                    match mutation {
                        5 => body["body"]["fields"][1] = serde_json::Value::String("999".into()),
                        6 => {
                            body["body"]["fields"][2]["content"] =
                                serde_json::Value::String(digest(b"different representation").0)
                        }
                        7 => {
                            body["body"]["fields"][3]["symbol"] =
                                serde_json::Value::String("differentIssuer".into())
                        }
                        _ => body["id"] = serde_json::Value::String("999".into()),
                    }
                }
                _ => {
                    value["definitions"]
                        .as_array_mut()
                        .unwrap()
                        .retain(|d| d["body"]["tag"] != "internal_hasher_borrow");
                }
            }
            let mut changed = resource.clone();
            changed.bytes = serde_json::to_vec(&value).unwrap();
            changed.content = digest(&changed.bytes);
            let expected = admission(
                &changed,
                fixture.projection.binding.clone(),
                fixture.request.limits.clone(),
            );
            assert!(
                read_target_type_resource_with_internal_hasher_v1(
                    &changed.bytes,
                    &TargetResourceAdmissionWithInternalHasherV1 {
                        base: &expected,
                        internal_hasher: input
                    },
                    &Bundle(fixture.types.rendered.files.clone())
                )
                .is_err(),
                "mutation {mutation}"
            );
        }
    });
}
#[test]
fn no_hash_none_preserves_exact_legacy_minor_zero_bytes() {
    let (request, types, projection) = fixture(None);
    let original = target_type_resource_v1(&request, &types, &projection).unwrap();
    let structural = composition_options(&request, &projection);
    let inputs = TargetResourceInputsV1 {
        declarations: projection.declarations.clone(),
        support_types: vec![],
    };
    let options = TargetTypeAssemblyOptionsV1 {
        structural: &structural,
        binding: &projection.binding,
        resource_inputs: &inputs,
        internal_hasher: None,
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let prepared = prepare_target_types_with_work_v1(
        &request,
        &types,
        &projection,
        &options,
        &validation,
        &mut owner,
    )
    .unwrap();
    let view = prepared.read_with_work(&mut owner).unwrap();
    assert_eq!(
        view.artifacts.get(&view.resource_artifact.path).unwrap(),
        original.bytes
    );
}
