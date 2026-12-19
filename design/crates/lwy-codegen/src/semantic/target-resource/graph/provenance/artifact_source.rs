//! Live source assembly never calls the external fresh-reader bundle callback.
use super::super::super::{TargetArtifactBytesV1, TargetResourceReadErrorV1 as E, kernel::Kernel};
use crate::semantic::symbol::ArtifactFile;
pub(in crate::semantic::target_resource) enum ArtifactSource<'a> {
    External(&'a dyn TargetArtifactBytesV1),
    Owned(&'a [ArtifactFile]),
}
impl ArtifactSource<'_> {
    pub(in crate::semantic::target_resource) fn get<'a>(
        &'a self,
        path: &str,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Option<&'a [u8]>, E> {
        match self {
            Self::External(bundle) => Ok(bundle.get(path)),
            Self::Owned(files) => {
                for file in *files {
                    k.unit()?;
                    if k.work
                        .compare_bytes(file.path.as_bytes(), path.as_bytes())
                        .map_err(|_| E::Limit)?
                        .is_eq()
                    {
                        return Ok(Some(&file.bytes));
                    }
                }
                Ok(None)
            }
        }
    }
}
