//! [`Decl`]s → one C# file of immutable `System.Text.Json` `record`s, `enum`s with wire-exact
//! `JsonConverter`s, and `[JsonPolymorphic]` tagged unions.
//!
//! Zero external NuGet dependencies: targets .NET 8+ `System.Text.Json` and is NativeAOT-ready.

use crate::model::{Case, Constant, Decl, Field, Ty, Variant};
use crate::naming::{camel, case_type, doc_lines};

/// Per-file C# generation options.
pub struct CSharpOptions<'a> {
    /// Header comment text (without `// ` markers) naming the generator.
    pub header: &'a str,
    /// Target C# namespace (`LwyWindows.Core.Contracts`).
    pub namespace: &'a str,
    /// Static class name for string constants (`LwyContractConstants`).
    pub constants_class: &'a str,
}

/// Convert a wire name (`snake_case`, `kebab-case`, `camelCase`, `dot.case`) to `PascalCase`.
pub fn pascal_ident(wire: &str) -> String {
    let c = camel(wire);
    let trimmed = c.trim_start_matches('_');
    let mut chars = trimmed.chars();
    let out = match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => "Value".into(),
    };
    if out.starts_with(|ch: char| ch.is_ascii_digit()) {
        format!("V{out}")
    } else {
        out
    }
}

/// The C# spelling of a contract [`Ty`].
pub fn csharp_type(ty: &Ty) -> String {
    match ty {
        Ty::String => "string".into(),
        Ty::Bool => "bool".into(),
        Ty::Int => "int".into(),
        Ty::Int64 => "long".into(),
        Ty::UInt64 => "ulong".into(),
        Ty::Float => "double".into(),
        Ty::Json => "JsonElement".into(),
        Ty::Array(inner) => format!("IReadOnlyList<{}>", csharp_type(inner)),
        Ty::Map(inner) => format!("IReadOnlyDictionary<string, {}>", csharp_type(inner)),
        Ty::Named(name) => name.clone(),
        Ty::Nullable(inner) => {
            let base = csharp_type(inner);
            if base.ends_with('?') {
                base
            } else {
                format!("{base}?")
            }
        }
    }
}

fn property_type(field: &Field) -> String {
    let ty = csharp_type(&field.ty);
    if field.required || ty.ends_with('?') {
        ty
    } else {
        format!("{ty}?")
    }
}

fn cs_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn xml_doc(doc: &str, indent: &str) -> String {
    let escaped = doc
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "{indent}/// <summary>\n{}{indent}/// </summary>\n",
        doc_lines(&escaped, indent, "/// ")
    )
}

fn member_name(enclosing_type: &str, wire: &str) -> String {
    let candidate = pascal_ident(wire);
    if candidate == enclosing_type {
        format!("{candidate}Value")
    } else {
        candidate
    }
}

/// Render a full C# source file for `constants` and `decls`.
pub fn render(options: &CSharpOptions<'_>, constants: &[Constant], decls: &[Decl]) -> String {
    let mut out = doc_lines(options.header, "", "// ");
    out.push_str(
        "#nullable enable\n\n\
         using System;\n\
         using System.Collections.Generic;\n\
         using System.Text.Json;\n\
         using System.Text.Json.Serialization;\n\n",
    );
    out.push_str(&format!("namespace {};\n", options.namespace));

    if !constants.is_empty() {
        out.push_str(&format!(
            "\npublic static class {}\n{{\n",
            options.constants_class
        ));
        for constant in constants {
            out.push_str(&xml_doc(&constant.doc, "    "));
            out.push_str(&format!(
                "    public const string {} = {};\n",
                pascal_ident(&constant.swift_name),
                cs_string(&constant.value)
            ));
        }
        out.push_str("}\n");
    }

    for decl in decls {
        out.push('\n');
        match decl {
            Decl::Struct { name, doc, fields } => {
                render_record(&mut out, name, doc.as_deref(), fields, None);
            }
            Decl::Enum {
                name,
                doc,
                variants,
            } => render_enum(&mut out, name, doc.as_deref(), variants),
            Decl::Union {
                name,
                doc,
                tag,
                cases,
            } => render_union(&mut out, name, doc.as_deref(), tag, cases),
        }
    }

    out
}

fn render_record(
    out: &mut String,
    name: &str,
    doc: Option<&str>,
    fields: &[Field],
    base_type: Option<&str>,
) {
    if let Some(doc) = doc {
        out.push_str(&xml_doc(doc, ""));
    }
    let inheritance = base_type.map_or_else(String::new, |b| format!(" : {b}"));
    if fields.is_empty() {
        out.push_str(&format!("public sealed record {name}(){inheritance};\n"));
        return;
    }

    // Order required non-nullable parameters before optional/nullable parameters with `= null`.
    let mut ordered: Vec<&Field> = fields.iter().collect();
    ordered.sort_by_key(|f| usize::from(!f.required || matches!(f.ty, Ty::Nullable(_))));

    out.push_str(&format!("public sealed record {name}(\n"));
    for (idx, f) in ordered.iter().enumerate() {
        let ty = property_type(f);
        let prop = member_name(name, &f.wire);
        let default = if ty.ends_with('?') { " = null" } else { "" };
        let comma = if idx + 1 == ordered.len() { "" } else { "," };
        out.push_str(&format!(
            "    [property: JsonPropertyName({})] {ty} {prop}{default}{comma}\n",
            cs_string(&f.wire)
        ));
    }
    out.push_str(&format!("){inheritance};\n"));
}

fn render_enum(out: &mut String, name: &str, doc: Option<&str>, variants: &[Variant]) {
    if let Some(doc) = doc {
        out.push_str(&xml_doc(doc, ""));
    }
    let converter = format!("{name}JsonConverter");
    out.push_str(&format!(
        "[JsonConverter(typeof({converter}))]\npublic enum {name}\n{{\n"
    ));
    for v in variants {
        if let Some(vdoc) = &v.doc {
            out.push_str(&xml_doc(vdoc, "    "));
        }
        out.push_str(&format!("    {},\n", pascal_ident(&v.wire)));
    }
    out.push_str("}\n\n");

    out.push_str(&format!(
        "public sealed class {converter} : JsonConverter<{name}>\n{{\n    \
         public override {name} Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options) =>\n        \
         reader.GetString() switch\n        {{\n"
    ));
    for v in variants {
        out.push_str(&format!(
            "            {} => {name}.{},\n",
            cs_string(&v.wire),
            pascal_ident(&v.wire)
        ));
    }
    out.push_str(&format!(
        "            var unknown => throw new JsonException($\"Unknown {name} wire value '{{unknown}}'\"),\n        \
         }};\n\n    \
         public override void Write(Utf8JsonWriter writer, {name} value, JsonSerializerOptions options) =>\n        \
         writer.WriteStringValue(value switch\n        {{\n"
    ));
    for v in variants {
        out.push_str(&format!(
            "            {name}.{} => {},\n",
            pascal_ident(&v.wire),
            cs_string(&v.wire)
        ));
    }
    out.push_str(&format!(
        "            _ => throw new JsonException($\"Unmapped {name} enum variant '{{value}}'\"),\n        \
         }});\n}}\n"
    ));
}

fn render_union(out: &mut String, name: &str, doc: Option<&str>, tag: &str, cases: &[Case]) {
    if let Some(doc) = doc {
        out.push_str(&xml_doc(doc, ""));
    }
    out.push_str(&format!(
        "[JsonPolymorphic(TypeDiscriminatorPropertyName = {})]\n",
        cs_string(tag)
    ));
    for case in cases {
        let derived = case_type(name, &case.tag);
        out.push_str(&format!(
            "[JsonDerivedType(typeof({derived}), {})]\n",
            cs_string(&case.tag)
        ));
    }
    out.push_str(&format!("public abstract record {name};\n"));

    for case in cases {
        out.push('\n');
        let derived = case_type(name, &case.tag);
        render_record(out, &derived, case.doc.as_deref(), &case.fields, Some(name));
    }
}

#[cfg(test)]
mod tests;
