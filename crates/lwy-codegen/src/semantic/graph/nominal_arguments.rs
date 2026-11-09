//! Ordered nominal formals retain codec profiles without inventing graph types.
use super::CodecProfile;

/// One concrete nominal argument in original declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NominalArgumentV1 {
    /// Consume the next entry of the identity's type_arguments projection.
    Type,
    /// Consume the next entry of the identity's const_arguments projection.
    Length,
    /// Exact checked concrete codec profile; no runtime codec authority.
    Codec(CodecProfile),
}

pub(crate) fn nominal_arguments_valid(
    order: &[NominalArgumentV1],
    types: usize,
    lengths: usize,
) -> bool {
    let mut actual = (0, 0);
    for argument in order {
        match argument {
            NominalArgumentV1::Type => actual.0 += 1,
            NominalArgumentV1::Length => actual.1 += 1,
            NominalArgumentV1::Codec(_) => {}
        }
    }
    actual == (types, lengths)
}

pub(crate) fn same_nominal_formals(a: &[NominalArgumentV1], b: &[NominalArgumentV1]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            matches!(
                (a, b),
                (NominalArgumentV1::Type, NominalArgumentV1::Type)
                    | (NominalArgumentV1::Length, NominalArgumentV1::Length)
                    | (NominalArgumentV1::Codec(_), NominalArgumentV1::Codec(_))
            )
        })
}
