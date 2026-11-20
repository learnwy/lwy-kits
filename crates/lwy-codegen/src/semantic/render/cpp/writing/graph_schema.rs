use crate::semantic::render::cpp::{graph::graph_model::Schema, writing::text::Text};
use crate::semantic::{
    request::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};
pub(in crate::semantic::render::cpp) fn wrappers(
    r: &TypeEmissionRequest,
    rows: &[Schema],
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
    spans: &mut Vec<crate::semantic::target_resource::SymbolBindingV1>,
) -> Result<(), E> {
    out.push(
        "class Types; struct SourceModule; struct SourceProviders;\n",
        k,
    )?;
    for row in rows {
        k.ident(&row.name)?;
        let start = out.position();
        out.push(&format!("class {} final {{ struct tag; lwy::app::value<tag> root_; explicit {}(lwy::app::value<tag>&& root) noexcept : root_(std::move(root)) {{}} friend class Types; friend struct SourceModule; public: {}(const {}&)=delete; {}& operator=(const {}&)=delete; {}({}&&)=default; {}& operator=({}&&)=delete; lwy_value_status source_cleanup() noexcept {{ return root_.live()?root_.release():LWY_VALUE_OK; }} }};\n",row.name,row.name,row.name,row.name,row.name,row.name,row.name,row.name,row.name,row.name),k)?;
        if out.is_writing() {
            if let Some(id) = row.graph {
                let origin = k
                    .find(&r.graph.nodes, &id, |n| &n.id)?
                    .ok_or(E::MissingReference)?
                    .origin;
                super::declaration_spans::push(
                    spans,
                    &["lwy_generated"],
                    &row.name,
                    origin,
                    start,
                    out.position(),
                    k,
                )?;
            }
        }
    }
    Ok(())
}
pub(in crate::semantic::render::cpp) fn binding(
    r: &TypeEmissionRequest,
    rows: &[Schema],
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
    factories: &mut Vec<crate::semantic::render::cpp::pipeline::emission_ir::CppFamilyFactoryV1>,
    factory_origin: Option<crate::semantic::graph::OriginId>,
) -> Result<(), E> {
    out.push("class Types final { friend struct SourceModule; lwy::app::host_values values_; std::optional<lwy::app::host_numeric_values> numbers_;\n",k)?;
    for row in rows {
        out.push(
            &format!(
                "lwy::app::registered_type<{}::tag> t_{};\n",
                row.name, row.name
            ),
            k,
        )?;
    }
    out.push(
        "Types(lwy::app::host_values values,std::optional<lwy::app::host_numeric_values> numbers",
        k,
    )?;
    for row in rows {
        out.push(
            &format!(",lwy::app::registered_type<{}::tag> {}", row.name, row.name),
            k,
        )?;
    }
    out.push(") noexcept : values_(values),numbers_(numbers)", k)?;
    for row in rows {
        out.push(&format!(",t_{}({})", row.name, row.name), k)?;
    }
    out.push(" {}\nlwy::app::value_failure rejected(lwy::app::work_view work) const noexcept { return {LWY_VALUE_TYPE,{work.read(),LWY_WORK_PRIMARY_FAILURE,LWY_VALUE_TYPE,LWY_VALUE_WORK_FOREIGN},lwy::app::failure_origin::host_rejection}; }\n",k)?;
    out.push(
        "lwy::app::host_values source_values() const noexcept { return values_; }\n",
        k,
    )?;
    out.push("const std::optional<lwy::app::host_numeric_values>& source_numbers() const noexcept { return numbers_; }\n", k)?;
    for row in rows {
        out.push(&format!("lwy::app::registered_type<{}::tag> storage_{}() const noexcept {{ return t_{}; }}\n",row.name,row.name,row.name),k)?;
    }
    out.push("public: bool source_compatible(const lwy::app::host_values& values) const noexcept { return values_.same_composition(values); }\nprivate:\n",k)?;
    // This is an exact finite declaration/schema association, not a runtime
    // name resolver, schema hash grant, or copy of a compiler approval object.
    let descriptor = k.key(&r.graph)?;
    out.push("inline static constexpr std::uint8_t source_graph_[]={", k)?;
    for b in descriptor {
        out.number(u64::from(b), k)?;
        out.push(",", k)?;
    }
    out.push(
        "};\nenum class Registration { Declare, Existing };\npublic:\n",
        k,
    )?;
    for (name, mode) in [("declare", "Declare"), ("bind_registered", "Existing")] {
        let start = out.position();
        out.push(&format!("static lwy::app::result<Types,lwy_value_status> {name}(lwy::app::work_view work,lwy::app::host_values values,std::span<const lwy_value_type> ids,std::optional<lwy::app::host_numeric_values> numbers={{}},const lwy::app::json_owner* json=nullptr) noexcept {{ return bind_family(Registration::{mode},work,values,ids,numbers,json); }}\n"),k)?;
        if out.is_writing() {
            if let Some(origin) = factory_origin {
                k.admit_items(
                    ("lwy_generated".len()
                        + "Types".len()
                        + name.len()
                        + "include/lwy-generated/types.hpp".len()) as u64
                        + 1,
                )?;
                factories.push(
                    crate::semantic::render::cpp::pipeline::emission_ir::CppFamilyFactoryV1 {
                        target: crate::semantic::symbol::EmittedSymbol {
                            module: vec!["lwy_generated".into(), "Types".into()],
                            name: name.into(),
                            artifact: "include/lwy-generated/types.hpp".into(),
                        },
                        span: crate::semantic::request::ByteRange {
                            start,
                            end: out.position(),
                        },
                        origin,
                    },
                );
            }
        }
    }
    out.push("private:\nstatic lwy::app::result<Types,lwy_value_status> bind_family(Registration registration,lwy::app::work_view work,lwy::app::host_values values,std::span<const lwy_value_type> ids,std::optional<lwy::app::host_numeric_values> numbers,[[maybe_unused]] const lwy::app::json_owner* json) noexcept {\nusing R=lwy::app::result<Types,lwy_value_status>;\n",k)?;
    out.push(
        &format!(
            "if (ids.size()!={}) return R::err(LWY_VALUE_INVALID);\n",
            rows.len()
        ),
        k,
    )?;
    out.push("for (std::size_t i=0;i<ids.size();++i) { for (std::size_t j=0;j<i;++j) { if (!lwy::app::completed(work.take(LWY_WORK_BRIDGE,1))) return R::err(LWY_VALUE_BUDGET); if (ids[i].id==ids[j].id) return R::err(LWY_VALUE_DUPLICATE); } }\n",k)?;
    if rows.iter().any(|s| {
        s.leaf
            .as_ref()
            .is_some_and(|s| s.starts_with("lwy_numeric_"))
    }) {
        out.push(
            "if (!numbers || !numbers->source_compatible(values)) return R::err(LWY_VALUE_TYPE);\n",
            k,
        )?;
    }
    // External families are validated before registering the ordinary recursive
    // batch; no copied schema can appoint a different Json provider.
    for (i, row) in rows.iter().enumerate() {
        if row.external.is_some() {
            out.push(&format!("if (!json) return R::err(LWY_VALUE_TYPE); auto b{i}=json->storage_type<{}::tag>(values,ids[{i}]); if (!b{i}.is_ok()) return R::err(*b{i}.error_if());\n",row.name),k)?;
        }
    }
    let registered_count = rows.iter().filter(|s| s.external.is_none()).count();
    for (i, row) in rows.iter().enumerate() {
        if row.external.is_some() {
            continue;
        }
        out.push(&format!("if ({}ULL>std::numeric_limits<std::size_t>::max()) return R::err(LWY_VALUE_CAPACITY);\n",row.length),k)?;
        out.push(
            &format!(
                "const std::array<lwy_value_type,{}> m{i}{{",
                row.children.len()
            ),
            k,
        )?;
        for child in &row.children {
            if let Some(at) = child {
                out.push(&format!("ids[{at}],"), k)?;
            } else {
                out.push("lwy_value_type{},", k)?;
            }
        }
        out.push("};\n", k)?;
    }
    out.push(
        &format!(
            "const std::array<lwy_value_work_schema_v1,{}> schemas{{{{\n",
            registered_count
        ),
        k,
    )?;
    for (i, row) in rows.iter().enumerate() {
        if row.external.is_some() {
            continue;
        }
        let leaf = row
            .leaf
            .as_deref()
            .unwrap_or("lwy_value_leaf_work_port_v1{}");
        out.push(&format!("{{{{ids[{i}],{},m{i}.data(),m{i}.size(),static_cast<std::size_t>({}ULL),({leaf}).legacy}},{leaf}}},\n",row.kind,row.length),k)?;
    }
    let binding_work = rows.iter().try_fold(rows.len() as u64, |sum, row| {
        sum.checked_add(row.children.len() as u64).ok_or(E::Limit)
    })?;
    out.push(&format!("}}}};\nconst auto admitted=work.take(LWY_WORK_BRIDGE,{binding_work}ULL); if (!lwy::app::completed(admitted)) return R::err(LWY_VALUE_BUDGET); if (registration==Registration::Declare && !schemas.empty()) {{ const auto status=values.register_types(schemas); if (status!=LWY_VALUE_OK) return R::err(status); }}\n"),k)?;
    let mut registered = 0;
    for (i, row) in rows.iter().enumerate() {
        if row.external.is_some() {
            continue;
        }
        out.push(&format!("auto b{i}=values.bind_work<{}::tag>(schemas[{registered}]); if (!b{i}.is_ok()) return R::err(*b{i}.error_if());\n",row.name),k)?;
        registered += 1;
    }
    out.push("return R::ok(Types(values,numbers", k)?;
    for i in 0..rows.len() {
        out.push(&format!(",*b{i}.value_if()"), k)?;
    }
    out.push(")); }\npublic:\n", k)
}

pub(in crate::semantic::render::cpp) fn code_types(
    r: &TypeEmissionRequest,
    rows: &[Schema],
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
    spans: &mut Vec<crate::semantic::target_resource::SymbolBindingV1>,
) -> Result<(), E> {
    for (i, node) in r.graph.nodes.iter().enumerate() {
        let crate::semantic::graph::TypeShape::Callable(call) = &node.shape else {
            continue;
        };
        let owner = &rows[i].name;
        let start = out.position();
        let result =
            crate::semantic::render::cpp::graph::graph_model::index(rows, call.returns, k)?;
        out.push(&format!("class Code{owner} final {{ friend class Types; friend struct SourceModule; friend struct lwy::app::source_code_ports; using Entry=lwy::app::source_result<{}> (*)(lwy::app::source_execution_view,lwy_work_scope_v1,const Types&,const SourceProviders&",rows[result].name),k)?;
        for parameter in &call.parameters {
            let at =
                crate::semantic::render::cpp::graph::graph_model::index(rows, parameter.ty, k)?;
            out.push(
                &if parameter.ownership == crate::semantic::graph::Ownership::Own {
                    format!(",{}&&", rows[at].name)
                } else {
                    format!(",const {}&", rows[at].name)
                },
                k,
            )?;
        }
        out.push(&format!(") noexcept; Entry entry_; explicit Code{owner}(Entry entry) noexcept : entry_(entry) {{}} }};\n"),k)?;
        if out.is_writing() {
            super::declaration_spans::push(
                spans,
                &["lwy_generated"],
                &format!("Code{owner}"),
                node.origin,
                start,
                out.position(),
                k,
            )?;
        }
    }
    Ok(())
}
