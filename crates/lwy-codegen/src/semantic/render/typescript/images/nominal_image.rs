//! One nominal class recipe serves graph and admitted library images.
use super::tokens::Tokens;
use super::super::work::EmissionWork;
use crate::semantic::render_control::SourceTypeRenderErrorV1;

pub(in crate::semantic::render::typescript) fn ambient_header<'r, 'a>(
    tokens: &mut Tokens<'a>,
    name: &'a str,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("export declare class ", owner)?;
    tokens.identifier(name, owner)?;
    tokens.syntax("{private constructor();private readonly state:", owner)
}
pub(in crate::semantic::render::typescript) fn ambient_end<'r>(
    tokens: &mut Tokens<'_>,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax(";}\n", owner)
}
pub(in crate::semantic::render::typescript) fn runtime<'r, 'a>(
    tokens: &mut Tokens<'a>,
    name: &'a str,
    wrapper: &'a str,
    runtime: &'a str,
    values: &'a str,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("let ", owner)?;
    tokens.identifier(wrapper, owner)?;
    tokens.syntax(":", owner)?;
    tokens.identifier(runtime, owner)?;
    tokens.syntax(".NominalWrapperV1<", owner)?;
    tokens.identifier(name, owner)?;
    tokens.syntax(">;\nexport class ", owner)?;
    tokens.identifier(name, owner)?;
    tokens.syntax("{#root:", owner)?;
    tokens.identifier(values, owner)?;
    tokens.syntax(".Value<", owner)?;
    tokens.identifier(name, owner)?;
    tokens.syntax(">|undefined;private constructor(root:", owner)?;
    tokens.identifier(values, owner)?;
    tokens.syntax(".Value<", owner)?;
    tokens.identifier(name, owner)?;
    tokens.syntax(">){this.#root=root;}static{", owner)?;
    tokens.identifier(wrapper, owner)?;
    tokens.syntax("={adopt:(root)=>new ", owner)?;
    tokens.identifier(name, owner)?;
    tokens.syntax("(root),borrow:(value)=>typeof value===\"object\"&&value!==null&&#root in value?value.#root:undefined,take:(value)=>{if(typeof value!==\"object\"||value===null||!(#root in value))return undefined;const root=value.#root;value.#root=undefined;return root;}};}}\n", owner)
}
