use super::super::super::{
    BindingEntrySignatureV1, BindingParameterV1, BindingReturnV1, ConcreteBindingKeyV1,
};
use super::*;

pub(super) enum Entry {
    Binding {
        leaf: String,
        key: Owned<ConcreteBindingKeyV1>,
        role: super::super::super::BindingRoleKindV1,
    },
    TypeOperation {
        type_id: TypeId,
        role: ValueOperationRoleV1,
        member: Option<String>,
    },
}
impl Entry {
    pub(super) fn view(&self) -> GeneratedBodyEntryV1<'_> {
        match self {
            Self::Binding { leaf, key, role } => GeneratedBodyEntryV1::Binding {
                leaf,
                key: key.get(),
                role: *role,
            },
            Self::TypeOperation {
                type_id,
                role,
                member,
            } => GeneratedBodyEntryV1::TypeOperation {
                type_id: *type_id,
                role: *role,
                member: member.as_deref(),
            },
        }
    }
    pub(super) fn copy(input: GeneratedBodyEntryV1<'_>, k: &mut Kernel<'_, '_>) -> Result<Self, E> {
        Ok(match input {
            GeneratedBodyEntryV1::Binding { leaf, key, role } => Self::Binding {
                leaf: super::super::super::symbols::copy_text(leaf, k)?,
                key: Owned::copy(key, k)?,
                role,
            },
            GeneratedBodyEntryV1::TypeOperation {
                type_id,
                role,
                member,
            } => Self::TypeOperation {
                type_id,
                role,
                member: match member {
                    Some(value) => Some(super::super::super::symbols::copy_text(value, k)?),
                    None => None,
                },
            },
        })
    }
}
pub(super) enum Signature {
    Binding(Owned<BindingEntrySignatureV1>),
    TypeOperation(Owned<ConcreteTargetSignatureV1>),
}
impl Signature {
    pub(super) fn view(&self) -> GeneratedBodySignatureV1<'_> {
        match self {
            Self::Binding(v) => GeneratedBodySignatureV1::Binding(v.get()),
            Self::TypeOperation(v) => GeneratedBodySignatureV1::TypeOperation(v.get()),
        }
    }
    pub(super) fn copy(
        input: GeneratedBodySignatureV1<'_>,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        Ok(match input {
            GeneratedBodySignatureV1::Binding(v) => Self::Binding(Owned::copy(v, k)?),
            GeneratedBodySignatureV1::TypeOperation(v) => Self::TypeOperation(Owned::copy(v, k)?),
        })
    }
}
pub(super) enum Value {
    BindingParameter(Owned<BindingParameterV1>),
    BindingReturn(Owned<BindingReturnV1>),
    TypeParameter(Owned<TargetParameterV1>),
    TypeReturn(Owned<TargetTypeRefV1>, ReturnOwnership),
}
impl Value {
    pub(super) fn view(&self) -> GeneratedBodyValueV1<'_> {
        match self {
            Self::BindingParameter(v) => GeneratedBodyValueV1::BindingParameter(v.get()),
            Self::BindingReturn(v) => GeneratedBodyValueV1::BindingReturn(v.get()),
            Self::TypeParameter(v) => GeneratedBodyValueV1::TypeParameter(v.get()),
            Self::TypeReturn(v, ownership) => GeneratedBodyValueV1::TypeReturn {
                r#type: v.get(),
                ownership: *ownership,
            },
        }
    }
    pub(super) fn copy(input: GeneratedBodyValueV1<'_>, k: &mut Kernel<'_, '_>) -> Result<Self, E> {
        Ok(match input {
            GeneratedBodyValueV1::BindingParameter(v) => Self::BindingParameter(Owned::copy(v, k)?),
            GeneratedBodyValueV1::BindingReturn(v) => Self::BindingReturn(Owned::copy(v, k)?),
            GeneratedBodyValueV1::TypeParameter(v) => Self::TypeParameter(Owned::copy(v, k)?),
            GeneratedBodyValueV1::TypeReturn { r#type, ownership } => {
                Self::TypeReturn(Owned::copy(r#type, k)?, ownership)
            }
        })
    }
}
