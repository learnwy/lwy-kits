//! frontmatter 规范化 + 结构化写入：全部经 `serde_yaml::Value`，**永不 typed emit**。
//!
//! **为什么用 Value 往返而非 typed struct emit**：typed struct 里的 `#[serde(flatten)]` 触发
//! serde_yaml 0.9 的 flatten 序列化 bug——丢 `system`/`kind` 字段、序列塌成 map、污染同结构其它
//! 字段。真实 91 档探针验证：Value 往返 lossless 91/91 + 幂等 91/91；typed emit 45/45 损坏。
//! 见 `docs/arch/10` 与项目记忆 `entities-value-roundtrip-not-typed-emit`。
//!
//! - `normalize_document`：切分 → Value 往返 frontmatter → 接回原 body（逐字节保留）。
//! - 写入操作（append_source 等）：直接改 `Value::Mapping`（结构化，非字符串拼接），再 emit。
//! - typed structs 只做读侧（projection / 值校验），不参与 emit。

use super::document::{SplitError, join_document, split_document};
use serde_yaml::{Mapping, Value};

#[derive(Debug, thiserror::Error)]
pub enum EmitError {
    #[error("split: {0}")]
    Split(#[from] SplitError),
    #[error("yaml parse: {0}")]
    Parse(String),
    #[error("yaml emit: {0}")]
    Emit(String),
    #[error("frontmatter is not a mapping")]
    NotMapping,
    #[error("expected key `{0}` not found")]
    NoKey(String),
}

/// 把 frontmatter yaml 文本解析成 `Value`（保留全部字段+顺序）。
pub fn parse_frontmatter(fm: &str) -> Result<Value, EmitError> {
    serde_yaml::from_str(fm).map_err(|e| EmitError::Parse(e.to_string()))
}

/// 把 `Value` 规范 emit 回 yaml 文本（serde_yaml 统一风格，自带尾换行）。
pub fn emit_value(v: &Value) -> Result<String, EmitError> {
    serde_yaml::to_string(v).map_err(|e| EmitError::Emit(e.to_string()))
}

/// 整档规范化：切分 → Value 往返 frontmatter → 接回原 body（body 逐字节保留）。
/// 无类型参数——对三类实体一致，靠 Value 保全部字段。
pub fn normalize_document(content: &str) -> Result<String, EmitError> {
    let doc = split_document(content)?;
    let v = parse_frontmatter(&doc.frontmatter)?;
    let fm = emit_value(&v)?;
    Ok(join_document(&fm, &doc.body))
}

/// 取 frontmatter 顶层 Mapping（可变），供写入操作。
fn as_mapping_mut(v: &mut Value) -> Result<&mut Mapping, EmitError> {
    v.as_mapping_mut().ok_or(EmitError::NotMapping)
}

/// 往顶层某序列键 append 一个条目（键不存在则创建空序列）。结构化操作，非字符串拼接。
/// 返回改后的整档字符串（body 逐字节保留）。
pub fn append_to_sequence(content: &str, key: &str, item: Value) -> Result<String, EmitError> {
    let doc = split_document(content)?;
    let mut v = parse_frontmatter(&doc.frontmatter)?;
    let map = as_mapping_mut(&mut v)?;
    let entry = map
        .entry(Value::String(key.to_string()))
        .or_insert(Value::Sequence(vec![]));
    match entry {
        Value::Sequence(seq) => seq.push(item),
        // 键存在但非序列（如 null/占位）→ 覆盖成单元素序列。
        other => *other = Value::Sequence(vec![item]),
    }
    let fm = emit_value(&v)?;
    Ok(join_document(&fm, &doc.body))
}

/// 设置/覆盖顶层标量键（如 `updated_at`）。键不存在则插入到末尾。
pub fn set_scalar(content: &str, key: &str, value: Value) -> Result<String, EmitError> {
    let doc = split_document(content)?;
    let mut v = parse_frontmatter(&doc.frontmatter)?;
    let map = as_mapping_mut(&mut v)?;
    map.insert(Value::String(key.to_string()), value);
    let fm = emit_value(&v)?;
    Ok(join_document(&fm, &doc.body))
}

/// 沿 `path`（顶层→深层的键序列）设置末端键的值；中间键必须已是 Mapping。
/// 用于回填嵌套值（如 `["classification","purpose"]` 设 group 用途），走 Value 往返、非拼接。
/// 中间键缺失或非 Mapping → Err（不静默造结构，交人工/规范化先补）。
pub fn set_nested_scalar(content: &str, path: &[&str], value: Value) -> Result<String, EmitError> {
    let (last, parents) = path
        .split_last()
        .ok_or_else(|| EmitError::NoKey("<empty path>".into()))?;
    let doc = split_document(content)?;
    let mut v = parse_frontmatter(&doc.frontmatter)?;
    let mut cur = as_mapping_mut(&mut v)?;
    for key in parents {
        let entry = cur
            .get_mut(Value::String((*key).to_string()))
            .ok_or_else(|| EmitError::NoKey((*key).to_string()))?;
        cur = entry.as_mapping_mut().ok_or(EmitError::NotMapping)?;
    }
    cur.insert(Value::String((*last).to_string()), value);
    let fm = emit_value(&v)?;
    Ok(join_document(&fm, &doc.body))
}

/// 若某顶层键缺失，则在末尾插入给定默认值（幂等：已存在则不动）。
/// 用于一次性迁移插新键（people 的 `functions: []`）。返回 (改后内容, 是否插入)。
pub fn ensure_key(content: &str, key: &str, default: Value) -> Result<(String, bool), EmitError> {
    let doc = split_document(content)?;
    let mut v = parse_frontmatter(&doc.frontmatter)?;
    let map = as_mapping_mut(&mut v)?;
    let k = Value::String(key.to_string());
    if map.contains_key(&k) {
        // 已存在：整档仍按规范化输出（保持幂等基线），但报告未插入。
        let fm = emit_value(&v)?;
        return Ok((join_document(&fm, &doc.body), false));
    }
    map.insert(k, default);
    let fm = emit_value(&v)?;
    Ok((join_document(&fm, &doc.body), true))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAW: &str = r#"---
id: person:test-user
type: person
name: 测试用户
aliases: []
state: current
created_at: "2026-07-22T19:04:43+08:00"
updated_at: "2026-08-04T11:41:53+08:00"
privacy: work-confidential
source_identities:
  - system: lark
    id_type: open_id
    id: "ou_fixture000"
role_bindings:
  - role: contributor
    scope: work:sample-project
    valid_from: "2026-02-25"
    valid_to: null
    state: explicit
    validity: current
    sources:
      - "lark-message:om_fixture001"
collaborations:
  - kind: issue-diagnosis
    scope: work:sample-project
    state: explicit
    validity: current
    sources:
      - "lark-thread:omt_fixture002"
sources: []
---
# 测试用户

## 协作上下文

手写正文，逐字节保留。
"#;

    #[test]
    fn normalize_lossless_and_idempotent() {
        let once = normalize_document(RAW).unwrap();
        let twice = normalize_document(&once).unwrap();
        assert_eq!(once, twice, "normalize must be idempotent");
        // 关键字段不丢（typed emit 会丢 system/kind）。
        assert!(
            once.contains("system: lark"),
            "source_identities.system preserved"
        );
        assert!(
            once.contains("kind: issue-diagnosis"),
            "collaborations.kind preserved"
        );
        // body 逐字节保留。
        assert!(once.contains("## 协作上下文\n\n手写正文，逐字节保留。\n"));
    }

    #[test]
    fn normalize_preserves_all_yaml_semantics() {
        // 解析原始与规范化后的 frontmatter，Value 必须深度相等（零语义丢失）。
        let once = normalize_document(RAW).unwrap();
        let raw_fm = split_document(RAW).unwrap().frontmatter;
        let out_fm = split_document(&once).unwrap().frontmatter;
        let v1: Value = parse_frontmatter(&raw_fm).unwrap();
        let v2: Value = parse_frontmatter(&out_fm).unwrap();
        assert_eq!(v1, v2, "no semantic loss across normalize");
    }

    #[test]
    fn append_source_adds_exactly_one() {
        // 先规范化到基线，再 append 一条 source。
        let base = normalize_document(RAW).unwrap();
        let mut item = Mapping::new();
        item.insert(
            Value::String("kind".into()),
            Value::String("lark-message".into()),
        );
        item.insert(
            Value::String("ref".into()),
            Value::String("lark-message:om_new".into()),
        );
        let out = append_to_sequence(&base, "sources", Value::Mapping(item)).unwrap();
        // 语义上 sources 多了一条。
        let v: Value = parse_frontmatter(&split_document(&out).unwrap().frontmatter).unwrap();
        let sources = v.get("sources").unwrap().as_sequence().unwrap();
        assert_eq!(sources.len(), 1);
        assert_eq!(
            sources[0].get("ref").unwrap().as_str(),
            Some("lark-message:om_new")
        );
        // body 未动。
        assert!(out.contains("手写正文，逐字节保留。"));
        // 再规范化零变化（append 输出已是规范形）。
        assert_eq!(normalize_document(&out).unwrap(), out);
    }

    #[test]
    fn ensure_key_inserts_once_then_idempotent() {
        let base = normalize_document(RAW).unwrap();
        // functions 不存在 → 插入。
        let (out, inserted) = ensure_key(&base, "functions", Value::Sequence(vec![])).unwrap();
        assert!(inserted);
        assert!(out.contains("functions: []"));
        // 再次 ensure → 不重复插。
        let (out2, inserted2) = ensure_key(&out, "functions", Value::Sequence(vec![])).unwrap();
        assert!(!inserted2);
        assert_eq!(out2, out);
    }

    #[test]
    fn set_scalar_updates_updated_at() {
        let base = normalize_document(RAW).unwrap();
        let out = set_scalar(
            &base,
            "updated_at",
            Value::String("2026-09-01T00:00:00+08:00".into()),
        )
        .unwrap();
        assert!(out.contains("updated_at: 2026-09-01T00:00:00+08:00"));
        // 只改一处，created_at 不动。
        assert!(out.contains("created_at: 2026-07-22T19:04:43+08:00"));
    }

    #[test]
    fn set_nested_scalar_sets_purpose() {
        // 带 classification.purpose 占位的 group 片段，回填真值。
        let group = "---\nid: group:g\ntype: group\nname: G\nclassification:\n  domain:\n    value: work\n  purpose: null\n---\n# G\n";
        let out = set_nested_scalar(
            group,
            &["classification", "purpose"],
            Value::String("技术".into()),
        )
        .unwrap();
        assert!(out.contains("purpose: 技术"));
        // domain 不动。
        assert!(out.contains("value: work"));
    }

    #[test]
    fn set_nested_scalar_missing_parent_errors() {
        let doc = "---\nid: group:g\ntype: group\n---\nbody\n";
        let err = set_nested_scalar(doc, &["classification", "purpose"], Value::Null).unwrap_err();
        assert!(matches!(err, EmitError::NoKey(_)));
    }
}
