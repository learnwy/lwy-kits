//! Concrete storage IR borrowed from the shared checked graph, never runtime opcodes.
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{PreparedTargetTypeViewV1, SourceTargetWorkV1, TargetResourceReadErrorV1},
    validate::{RenderRejectCode, RenderRejected, ValidationIssue},
};

/// Scalars have explicit target storage; wide and floating values cannot silently
/// fall back to host Number or native math.
pub(super) enum ScalarStorage {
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
pub(super) fn scalar_storage(kind: ScalarKind) -> ScalarStorage {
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
pub(super) enum SumStorage {
    Option { value: TypeId },
    Nullable { value: TypeId },
    Presence { value: TypeId },
    Result { value: TypeId, error: TypeId },
    Outcome { value: TypeId, error: TypeId },
}
/// Ordinary storage owns an immutable typed root. Payloads contain typed child
/// handles; the IR never chooses native recursively owning arrays or objects.
pub(super) enum RootPayload<'a> {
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
    Callable(&'a Callable),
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
        tag: &'a str,
        cases: &'a [UnionCase],
    },
    Newtype {
        identity: &'a ConcreteTypeIdentity,
        underlying: TypeId,
    },
}
pub(super) enum AffineStorage {
    Task { value: TypeId, error: TypeId },
    Resource,
    Stream { element: TypeId, error: TypeId },
}
pub(super) enum StorageIr<'a> {
    Scalar(ScalarStorage),
    Root(RootPayload<'a>),
    /// Concrete affine envelope; host aliases do not duplicate its success guard.
    OwnedSum(SumStorage),
    /// Private firstBits/count/magnitude bigint and descending Boolean. The
    /// authenticated integer specialization and domain factory remain required.
    Range {
        integer: TypeId,
    },
    Affine {
        storage: AffineStorage,
        resource: Option<&'a RenderSymbolId>,
    },
    RuntimeToken {
        kind: RuntimeTokenKind,
        resource: Option<TypeId>,
    },
    Codec {
        value: TypeId,
        profile: CodecProfile,
    },
    Opaque {
        identity: &'a ConcreteTypeIdentity,
        role: OpaqueRole,
        arguments: &'a [TypeId],
        contract: &'a Revision,
    },
}
/// Declaration plan retains source identity, requested derives and private access
/// independently of the binding plan's expected output declaration records.
pub(super) struct TypeIr<'a> {
    pub id: TypeId,
    pub origin: OriginId,
    pub derives: &'a [Derive],
    pub storage: StorageIr<'a>,
}
fn envelope(sum: SumStorage, affine: bool) -> StorageIr<'static> {
    if affine {
        StorageIr::OwnedSum(sum)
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
        Callable(callable) => StorageIr::Root(RootPayload::Callable(callable)),
        Record { identity, fields } => StorageIr::Root(RootPayload::Record { identity, fields }),
        Enum { identity, cases } => StorageIr::Root(RootPayload::Enum { identity, cases }),
        Union {
            identity,
            tag,
            cases,
        } => StorageIr::Root(RootPayload::Union {
            identity,
            tag,
            cases,
        }),
        Newtype {
            identity,
            underlying,
        } => StorageIr::Root(RootPayload::Newtype {
            identity,
            underlying: *underlying,
        }),
        Task { success, error } => StorageIr::Affine {
            storage: AffineStorage::Task {
                value: *success,
                error: *error,
            },
            resource: None,
        },
        Resource(resource) => StorageIr::Affine {
            storage: AffineStorage::Resource,
            resource: Some(resource),
        },
        Stream { element, error } => StorageIr::Affine {
            storage: AffineStorage::Stream {
                element: *element,
                error: *error,
            },
            resource: None,
        },
        RuntimeToken { kind, resource } => StorageIr::RuntimeToken {
            kind: *kind,
            resource: *resource,
        },
        Codec { value, profile } => StorageIr::Codec {
            value: *value,
            profile: *profile,
        },
        LibraryOpaque {
            identity,
            role,
            arguments,
            representation_contract,
        } => StorageIr::Opaque {
            identity,
            role: *role,
            arguments,
            contract: representation_contract,
        },
    }
}
/// All graph definitions are visited under the original prepared Kernel. The
/// returned IR borrows checked metadata, so cancellation disposal is flat.
pub(super) fn type_ir<'a>(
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
pub(super) use checked::transform as type_ir_from_graph;
