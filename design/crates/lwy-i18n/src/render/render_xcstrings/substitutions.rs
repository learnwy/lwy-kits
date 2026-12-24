//! A plural block in an Apple string catalog: the text names the block as `%#@<name>@`, and the
//! localization's `substitutions` member gives each plural form, with the selector as `%arg`
//! (`argNum` is its parameter number, `formatSpecifier` `lld`). Xcode compiles this into a
//! stringsdict plural rule, so `String(format:)` over the localized string picks the form.
//! A selector used by a second block in one text is named `<name>_2`, and so on.

use super::{argument, format_parts, xcode_order};
use crate::core::catalog::ParamKind;
use crate::core::text::{Segment, json_string, segments};

/// Substitution names in order of appearance, unique within one text: the selectors seen so far.
#[derive(Default)]
pub(super) struct Names(Vec<String>);

impl Names {
    /// The name of the next block whose selector is `selector`.
    pub(super) fn next(&mut self, selector: &str) -> String {
        let seen = self.0.iter().filter(|s| *s == selector).count();
        self.0.push(selector.to_owned());
        match seen {
            0 => selector.to_owned(),
            k => format!("{selector}_{}", k + 1),
        }
    }
}

const UNIT: &str = "\"stringUnit\" : {\n";

/// The `,\n "substitutions" : {...}` member of a localization, or `""` without a plural block.
pub(super) fn render(text: &str, params: &[(String, ParamKind)]) -> String {
    let Ok(parts) = segments(text) else {
        return String::new();
    };
    let mut names = Names::default();
    let mut members: Vec<(String, String)> = Vec::new();
    for part in &parts {
        let Segment::Plural(block) = part else {
            continue;
        };
        let name = names.next(block.name);
        let mut forms: Vec<(&str, String)> = block
            .forms
            .iter()
            .map(|(category, form)| {
                let value = format_parts(form, params, Some(block.name), &mut Names::default());
                (*category, value)
            })
            .collect();
        forms.sort_by(|a, b| xcode_order(a.0, b.0));
        let forms: Vec<String> = forms
            .iter()
            .map(|(category, value)| {
                format!(
                    "                  {} : {{\n                    {UNIT}                      \
                     \"state\" : \"translated\",\n                      \"value\" : {}\n                    \
                     }}\n                  }}",
                    json_string(category),
                    json_string(value)
                )
            })
            .collect();
        let (arg, _) = argument(block.name, params);
        let body = format!(
            "            {} : {{\n              \"argNum\" : {arg},\n              \
             \"formatSpecifier\" : \"lld\",\n              \"variations\" : {{\n                \
             \"plural\" : {{\n{}\n                }}\n              }}\n            }}",
            json_string(&name),
            forms.join(",\n")
        );
        members.push((name, body));
    }
    if members.is_empty() {
        return String::new();
    }
    members.sort_by(|a, b| xcode_order(&a.0, &b.0));
    let bodies: Vec<&str> = members.iter().map(|(_, b)| b.as_str()).collect();
    format!(
        ",\n          \"substitutions\" : {{\n{}\n          }}",
        bodies.join(",\n")
    )
}

#[cfg(test)]
mod tests;
