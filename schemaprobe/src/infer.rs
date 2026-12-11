use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum InferredType {
    Null,
    Bool,
    Int,
    Float,
    String,
    Array(Box<InferredType>),
    Object(BTreeMap<String, FieldSpec>),
    Union(BTreeSet<String>),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct FieldSpec {
    pub ty: InferredType,
    pub optional: bool,
}

pub fn infer_value(val: &Value) -> InferredType {
    match val {
        Value::Null => InferredType::Null,
        Value::Bool(_) => InferredType::Bool,
        Value::Number(n) => {
            if n.is_i64() || n.is_u64() {
                InferredType::Int
            } else {
                InferredType::Float
            }
        }
        Value::String(_) => InferredType::String,
        Value::Array(arr) => {
            if arr.is_empty() {
                InferredType::Array(Box::new(InferredType::Union(BTreeSet::from([
                    "unknown".to_string()
                ]))))
            } else {
                let merged = arr
                    .iter()
                    .map(infer_value)
                    .reduce(merge_types)
                    .unwrap_or(InferredType::Null);
                InferredType::Array(Box::new(merged))
            }
        }
        Value::Object(map) => {
            let mut fields = BTreeMap::new();
            for (k, v) in map {
                let inner = infer_value(v);
                let optional = matches!(inner, InferredType::Null);
                fields.insert(
                    k.clone(),
                    FieldSpec {
                        ty: inner,
                        optional,
                    },
                );
            }
            InferredType::Object(fields)
        }
    }
}

pub fn merge_types(a: InferredType, b: InferredType) -> InferredType {
    if a == b {
        return a;
    }
    match (a, b) {
        (InferredType::Null, other) | (other, InferredType::Null) => match other {
            InferredType::Union(mut set) => {
                set.insert("null".to_string());
                InferredType::Union(set)
            }
            o => {
                let mut set = BTreeSet::new();
                set.insert(ts_primitive_name(&o));
                set.insert("null".to_string());
                InferredType::Union(set)
            }
        },
        (InferredType::Int, InferredType::Float) | (InferredType::Float, InferredType::Int) => {
            InferredType::Float
        }
        (InferredType::Array(ia), InferredType::Array(ib)) => {
            InferredType::Array(Box::new(merge_types(*ia, *ib)))
        }
        (InferredType::Object(mut oa), InferredType::Object(ob)) => {
            let mut keys: BTreeSet<String> = oa.keys().cloned().collect();
            keys.extend(ob.keys().cloned());

            let mut merged = BTreeMap::new();
            for k in keys {
                match (oa.remove(&k), ob.get(&k)) {
                    (Some(fa), Some(fb)) => {
                        let ty = merge_types(fa.ty, fb.ty.clone());
                        merged.insert(
                            k,
                            FieldSpec {
                                ty,
                                optional: fa.optional || fb.optional,
                            },
                        );
                    }
                    (Some(mut fa), None) => {
                        fa.optional = true;
                        merged.insert(k, fa);
                    }
                    (None, Some(fb)) => {
                        let mut cloned = fb.clone();
                        cloned.optional = true;
                        merged.insert(k, cloned);
                    }
                    (None, None) => {}
                }
            }
            InferredType::Object(merged)
        }
        (la, rb) => {
            let mut set = BTreeSet::new();
            collect_union(&la, &mut set);
            collect_union(&rb, &mut set);
            InferredType::Union(set)
        }
    }
}

fn collect_union(ty: &InferredType, set: &mut BTreeSet<String>) {
    match ty {
        InferredType::Union(inner) => set.extend(inner.iter().cloned()),
        other => {
            set.insert(ts_primitive_name(other));
        }
    }
}

fn ts_primitive_name(ty: &InferredType) -> String {
    match ty {
        InferredType::Null => "null".to_string(),
        InferredType::Bool => "boolean".to_string(),
        InferredType::Int | InferredType::Float => "number".to_string(),
        InferredType::String => "string".to_string(),
        InferredType::Array(inner) => format!("{}[]", render_ts_inline(inner)),
        InferredType::Object(_) => "Record<string, unknown>".to_string(),
        InferredType::Union(s) => s.iter().cloned().collect::<Vec<_>>().join(" | "),
    }
}

pub fn render_ts_inline(ty: &InferredType) -> String {
    match ty {
        InferredType::Object(fields) => {
            if fields.is_empty() {
                return "Record<string, never>".to_string();
            }
            let parts: Vec<String> = fields
                .iter()
                .map(|(k, f)| {
                    let opt = if f.optional { "?" } else { "" };
                    format!("{k}{opt}: {}", render_ts_inline(&f.ty))
                })
                .collect();
            format!("{{ {} }}", parts.join("; "))
        }
        other => ts_primitive_name(other),
    }
}

pub fn render_ts_interface(name: &str, ty: &InferredType) -> String {
    match ty {
        InferredType::Object(fields) => {
            let mut out = format!("export interface {name} {{\n");
            for (k, f) in fields {
                let opt = if f.optional { "?" } else { "" };
                out.push_str(&format!("  {k}{opt}: {};\n", render_ts_inline(&f.ty)));
            }
            out.push('}');
            out
        }
        other => format!("export type {name} = {};", render_ts_inline(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_jsonl_objects_and_marks_optional_fields() {
        let a: Value = serde_json::from_str(r#"{"id":1,"name":"alice","tags":["rust"]}"#).unwrap();
        let b: Value =
            serde_json::from_str(r#"{"id":2,"name":"bob","score":9.5,"tags":[]}"#).unwrap();

        let merged = merge_types(infer_value(&a), infer_value(&b));
        let ts = render_ts_interface("User", &merged);
        assert!(ts.contains("id: number;"));
        assert!(ts.contains("name: string;"));
        assert!(ts.contains("score?: number;"));
        assert!(ts.contains("tags: "));
    }
}
