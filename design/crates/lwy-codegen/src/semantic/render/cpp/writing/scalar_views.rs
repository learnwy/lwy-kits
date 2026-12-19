use crate::semantic::render::cpp::{graph::graph_model::Schema, writing::text::Text};
use crate::semantic::{
    graph::*,
    request::*,
    symbol::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};
pub(in crate::semantic::render::cpp) struct ScalarDeclaration {
    pub(in crate::semantic::render::cpp) ty: TypeId,
    pub(in crate::semantic::render::cpp) target: EmittedSymbol,
    pub(in crate::semantic::render::cpp) span: ByteRange,
}
/// Actual reader of a stored Bool at its checked control boundary.
pub struct CppScalarViewV1<'a> {
    /// Original graph-local Bool identity.
    pub ty: TypeId,
    /// Actual emitted bound-family member, returning result<bool,value_failure>.
    pub target: &'a EmittedSymbol,
    /// Exact reader declaration and body in the returned header.
    pub span: ByteRange,
}
pub(in crate::semantic::render::cpp) fn emit(
    r: &TypeEmissionRequest,
    rows: &[Schema],
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
    declarations: &mut Vec<ScalarDeclaration>,
) -> Result<(), E> {
    for (i, node) in r.graph.nodes.iter().enumerate() {
        k.unit()?;
        if node.shape != TypeShape::Scalar(ScalarKind::Bool) {
            continue;
        }
        let owner = &rows[i].name;
        let name = format!("read_{owner}");
        k.ident(&name)?;
        let start = out.position();
        out.push(&format!("public: lwy::app::result<bool,lwy::app::value_failure> {name}(lwy::app::work_view work,const {owner}& input) const noexcept {{ using R=lwy::app::result<bool,lwy::app::value_failure>; if (!lwy::app::host_collections(values_).accepts(input.root_,t_{owner})) return R::err(rejected(work)); const auto charged=work.take(LWY_WORK_VALUE,1); if (!lwy::app::completed(charged)) return R::err({{LWY_VALUE_BUDGET,{{charged,LWY_WORK_PRIMARY_NONE,LWY_VALUE_BUDGET,LWY_VALUE_WORK_STOPPED}}}}); auto view=values_.inspect(input.root_); if (!view.is_ok()) return R::err(rejected(work)); return R::ok(view.value_if()->first!=0); }}\n"),k)?;
        if out.is_writing() {
            k.admit_items(1)?;
            declarations.try_reserve(1).map_err(|_| E::Limit)?;
            declarations.push(ScalarDeclaration {
                ty: node.id,
                target: EmittedSymbol {
                    module: vec!["lwy_generated".into(), "Types".into()],
                    name,
                    artifact: "include/lwy-generated/types.hpp".into(),
                },
                span: ByteRange {
                    start,
                    end: out.position(),
                },
            });
        }
    }
    Ok(())
}
