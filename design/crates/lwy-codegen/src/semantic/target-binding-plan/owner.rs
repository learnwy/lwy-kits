//! Private owned decoding reserves iterative disposal before any validation failure.
use super::{
    TargetBindingInputsV1, TargetBindingPlanV1, TargetBindingPreInputsV1, TargetBindingReadErrorV1,
    diagnostics::Context,
    semantic_inputs::SemanticInputs,
    validate::{PreparedCatalogue, validate_with_catalogue},
};
use crate::semantic::target_binding_plan::resolution::support::artifact::{MEDIA, insert_origin};
#[cfg(feature = "semantic-cpp")]
use crate::semantic::target_resource::ComposedBindingArtifact;
use crate::semantic::{
    symbol::{ArtifactFile, ArtifactKind},
    target_resource::{
        AdmittedProjectionSource, BindingPlanOrigin, PreparedProjectionSource,
        PreparedTargetTypeInputsV1, PreparedTargetTypesV1, SharedTypeOutput,
        VerifiedAssemblyArtifacts, wire::closed_wire::*,
    },
};
use std::sync::Arc;
#[cfg(test)]
pub(super) mod cleanup_observer;
pub(super) struct Owned<T: Wire> {
    pub(super) value: Option<T>,
    pub(super) cleanup: Cleanup,
    // Final read-only views borrow the original value and its reserved cleanup.
    retained: Option<Arc<Owned<T>>>,
    // Only a resolved final plan attaches admitted B storage.
    output: Option<SharedTypeOutput>,
}
impl<T: Wire> Owned<T> {
    pub(super) fn new(value: T, cleanup: Cleanup) -> Self {
        Self {
            value: Some(value),
            cleanup,
            retained: None,
            output: None,
        }
    }

    pub(super) fn get(&self) -> &T {
        let storage = self.retained.as_deref().unwrap_or(self);
        storage.value.as_ref().expect("live binding owner")
    }
    pub(super) fn get_mut(&mut self) -> &mut T {
        self.value.as_mut().expect("live binding owner")
    }
    pub(super) fn decode(
        bytes: &[u8],
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, TargetBindingReadErrorV1> {
        let (value, cleanup) = k.decode_with_cleanup::<T>(bytes)?;
        Ok(Self::new(value, cleanup))
    }
    pub(super) fn copy(
        value: &T,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, TargetBindingReadErrorV1> {
        let (value, cleanup) = k.materialize_with_cleanup(value)?;
        Ok(Self::new(value, cleanup))
    }
}
impl<T: Wire> Drop for Owned<T> {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() {
            #[cfg(test)]
            let _observation = cleanup_observer::begin(&value);
            value.discard(&mut self.cleanup);
        }
    }
}

/// Prepared plans use local ownership until a retained producer needs to share one.
#[expect(
    clippy::large_enum_variant,
    reason = "Local preparation keeps its existing inline owner and cleanup."
)]
pub(super) enum PreparedBindingPlan<'a> {
    Local(Owned<TargetBindingPlanV1>),
    Retained(RetainedBindingPlan<'a>),
}
impl<'a> PreparedBindingPlan<'a> {
    pub(super) fn retain(
        plan: Owned<TargetBindingPlanV1>,
        inputs: &SemanticInputs<'_>,
        facts: &'a TargetBindingPreInputsV1<'a>,
        types: &'a PreparedTargetTypeInputsV1<'a>,
        k: &mut Kernel<'_, '_>,
        context: &Context,
    ) -> Result<Self, TargetBindingReadErrorV1> {
        let source = types.projection_source(
            inputs.view.request,
            inputs.view.origins.table(),
            inputs.view.declarations,
        );
        let catalogue = PreparedCatalogue::prepare(plan.get(), inputs, facts, source, k, context)?;
        k.admit_items(1)?;
        k.unit()?;
        let storage = Arc::new(plan);
        let origin = BindingPlanOrigin::from_storage(Arc::clone(&storage));
        Ok(Self::Retained(RetainedBindingPlan {
            storage,
            origin,
            catalogue,
        }))
    }

    pub(super) fn get(&self) -> &TargetBindingPlanV1 {
        match self {
            Self::Local(plan) => plan.get(),
            Self::Retained(plan) => plan.storage.get(),
        }
    }

    pub(super) fn encode_artifact(
        &self,
        path: &str,
        k: &mut Kernel<'_, '_>,
    ) -> Result<ArtifactFile, TargetBindingReadErrorV1> {
        k.path(path)?;
        let plan = self.get();
        let bytes = k.key(plan)?;
        let content = k.digest(&bytes)?;
        let mut origins = Vec::new();
        for row in &plan.index {
            insert_origin(&mut origins, row.origin, k)?;
        }
        for instance in &plan.instances {
            for origin in &instance.origins {
                insert_origin(&mut origins, *origin, k)?;
            }
        }
        Ok(ArtifactFile {
            path: super::symbols::copy_text(path, k)?,
            kind: ArtifactKind::Resource,
            media_type: MEDIA.into(),
            bytes,
            content,
            origin_ids: origins,
        })
    }

    #[cfg(feature = "semantic-cpp")]
    pub(super) fn compose(
        &self,
        path: &str,
        k: &mut Kernel<'_, '_>,
    ) -> Result<ComposedBindingArtifact, TargetBindingReadErrorV1> {
        let file = self.encode_artifact(path, k)?;
        let origin = match self {
            Self::Local(_) => None,
            Self::Retained(plan) => Some(plan.origin.clone()),
        };
        Ok(ComposedBindingArtifact::new(file, origin))
    }

    pub(super) fn retained_for(
        &self,
        assembly: &PreparedTargetTypesV1,
    ) -> Option<&RetainedBindingPlan<'a>> {
        match self {
            Self::Retained(plan) if plan.matches(assembly) => Some(plan),
            _ => None,
        }
    }
}

/// The typed storage and the opaque composition identity name one Arc allocation.
pub(super) struct RetainedBindingPlan<'a> {
    storage: Arc<Owned<TargetBindingPlanV1>>,
    origin: BindingPlanOrigin,
    catalogue: PreparedCatalogue<'a>,
}
impl<'a> RetainedBindingPlan<'a> {
    pub(super) fn facts(&self) -> &'a TargetBindingPreInputsV1<'a> {
        self.catalogue.facts()
    }

    pub(super) fn projection_source(&self) -> Option<PreparedProjectionSource<'a>> {
        self.catalogue.projection_source()
    }

    pub(super) fn validate_final(
        &self,
        inputs: &TargetBindingInputsV1<'_>,
        admitted: Option<&AdmittedProjectionSource<'_>>,
        files: Option<&VerifiedAssemblyArtifacts<'_>>,
        k: &mut Kernel<'_, '_>,
        context: &Context,
    ) -> Result<(), TargetBindingReadErrorV1> {
        let plan = self.storage.get();
        validate_with_catalogue(plan, inputs, files, k, context, |semantic, k| {
            self.catalogue
                .validate_final(plan, semantic, admitted, k, context)
        })
    }

    pub(super) fn matches(&self, assembly: &PreparedTargetTypesV1) -> bool {
        assembly.has_binding_plan_origin(&self.origin)
    }

    pub(super) fn share(
        &self,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Owned<TargetBindingPlanV1>, TargetBindingReadErrorV1> {
        k.unit()?;
        Ok(Owned {
            value: None,
            cleanup: Cleanup::empty(),
            retained: Some(Arc::clone(&self.storage)),
            output: None,
        })
    }
}

/// Fully admitted immutable neutral plan; never a checked or executable capability.
pub struct ResolvedTargetBindingPlanV1 {
    pub(super) owned: Owned<super::TargetBindingPlanV1>,
    pub(super) terminal:
        std::cell::Cell<Option<crate::semantic::render_control::RenderControlStateV1>>,
}
impl ResolvedTargetBindingPlanV1 {
    pub(super) fn with_output(mut self, output: SharedTypeOutput) -> Self {
        self.owned.output = Some(output);
        self
    }

    pub(super) fn shared_output(&self) -> Option<&SharedTypeOutput> {
        self.owned.output.as_ref()
    }

    /// Borrow complete immutable metadata; no live source authority is granted.
    pub fn plan(&self) -> &super::TargetBindingPlanV1 {
        self.owned.get()
    }
    /// Recheck a live caller's control before exposing structural metadata.
    pub fn read(
        &self,
        control: &crate::semantic::render_control::SourceRenderControlV1<'_>,
    ) -> Result<&super::TargetBindingPlanV1, crate::semantic::render_control::SourceTypeRenderErrorV1>
    {
        use crate::semantic::render_control::*;
        let terminal = self.terminal.get();
        if let Some(state) = terminal {
            return match state {
                RenderControlStateV1::Cancelled => Err(SourceTypeRenderErrorV1::Cancelled),
                RenderControlStateV1::Invalidated => Err(SourceTypeRenderErrorV1::Invalidated),
                RenderControlStateV1::Continue => unreachable!("terminal control"),
            };
        }
        let observed = RenderWorkV1::new(*control, 1).and_then(|mut work| work.poll());
        match observed {
            Ok(()) => Ok(self.plan()),
            Err(SourceTypeRenderErrorV1::Cancelled) => {
                self.terminal.set(Some(RenderControlStateV1::Cancelled));
                Err(SourceTypeRenderErrorV1::Cancelled)
            }
            Err(SourceTypeRenderErrorV1::Invalidated) => {
                self.terminal.set(Some(RenderControlStateV1::Invalidated));
                Err(SourceTypeRenderErrorV1::Invalidated)
            }
            Err(error) => Err(error),
        }
    }
}
