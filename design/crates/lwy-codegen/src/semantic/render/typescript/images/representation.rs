//! Concrete storage IR borrowed from the shared checked graph, never runtime opcodes.
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{PreparedTargetTypeViewV1, SourceTargetWorkV1, TargetResourceReadErrorV1},
    validate::{RenderRejectCode, RenderRejected, ValidationIssue},
};

/// Scalars have explicit target storage; wide and floating values cannot silently
/// fall back to host Number or native math.
pub(in crate::semantic::render::typescript) enum ScalarStorage {
    Boolean,
    UnitToken,
    Uninhabited,
    CheckedNumber(ScalarKind),
    CheckedBigInt(ScalarKind),
    Binary32Bits,
    Binary64Words,
    LimbRoot,
    DecimalRoot,
    Utf8Root,
    OctetRoot,
    RegexRoot,
    DurationNanos,
    JsonRoot,
}
pub(in crate::semantic::render::typescript) fn scalar_storage(kind: ScalarKind) -> ScalarStorage {
    use ScalarKind::*;
    match kind {
        Bool => ScalarStorage::Boolean,
        Unit => ScalarStorage::UnitToken,
        Never => ScalarStorage::Uninhabited,
        Int8 | Int16 | Int32 | UInt8 | UInt16 | UInt32 | Scalar => {
            ScalarStorage::CheckedNumber(kind)
        }
        Int64 | UInt64 => ScalarStorage::CheckedBigInt(kind),
        Float32 => ScalarStorage::Binary32Bits,
        Float64 => ScalarStorage::Binary64Words,
        BigInt => ScalarStorage::LimbRoot,
        Decimal => ScalarStorage::DecimalRoot,
        String => ScalarStorage::Utf8Root,
        Bytes => ScalarStorage::OctetRoot,
        Regex => ScalarStorage::RegexRoot,
        Duration => ScalarStorage::DurationNanos,
        Json => ScalarStorage::JsonRoot,
    }
}
/// Sum tags are closed typed cases, not arbitrary JS property maps.
pub(in crate::semantic::render::typescript) enum SumStorage {
    Option { value: TypeId },
    Nullable { value: TypeId },
    Presence { value: TypeId },
    Result { value: TypeId, error: TypeId },
    Outcome { value: TypeId, error: TypeId },
}
/// Ordinary storage owns an immutable typed root. Payloads contain typed child
/// handles; the IR never chooses native recursively owning arrays or objects.
pub(in crate::semantic::render::typescript) enum RootPayload<'a> {
    Tuple(&'a [TypeId]),
    Array {
        element: TypeId,
        length: u64,
    },
    List(TypeId),
    Map {
        key: TypeId,
        value: TypeId,
    },
    Set(TypeId),
    Sum(SumStorage),
    Callable(#[cfg(test)] &'a Callable),
    Record {
        identity: &'a ConcreteTypeIdentity,
        fields: &'a [RenderedField],
    },
    Enum {
        identity: &'a ConcreteTypeIdentity,
        cases: &'a [EnumCase],
    },
    Union {
        identity: &'a ConcreteTypeIdentity,
        cases: &'a [UnionCase],
    },
    Newtype {
        identity: &'a ConcreteTypeIdentity,
        underlying: TypeId,
    },
}
#[cfg(test)]
pub(in crate::semantic::render::typescript) enum AffineStorage {
    Task { value: TypeId, error: TypeId },
    Resource,
    Stream { element: TypeId, error: TypeId },
}
pub(in crate::semantic::render::typescript) enum StorageIr<'a> {
    Scalar(ScalarStorage),
    Root(RootPayload<'a>),
    /// Concrete affine envelope; host aliases do not duplicate its success guard.
    OwnedSum(#[cfg(test)] SumStorage),
    /// Private firstBits/count/magnitude bigint and descending Boolean. The
    /// authenticated integer specialization and domain factory remain required.
    Range {
        integer: TypeId,
    },
    Affine {
        #[cfg(test)]
        storage: AffineStorage,
    },
    RuntimeToken {
        #[cfg(test)]
        resource: Option<TypeId>,
    },
    Codec {
        value: TypeId,
        profile: CodecProfile,
    },
    Opaque {
        #[cfg(test)]
        role: OpaqueRole,
        #[cfg(test)]
        arguments: &'a [TypeId],
    },
}
/// Declaration plan retains source identity and private access
/// independently of the binding plan's expected output declaration records.
pub(in crate::semantic::render::typescript) struct TypeIr<'a> {
    pub id: TypeId,
    pub origin: OriginId,
    pub storage: StorageIr<'a>,
}
fn envelope(sum: SumStorage, affine: bool) -> StorageIr<'static> {
    if affine {
        StorageIr::OwnedSum(
            #[cfg(test)]
            sum,
        )
    } else {
        StorageIr::Root(RootPayload::Sum(sum))
    }
}
fn storage(shape: &TypeShape, affine: bool) -> StorageIr<'_> {
    use TypeShape::*;
    match shape {
        Scalar(kind) => StorageIr::Scalar(scalar_storage(*kind)),
        Tuple(elements) if elements.is_empty() => StorageIr::Scalar(ScalarStorage::UnitToken),
        Tuple(elements) => StorageIr::Root(RootPayload::Tuple(elements)),
        Array { element, length } => StorageIr::Root(RootPayload::Array {
            element: *element,
            length: *length,
        }),
        List(element) => StorageIr::Root(RootPayload::List(*element)),
        Map { key, value } => StorageIr::Root(RootPayload::Map {
            key: *key,
            value: *value,
        }),
        Set(element) => StorageIr::Root(RootPayload::Set(*element)),
        Option(value) => envelope(SumStorage::Option { value: *value }, affine),
        Nullable(value) => {
            StorageIr::Root(RootPayload::Sum(SumStorage::Nullable { value: *value }))
        }
        Presence(value) => {
            StorageIr::Root(RootPayload::Sum(SumStorage::Presence { value: *value }))
        }
        Result { ok, error } => envelope(
            SumStorage::Result {
                value: *ok,
                error: *error,
            },
            affine,
        ),
        Outcome { success, error } => envelope(
            SumStorage::Outcome {
                value: *success,
                error: *error,
            },
            affine,
        ),
        Range(integer) => StorageIr::Range { integer: *integer },
        Callable(_callable) => StorageIr::Root(RootPayload::Callable(
            #[cfg(test)]
            _callable,
        )),
        Record { identity, fields } => StorageIr::Root(RootPayload::Record { identity, fields }),
        Enum { identity, cases } => StorageIr::Root(RootPayload::Enum { identity, cases }),
        Union {
            identity, cases, ..
        } => StorageIr::Root(RootPayload::Union { identity, cases }),
        Newtype {
            identity,
            underlying,
        } => StorageIr::Root(RootPayload::Newtype {
            identity,
            underlying: *underlying,
        }),
        Task {
            success: _success,
            error: _error,
        } => StorageIr::Affine {
            #[cfg(test)]
            storage: AffineStorage::Task {
                value: *_success,
                error: *_error,
            },
        },
        Resource(_) => StorageIr::Affine {
            #[cfg(test)]
            storage: AffineStorage::Resource,
        },
        Stream {
            element: _element,
            error: _error,
        } => StorageIr::Affine {
            #[cfg(test)]
            storage: AffineStorage::Stream {
                element: *_element,
                error: *_error,
            },
        },
        RuntimeToken {
            resource: _resource,
            ..
        } => StorageIr::RuntimeToken {
            #[cfg(test)]
            resource: *_resource,
        },
        Codec { value, profile } => StorageIr::Codec {
            value: *value,
            profile: *profile,
        },
        LibraryOpaque {
            role: _role,
            arguments: _arguments,
            ..
        } => StorageIr::Opaque {
            #[cfg(test)]
            role: *_role,
            #[cfg(test)]
            arguments: _arguments,
        },
    }
}
/// All graph definitions are visited under the original prepared Kernel. The
/// returned IR borrows checked metadata, so cancellation disposal is flat.
pub(in crate::semantic::render::typescript) fn type_ir<'a>(
    view: &'a PreparedTargetTypeViewV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<TypeIr<'a>>, SourceTypeRenderErrorV1> {
    view.with_checked_graph(
        owner,
        checked::transform,
        |error: TargetResourceReadErrorV1| RenderRejected {
            code: if error == TargetResourceReadErrorV1::Limit {
                RenderRejectCode::Limit
            } else {
                RenderRejectCode::ContractMismatch
            },
            issue: ValidationIssue::Kind,
            diagnostics: vec![],
        },
    )
}
#[cfg(test)]
mod tests;
mod checked;
#[cfg(test)]
pub(in crate::semantic::render::typescript) use checked::transform as type_ir_from_graph;
