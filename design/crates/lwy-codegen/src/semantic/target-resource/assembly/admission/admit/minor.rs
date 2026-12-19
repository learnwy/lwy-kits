use super::*;
pub(in crate::semantic::target_resource) fn expected_minor(
    api: &TargetTypeApiV1,
    has_hash: bool,
    k: &mut Kernel<'_, '_>,
) -> Result<u32, E> {
    let mut value = false;
    for operation in &api.operations {
        k.unit()?;
        value |= operation.role == ValueOperationRoleV1::CodecValue;
    }
    Ok(if value {
        2
    } else if has_hash {
        1
    } else {
        0
    })
}
pub(in crate::semantic::target_resource) fn limits(limits: &RenderLimits) -> Result<(), E> {
    if limits.type_nodes == 0
        || limits.artifact_files == 0
        || limits.artifact_bytes == 0
        || limits.steps == 0
    {
        Err(E::Limit)
    } else {
        Ok(())
    }
}
