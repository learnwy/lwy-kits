use crate::semantic::render::cpp::{
    graph::{
        graph_model::{self, Schema},
        graph_operations::{Body, Op},
        ports::CppValuePortV1 as P,
    },
    pipeline::emission_ir::CppResultV1,
    writing::text::Text,
};
use crate::semantic::{
    graph::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};
fn name(rows: &[Schema], at: usize) -> &str {
    &rows[at].name
}
pub(in crate::semantic::render::cpp) fn source(
    op: &Op,
    rows: &[Schema],
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(CppResultV1, P), E> {
    let result = name(rows, op.result);
    let owner = name(rows, op.owner);
    out.push(
        if op.api.visibility == TargetVisibilityV1::Public {
            "public:\n"
        } else {
            "private:\n"
        },
        k,
    )?;
    if matches!(op.body, Body::CodeCall) {
        out.push(&format!("lwy::app::source_result<{result}> {}(lwy::app::source_execution_view execution,lwy_work_scope_v1 parent,const SourceProviders& providers,const Code{owner}& code",op.api.target.name),k)?;
        for (i, p) in op.parameters.iter().skip(1).enumerate() {
            out.push(
                &if op.api.signature.parameters[i + 1].ownership == Ownership::Own {
                    format!(",{}&& p{i}", name(rows, *p))
                } else {
                    format!(",const {}& p{i}", name(rows, *p))
                },
                k,
            )?;
        }
        out.push(&format!(") const noexcept {{ return lwy::app::source_code_ports::invoke<{result}>(execution,parent,*this,providers,code"),k)?;
        for i in 0..op.parameters.len() - 1 {
            out.push(
                &if op.api.signature.parameters[i + 1].ownership == Ownership::Own {
                    format!(",std::move(p{i})")
                } else {
                    format!(",p{i}")
                },
                k,
            )?;
        }
        out.push("); }\n", k)?;
        return Ok((CppResultV1::SourceCall, P::CompiledCode));
    }
    if matches!(op.body, Body::Compare) {
        out.push(&format!("lwy::app::result<lwy_value_order_v1,lwy::app::value_protocol_failure> {}(lwy::app::work_view work,const lwy::app::checked_order<{owner}::tag>& order,const {owner}& p0,const {owner}& p1) const noexcept {{ using R=lwy::app::result<lwy_value_order_v1,lwy::app::value_protocol_failure>;\n",op.api.target.name),k)?;
        out.push(&format!("if (!lwy::app::host_collections(values_).accepts(p0.root_,t_{owner}) || !lwy::app::host_collections(values_).accepts(p1.root_,t_{owner})) "),k)?;
        out.push("return R::err({{{work.read(),LWY_WORK_PRIMARY_FAILURE,LWY_VALUE_TYPE,LWY_VALUE_WORK_FOREIGN},0,0},lwy::app::failure_origin::host_rejection});\n",k)?;
        out.push(&format!("return lwy::app::source_value_ports::compare<{owner}::tag,{result}::tag>(work,t_{owner},order,p0.root_,p1.root_); }}\n"),k)?;
        return Ok((CppResultV1::OrderCall, P::Compare));
    }
    if matches!(op.body, Body::Release) {
        let unit = result;
        out.push(&format!("lwy_value_status {}({owner}& input) const noexcept {{ if (!lwy::app::host_collections(values_).accepts(input.root_,t_{owner})) return LWY_VALUE_TYPE; return lwy::app::source_value_ports::release<{owner}::tag,{unit}::tag>(input.root_); }}\n",op.api.target.name),k)?;
        return Ok((CppResultV1::Release, P::Release));
    }
    out.push(
        &format!(
            "lwy::app::result<{result},lwy::app::value_failure> {}(lwy::app::work_view work",
            op.api.target.name
        ),
        k,
    )?;
    match &op.body {
        Body::Literal(s) => match s {
            ScalarKind::Unit => {}
            ScalarKind::Bool => out.push(",bool input", k)?,
            ScalarKind::Scalar => out.push(",lwy::app::scalar input", k)?,
            s if graph_model::numeric(*s).is_some() => out.push(",lwy_num_value input", k)?,
            _ => out.push(",std::span<const std::byte> input", k)?,
        },
        Body::Range { kind } => {
            let carrier = match kind {
                0 => "int8",
                1 => "int16",
                2 => "int32",
                3 => "int64",
                4 => "uint8",
                5 => "uint16",
                6 => "uint32",
                7 => "uint64",
                _ => return Err(E::HelperMismatch),
            };
            out.push(
                &format!(",const lwy::app::range<lwy::app::{carrier}>& input"),
                k,
            )?;
        }
        Body::Sequence | Body::Set => {
            let c = name(rows, op.parameters[0]);
            if matches!(op.body, Body::Set) {
                out.push(&format!(",const lwy::app::checked_key<{c}::tag>& key"), k)?;
            }
            out.push(&format!(",std::span<const {c}* const> items,std::span<const lwy::app::value<{c}::tag>*> borrowed,std::span<lwy_value> scratch"),k)?;
        }
        Body::Map => {
            let a = name(rows, op.parameters[0]);
            let b = name(rows, op.parameters[1]);
            out.push(&format!(",const lwy::app::checked_key<{a}::tag>& key,std::span<const {a}* const> keys,std::span<const {b}* const> mapped,std::span<const lwy::app::value<{a}::tag>*> key_roots,std::span<const lwy::app::value<{b}::tag>*> mapped_roots,std::span<lwy_value> scratch"),k)?;
        }
        _ => {
            for (i, p) in op.parameters.iter().enumerate() {
                out.push(&format!(",const {}& p{i}", name(rows, *p)), k)?;
            }
        }
    }
    out.push(
        &format!(
            ") const noexcept {{ using R=lwy::app::result<{result},lwy::app::value_failure>;\n"
        ),
        k,
    )?;
    if !matches!(op.body, Body::Sequence | Body::Map | Body::Set) {
        for (i, p) in op.parameters.iter().enumerate() {
            out.push(&format!("if (!lwy::app::host_collections(values_).accepts(p{i}.root_,t_{})) return R::err(rejected(work));\n",name(rows,*p)),k)?;
        }
    }
    let port = match &op.body {
        Body::Clone => {
            out.push(
                "auto native=lwy::app::source_value_ports::clone(work,values_,p0.root_);\n",
                k,
            )?;
            P::Clone
        }
        Body::Release | Body::CodeCall | Body::Compare => unreachable!(),
        Body::Equal => {
            out.push(&format!("auto native=lwy::app::source_value_ports::equal(work,values_,t_{result},p0.root_,p1.root_);\n"),k)?;
            P::Equal
        }
        Body::Literal(s) => literal(*s, owner, out, k)?,
        Body::Range { kind } => {
            out.push(&format!("auto native=lwy::app::source_value_ports::make_range(work,*numbers_,t_{owner},static_cast<lwy_num_kind>({kind}),input);\n"),k)?;
            P::MakeRange
        }
        Body::Make { tag, payload } => {
            if let Some(payload) = payload {
                let p = name(rows, *payload);
                out.push(&format!("auto native=lwy::app::source_value_ports::construct_case(work,values_,t_{owner},t_{p},{tag}ULL"),k)?;
            } else {
                out.push(&format!("auto native=lwy::app::source_value_ports::construct(work,values_,t_{owner},{tag}ULL"),k)?;
            }
            for i in 0..op.parameters.len() {
                out.push(&format!(",p{i}.root_"), k)?;
            }
            out.push(");\n", k)?;
            if payload.is_some() {
                P::ConstructCase {
                    arguments: op.parameters.len(),
                }
            } else {
                P::Construct {
                    arguments: op.parameters.len(),
                }
            }
        }
        Body::Project { path, tag } => {
            out.push(
                &format!("const std::array<std::size_t,{}> path{{", path.len()),
                k,
            )?;
            for index in path {
                out.push(&format!("{index},"), k)?;
            }
            out.push(&format!("}}; auto native=lwy::app::source_value_ports::project(work,values_,p0.root_,t_{result},path"),k)?;
            if let Some(tag) = tag {
                out.push(&format!(",std::optional<std::uint64_t>{{{tag}ULL}}"), k)?;
            }
            out.push(");\n", k)?;
            P::Project
        }
        Body::Match { tag } => {
            out.push(&format!("auto native=lwy::app::source_value_ports::match(work,values_,t_{result},p0.root_,{tag}ULL);\n"),k)?;
            P::Match
        }
        Body::Update { field } => {
            out.push(&format!("auto native=lwy::app::source_value_ports::update(work,values_,t_{owner},p0.root_,{field},p1.root_);\n"),k)?;
            P::Update
        }
        Body::Sequence | Body::Set => {
            let c = name(rows, op.parameters[0]);
            out.push(&format!("if (borrowed.size()<items.size()) return R::err(rejected(work));\nauto charged=work.take(LWY_WORK_BRIDGE,items.size()); if (!lwy::app::completed(charged)) return R::err({{LWY_VALUE_BUDGET,{{charged,LWY_WORK_PRIMARY_NONE,LWY_VALUE_BUDGET,LWY_VALUE_WORK_STOPPED}}}});\nfor (std::size_t i=0;i<items.size();++i) {{ if (!items[i] || !lwy::app::host_collections(values_).accepts(items[i]->root_,t_{c})) return R::err(rejected(work)); borrowed[i]=&items[i]->root_; }}\n"),k)?;
            let method = if matches!(op.body, Body::Set) {
                "make_set"
            } else {
                "make_sequence"
            };
            out.push(
                &format!(
                    "auto native=lwy::app::source_value_ports::{method}(work,values_,t_{owner},"
                ),
                k,
            )?;
            if matches!(op.body, Body::Set) {
                out.push("key,", k)?;
            }
            out.push(&format!("std::span<const lwy::app::value<{c}::tag>* const>(borrowed.data(),items.size()),scratch);\n"),k)?;
            if matches!(op.body, Body::Set) {
                P::Set
            } else {
                P::Sequence
            }
        }
        Body::Map => {
            let a = name(rows, op.parameters[0]);
            let b = name(rows, op.parameters[1]);
            out.push(&format!("if (keys.size()!=mapped.size() || key_roots.size()<keys.size() || mapped_roots.size()<keys.size()) return R::err(rejected(work));\nauto charged=work.take(LWY_WORK_BRIDGE,keys.size()); if (!lwy::app::completed(charged)) return R::err({{LWY_VALUE_BUDGET,{{charged,LWY_WORK_PRIMARY_NONE,LWY_VALUE_BUDGET,LWY_VALUE_WORK_STOPPED}}}});\nfor (std::size_t i=0;i<keys.size();++i) {{ if (!keys[i] || !mapped[i] || !lwy::app::host_collections(values_).accepts(keys[i]->root_,t_{a}) || !lwy::app::host_collections(values_).accepts(mapped[i]->root_,t_{b})) return R::err(rejected(work)); key_roots[i]=&keys[i]->root_; mapped_roots[i]=&mapped[i]->root_; }}\nauto native=lwy::app::source_value_ports::make_map(work,values_,t_{owner},key,std::span<const lwy::app::value<{a}::tag>* const>(key_roots.data(),keys.size()),std::span<const lwy::app::value<{b}::tag>* const>(mapped_roots.data(),mapped.size()),scratch);\n"),k)?;
            P::Map
        }
    };
    out.push(&format!("if (!native.is_ok()) return R::err(*native.error_if()); return R::ok({result}(std::move(*native.value_if()))); }}\n"),k)?;
    Ok((CppResultV1::ValueCall, port))
}
fn literal(s: ScalarKind, owner: &str, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<P, E> {
    if let Some(kind) = graph_model::numeric(s) {
        out.push(&format!("auto native=lwy::app::source_value_ports::make_numeric(work,*numbers_,t_{owner},{kind},input);\n"),k)?;
        Ok(P::MakeNumeric)
    } else {
        out.push(&match s {
        ScalarKind::Unit=>format!("auto native=lwy::app::source_value_ports::make_unit(work,values_,t_{owner});\n"),
        ScalarKind::Bool=>format!("auto native=lwy::app::source_value_ports::make_bool(work,values_,t_{owner},input);\n"),
        ScalarKind::Scalar=>format!("const auto cp=input.code_point(); const std::array<std::uint8_t,4> bytes{{static_cast<std::uint8_t>(cp),static_cast<std::uint8_t>(cp>>8),static_cast<std::uint8_t>(cp>>16),static_cast<std::uint8_t>(cp>>24)}}; auto native=lwy::app::source_value_ports::make_leaf(work,values_,t_{owner},std::as_bytes(std::span(bytes)));\n"),
        _=>format!("auto native=lwy::app::source_value_ports::make_leaf(work,values_,t_{owner},input);\n"),
    },k)?;
        Ok(match s {
            ScalarKind::Unit => P::MakeUnit,
            ScalarKind::Bool => P::MakeBool,
            _ => P::MakeLeaf,
        })
    }
}
