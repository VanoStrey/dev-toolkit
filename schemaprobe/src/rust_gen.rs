use std::collections::BTreeMap;

use crate::infer::{FieldSpec, InferredType};

pub fn render_rust_structs(root_name: &str, ty: &InferredType) -> String {
    let mut out_structs: Vec<String> = Vec::new();
    match ty {
        InferredType::Object(fields) => {
            emit_struct(root_name, fields, &mut out_structs);
        }
        other => {
            let rust_ty = render_rust_type(root_name, other, &mut out_structs);
            out_structs.push(format!("pub type {root_name} = {rust_ty};"));
        }
    }
    out_structs.join("\n\n")
}

fn emit_struct(
    struct_name: &str,
    fields: &BTreeMap<String, FieldSpec>,
    out_structs: &mut Vec<String>,
) {
    let mut lines = Vec::new();
    lines.push("#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]".to_string());
    lines.push(format!("pub struct {struct_name} {{"));

    for (orig_key, spec) in fields {
        let field_ident = to_snake_ident(orig_key);
        let sub_name = format!("{}{}", struct_name, to_pascal_case(orig_key));
        let (base_ty, is_nullable) = rust_type_with_nullable(&sub_name, &spec.ty, out_structs);
        let needs_opt = spec.optional || is_nullable;

        if field_ident != *orig_key {
            lines.push(format!("    #[serde(rename = \"{orig_key}\")]"));
        }
        let final_ty = if needs_opt && !base_ty.starts_with("Option<") {
            format!("Option<{base_ty}>")
        } else {
            base_ty
        };
        lines.push(format!("    pub {field_ident}: {final_ty},"));
    }

    lines.push("}".to_string());
    out_structs.push(lines.join("\n"));
}

fn render_rust_type(
    hint_name: &str,
    ty: &InferredType,
    out_structs: &mut Vec<String>,
) -> String {
    let (base, is_nullable) = rust_type_with_nullable(hint_name, ty, out_structs);
    if is_nullable && !base.starts_with("Option<") {
        format!("Option<{base}>")
    } else {
        base
    }
}

fn rust_type_with_nullable(
    hint_name: &str,
    ty: &InferredType,
    out_structs: &mut Vec<String>,
) -> (String, bool) {
    match ty {
        InferredType::Null => ("serde_json::Value".to_string(), true),
        InferredType::Bool => ("bool".to_string(), false),
        InferredType::Int => ("i64".to_string(), false),
        InferredType::Float => ("f64".to_string(), false),
        InferredType::String => ("String".to_string(), false),
        InferredType::Array(inner) => {
            let item_hint = format!("{hint_name}Item");
            let inner_ty = render_rust_type(&item_hint, inner, out_structs);
            (format!("Vec<{inner_ty}>"), false)
        }
        InferredType::Object(fields) => {
            if fields.is_empty() {
                (
                    "std::collections::BTreeMap<String, serde_json::Value>".to_string(),
                    false,
                )
            } else {
                emit_struct(hint_name, fields, out_structs);
                (hint_name.to_string(), false)
            }
        }
        InferredType::Union(set) => {
            let has_null = set.contains("null");
            let non_null: Vec<&String> = set.iter().filter(|s| s.as_str() != "null").collect();
            if non_null.len() == 1 {
                let mapped = match non_null[0].as_str() {
                    "boolean" => "bool",
                    "number" => "f64",
                    "string" => "String",
                    _ => "serde_json::Value",
                };
                (mapped.to_string(), has_null)
            } else {
                ("serde_json::Value".to_string(), has_null)
            }
        }
    }
}

pub fn to_pascal_case(s: &str) -> String {
    let mut out = String::new();
    let mut cap_next = true;
    for ch in s.chars() {
        if !ch.is_ascii_alphanumeric() {
            cap_next = true;
            continue;
        }
        if cap_next {
            out.push(ch.to_ascii_uppercase());
            cap_next = false;
        } else {
            out.push(ch);
        }
    }
    if out.is_empty() {
        "Item".to_string()
    } else {
        out
    }
}

pub fn to_snake_ident(s: &str) -> String {
    let mut out = String::new();
    let mut prev_underscore = false;

    for (idx, ch) in s.chars().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            if !prev_underscore && !out.is_empty() {
                out.push('_');
                prev_underscore = true;
            }
            continue;
        }
        if ch.is_ascii_uppercase() {
            if idx > 0 && !prev_underscore && !out.is_empty() {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
            prev_underscore = false;
        } else {
            out.push(ch);
            prev_underscore = false;
        }
    }

    let trimmed = out.trim_matches('_').to_string();
    let base = if trimmed.is_empty() {
        "field".to_string()
    } else if trimmed.starts_with(|c: char| c.is_ascii_digit()) {
        format!("f_{trimmed}")
    } else {
        trimmed
    };

    if matches!(
        base.as_str(),
        "type" | "match" | "loop" | "in" | "ref" | "mod" | "fn" | "let" | "struct" | "enum"
    ) {
        format!("r#{base}")
    } else {
        base
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infer::{infer_value, merge_types};
    use serde_json::json;

    #[test]
    fn generates_rust_struct_with_rename_and_option() {
        let a = infer_value(&json!({"userId": 1, "meta": {"ok": true}}));
        let b = infer_value(&json!({"userId": 2, "note": "hi", "meta": {"ok": false}}));
        let merged = merge_types(a, b);
        let code = render_rust_structs("Event", &merged);
        assert!(code.contains("pub struct EventMeta"));
        assert!(code.contains("pub struct Event"));
        assert!(code.contains("#[serde(rename = \"userId\")]"));
        assert!(code.contains("pub user_id: i64,"));
        assert!(code.contains("pub note: Option<String>,"));
    }
}
