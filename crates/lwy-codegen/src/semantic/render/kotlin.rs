//! Ordinary Kotlin/JVM 17 source and library recipe over the public APP Core API.
mod debug_support;
mod driver;
mod emission;
mod emission_ir;
mod package;
mod shape;
mod text;

pub use debug_support::{KotlinRangeDebugPortApprovalV1, KotlinRangeDebugSupportV1};
pub use driver::{
    render_kotlin_emission_with_work_v1, render_kotlin_factory_types_with_work_v1,
    render_kotlin_range_debug_v1, render_kotlin_range_v1, render_kotlin_v1,
};
pub use emission_ir::{
    KotlinCallableArgumentV1, KotlinCallableOwnerV1, KotlinConstructionInputV1,
    KotlinConstructionStageV1, KotlinConstructionV1, KotlinContextV1, KotlinOperationViewV1,
    KotlinOwnerFieldV1, KotlinResultV1, KotlinTargetEmissionV1, KotlinValueOwnerV1,
};
pub use package::KotlinFactoryTypesInputV1;
