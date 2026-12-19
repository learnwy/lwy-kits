//! One whole-output byte/file/path policy for new artifacts and same-module headers.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum Destination {
    NewArtifact,
    #[cfg(test)]
    HeaderFragment,
}

pub(super) fn destination<'r>(
    output: &TypeDraft,
    file: &ArtifactFile,
    mode: Destination,
    owner: &mut impl EmissionWork<'r>,
) -> Result<Option<usize>, SourceTypeRenderErrorV1> {
    let request = owner.request();
    let files = &output.read().rendered.files;
    // New-artifact callers retain their original file-limit error precedence.
    if matches!(mode, Destination::NewArtifact)
        && files.len() as u64 >= u64::from(request.limits.artifact_files)
    {
        return owner.reject(rejected(E::Limit));
    }
    let mut bytes = file.bytes.len() as u64;
    let mut selected = None;
    for (index, previous) in files.iter().enumerate() {
        owner.unit()?;
        let Some(total) = bytes.checked_add(previous.bytes.len() as u64) else {
            return owner.reject(rejected(E::Limit));
        };
        bytes = total;
        let same = owner
            .with_wire(
                request,
                |k| {
                    let previous_key = k.path_key(&previous.path)?;
                    let next_key = k.path_key(&file.path)?;
                    k.compare_bytes(&previous_key, &next_key)
                        .map_err(|_| E::Limit)
                },
                rejected,
            )?
            .is_eq();
        if !same {
            continue;
        }
        if matches!(mode, Destination::NewArtifact)
            || !owner
                .compare_bytes(previous.path.as_bytes(), file.path.as_bytes())?
                .is_eq()
            || selected.is_some()
        {
            return owner.reject(rejected(E::SymbolMismatch));
        }
        if previous.kind != ArtifactKind::Header || file.kind != ArtifactKind::Header {
            return owner.reject(rejected(E::SymbolMismatch));
        }
        selected = Some(index);
    }
    if bytes > request.limits.artifact_bytes {
        return owner.reject(rejected(E::Limit));
    }
    if selected.is_none() && files.len() as u64 >= u64::from(request.limits.artifact_files) {
        return owner.reject(rejected(E::Limit));
    }
    Ok(selected)
}
