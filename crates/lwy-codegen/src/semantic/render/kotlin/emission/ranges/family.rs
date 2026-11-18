use crate::semantic::render::kotlin::shape;
use crate::semantic::{graph::*, symbol::SymbolRole, target_types::*};

#[derive(Clone, Copy)]
pub(in crate::semantic::render::kotlin::emission) enum Args {
    None,
    One(TypeId),
    Two(TypeId, TypeId),
    Three(TypeId, TypeId, TypeId),
    Repeated(TypeId, u64),
}

impl Args {
    pub(in crate::semantic::render::kotlin::emission) fn types(
        self,
    ) -> impl Iterator<Item = TypeId> {
        let (fixed, repeat) = match self {
            Self::None => ([None; 3], None),
            Self::One(id) => ([Some(id), None, None], None),
            Self::Two(a, b) => ([Some(a), Some(b), None], None),
            Self::Three(a, b, c) => ([Some(a), Some(b), Some(c)], None),
            Self::Repeated(id, count) => ([None; 3], Some((id, count))),
        };
        fixed.into_iter().flatten().chain(
            repeat
                .into_iter()
                .flat_map(|(id, count)| std::iter::repeat_n(id, count as usize)),
        )
    }
}

#[derive(Clone, Copy)]
pub(in crate::semantic::render::kotlin::emission) enum Body {
    Sum {
        owner: &'static str,
        observation: &'static str,
        case: &'static str,
        payload: bool,
    },
    TupleMake,
    ListMake,
    ArrayMake,
    CollectionMake(&'static str),
    Range(super::range::Body),
    DebugLimitsMake,
    Receiver(&'static str),
}

#[derive(Clone, Copy)]
pub(in crate::semantic::render::kotlin::emission) struct Operation {
    pub suffix: &'static str,
    pub role: ValueOperationRoleV1,
    pub symbol: Option<SymbolRole>,
    pub member: Option<&'static str>,
    pub args: Args,
    pub result: TypeId,
    pub store: bool,
    pub verdict: Option<&'static str>,
    pub body: Body,
}

pub(in crate::semantic::render::kotlin::emission) fn operations(
    node: &TypeNode,
    index: Option<TypeId>,
    bool_type: Option<TypeId>,
    lookup_type: Option<TypeId>,
) -> [Option<Operation>; 6] {
    use ValueOperationRoleV1::{CaseMake, Make, Project, Update};
    let mut operations = [None; 6];
    let id = node.id;
    let make = |args, body, verdict| Operation {
        suffix: "_make",
        role: Make,
        symbol: Some(SymbolRole::Constructor),
        member: None,
        args,
        result: id,
        store: true,
        verdict,
        body,
    };
    let project = |suffix, member, args, result, method, verdict| Operation {
        suffix,
        role: Project,
        symbol: None,
        member: Some(member),
        args,
        result,
        store: false,
        verdict,
        body: Body::Receiver(method),
    };
    let case = |suffix, member, owner, observation, case, payload: Option<TypeId>| Operation {
        suffix,
        role: CaseMake,
        symbol: None,
        member: Some(member),
        args: payload.map_or(Args::None, Args::One),
        result: id,
        store: true,
        verdict: None,
        body: Body::Sum {
            owner,
            observation,
            case,
            payload: payload.is_some(),
        },
    };
    if let Some(sum) = shape::sum(&node.shape) {
        operations[0] = Some(make(
            Args::One(sum.child),
            Body::Sum {
                owner: sum.owner,
                observation: sum.observation,
                case: sum.payload,
                payload: true,
            },
            None,
        ));
        operations[1] = Some(case(
            "_empty",
            sum.empty,
            sum.owner,
            sum.observation,
            sum.empty,
            None,
        ));
        return operations;
    }
    let update = |suffix, member, args, verdict| Operation {
        suffix,
        role: Update,
        symbol: None,
        member: Some(member),
        args,
        result: id,
        store: false,
        verdict,
        body: Body::Receiver(member),
    };
    match &node.shape {
        TypeShape::Result { ok, error } => {
            operations[0] = Some(case(
                "_ok",
                "ok",
                "LOwnedResult",
                "LResult",
                "ok",
                Some(*ok),
            ));
            operations[1] = Some(case(
                "_error",
                "err",
                "LOwnedResult",
                "LResult",
                "error",
                Some(*error),
            ));
        }
        TypeShape::Outcome { success, error } => {
            let outcome = |suffix, member, variant, payload| {
                case(
                    suffix,
                    member,
                    "LOwnedOutcome",
                    "LOutcome",
                    variant,
                    payload,
                )
            };
            operations = [
                Some(outcome("_success", "success", "success", Some(*success))),
                Some(outcome("_failure", "failure", "failure", Some(*error))),
                Some(outcome("_denied", "denied", "Denied", None)),
                Some(outcome("_cancelled", "cancelled", "Cancelled", None)),
                Some(outcome("_deadline", "deadline", "Deadline", None)),
                Some(outcome("_unavailable", "unavailable", "Unavailable", None)),
            ];
        }
        TypeShape::Tuple(items) => {
            if let [first, second] = items.as_slice() {
                operations[0] = Some(make(Args::Two(*first, *second), Body::TupleMake, None));
                operations[1] = Some(project(
                    "_first",
                    "first",
                    Args::One(id),
                    *first,
                    "first",
                    None,
                ));
                operations[2] = Some(project(
                    "_second",
                    "second",
                    Args::One(id),
                    *second,
                    "second",
                    None,
                ));
            }
        }
        TypeShape::List(element) => {
            operations[0] = Some(make(Args::None, Body::ListMake, None));
            operations[1] = Some(Operation {
                suffix: "_append",
                role: Update,
                symbol: None,
                member: Some("append"),
                args: Args::Two(id, *element),
                result: id,
                store: false,
                verdict: None,
                body: Body::Receiver("append"),
            });
            operations[2] = index.map(|index| {
                project(
                    "_at",
                    "at",
                    Args::Two(id, index),
                    *element,
                    "at",
                    Some("Misuse"),
                )
            });
        }
        TypeShape::Array { element, length } => {
            operations[0] = Some(make(
                Args::Repeated(*element, *length),
                Body::ArrayMake,
                Some("Misuse"),
            ));
            operations[1] = index.map(|index| {
                project(
                    "_at",
                    "at",
                    Args::Two(id, index),
                    *element,
                    "at",
                    Some("Misuse"),
                )
            });
        }
        TypeShape::Map { key, value } => {
            operations[0] = Some(make(Args::None, Body::CollectionMake("emptyMap"), None));
            operations[1] = Some(update(
                "_put",
                "put",
                Args::Three(id, *key, *value),
                Some("learnwy.app.values.execution.SizeError"),
            ));
            operations[2] = Some(update(
                "_remove",
                "remove",
                Args::Two(id, *key),
                Some("learnwy.app.values.execution.SizeError"),
            ));
            operations[3] = bool_type.map(|result| {
                project(
                    "_contains",
                    "contains",
                    Args::Two(id, *key),
                    result,
                    "contains",
                    None,
                )
            });
            operations[4] = index.map(|index| {
                project(
                    "_key_at",
                    "keyAt",
                    Args::Two(id, index),
                    *key,
                    "keyAt",
                    Some("Misuse"),
                )
            });
            operations[5] = lookup_type.map(|result| {
                project("_get", "get", Args::Two(id, *key), result, "getOwned", None)
            });
        }
        TypeShape::Set(element) => {
            operations[0] = Some(make(Args::None, Body::CollectionMake("emptySet"), None));
            operations[1] = Some(update(
                "_insert",
                "insert",
                Args::Two(id, *element),
                Some("learnwy.app.values.execution.SizeError"),
            ));
            operations[2] = Some(update("_remove", "remove", Args::Two(id, *element), None));
            operations[3] = bool_type.map(|result| {
                project(
                    "_contains",
                    "contains",
                    Args::Two(id, *element),
                    result,
                    "contains",
                    None,
                )
            });
            operations[4] = index.map(|index| {
                project(
                    "_at",
                    "at",
                    Args::Two(id, index),
                    *element,
                    "at",
                    Some("Misuse"),
                )
            });
        }
        _ => {}
    }
    operations
}
