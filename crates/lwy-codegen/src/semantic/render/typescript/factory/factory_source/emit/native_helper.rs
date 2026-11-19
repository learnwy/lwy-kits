//! Fixed native adapters bind original families and preserve their semantic result.
use crate::semantic::render::typescript::factory::factory_source::{model::*, syntax::rejected};
use crate::semantic::render::typescript::{
    family_source::{self, RepresentationUse as U},
    native_members::NativeRecipe as N,
    signature_plan::ReferencePlan as R,
    tokens::Tokens,
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
};
pub(in crate::semantic::render::typescript::factory::factory_source) fn emit<'a, 'f: 'a>(
    t: &mut Tokens<'a>,
    input: &FactoryInput<'a, 'f>,
    index: usize,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let Some(plan) = input.native_members.get(index) else {
        return w.reject(rejected(E::MissingReference));
    };
    let f = input.families;
    match plan.recipe {
        N::Hash { .. } => hash(t, plan.receiver, f, w),
        N::Compare { order } => {
            t.syntax("(()=>{const sourceOrder=binder.sourceOrder(", w)?;
            family_source::image_binding(t, order, f, w)?;
            t.syntax(");if(sourceOrder.kind===\"err\")return sourceOrder;return sourceOrder.value.compare(",w)?;
            family_source::image_representation(
                t,
                R::Graph(plan.receiver),
                f,
                U::SelectedValue,
                w,
            )?;
            t.syntax(");})()", w)
        }
        N::Debug {
            limits,
            text,
            error,
            result,
        } => {
            t.syntax("(()=>{const sourceDebug=binder.sourceDebug({limits:", w)?;
            family_source::image_binding(t, limits, f, w)?;
            t.syntax(",sizeError:", w)?;
            family_source::image_binding(t, error, f, w)?;
            t.syntax(",text:", w)?;
            family_source::image_representation(t, text, f, U::SelectedValue, w)?;
            t.syntax(",result:", w)?;
            family_source::image_binding(t, result, f, w)?;
            t.syntax("});if(sourceDebug.kind===\"err\")return sourceDebug;", w)?;
            family_source::debug_grants(t, f, w)?;
            t.syntax("return sourceDebug.value.debug(", w)?;
            family_source::image_representation(
                t,
                R::Graph(plan.receiver),
                f,
                U::SelectedValue,
                w,
            )?;
            t.syntax(",{nominals:[", w)?;
            family_source::debug_list(t, f, w)?;
            t.syntax("]});})()", w)
        }
        N::OptionalProject { .. } | N::ResultProject { .. } => {
            crate::semantic::render::typescript::native_types::qualified(
                t,
                input.imports.values_namespace,
                "ok",
                w,
            )?;
            t.syntax("(", w)?;
            family_source::image_binding(t, R::Graph(plan.receiver), f, w)?;
            t.syntax(".project)", w)
        }
        N::Tag { ordinal } => {
            t.syntax("binder.caseIndex(", w)?;
            family_source::image_binding(t, R::Graph(plan.receiver), f, w)?;
            t.syntax(",", w)?;
            family_source::image_binding(t, ordinal, f, w)?;
            t.syntax(")", w)
        }
    }
}

pub(in crate::semantic::render::typescript) fn hash<'a>(
    t: &mut Tokens<'a>,
    receiver: crate::semantic::graph::TypeId,
    families: &family_source::FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    t.syntax("(()=>{const protocol=binder.protocol(", w)?;
    family_source::image_representation(t, R::Graph(receiver), families, U::SelectedValue, w)?;
    t.syntax(");if(protocol.kind===\"err\")return protocol;return protocol.value.hashContribution();})()",w)
}
