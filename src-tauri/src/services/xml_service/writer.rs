use crate::error::WpdocError;
use crate::models::styles::{DocDefaults, StyleDef};
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::Writer;
use serde_json::{Map, Value};
use std::io::Cursor;

use super::{format_f64, XMLNS, VERSION};

/// Convert TipTap JSON document to XML v2 string.
pub fn tiptap_json_to_xml(json: &Value, doc_defaults: &DocDefaults) -> Result<String, WpdocError> {
    let mut writer = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);

    writer
        .write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))
        .map_err(|e| WpdocError::Xml(e.to_string()))?;

    // <document xmlns="..." version="2" fontFamily=... fontSize=... color=... lineHeight=...>
    let mut doc_elem = BytesStart::new("document");
    doc_elem.push_attribute(("xmlns", XMLNS));
    doc_elem.push_attribute(("version", VERSION));
    doc_elem.push_attribute(("fontFamily", doc_defaults.font_family.as_str()));
    doc_elem.push_attribute(("fontSize", doc_defaults.font_size.as_str()));
    doc_elem.push_attribute(("color", doc_defaults.color.as_str()));
    let lh_str = format_f64(doc_defaults.line_height);
    doc_elem.push_attribute(("lineHeight", lh_str.as_str()));

    writer
        .write_event(Event::Start(doc_elem))
        .map_err(|e| WpdocError::Xml(e.to_string()))?;

    // Write content nodes
    let content = json
        .as_object()
        .and_then(|o| o.get("content"))
        .and_then(|v| v.as_array());

    if let Some(nodes) = content {
        for node in nodes {
            write_content_node(&mut writer, node)?;
        }
    }

    writer
        .write_event(Event::End(BytesEnd::new("document")))
        .map_err(|e| WpdocError::Xml(e.to_string()))?;

    let result = writer.into_inner().into_inner();
    String::from_utf8(result).map_err(|e| WpdocError::Xml(e.to_string()))
}

/// Convert styles to Styles.xml string.
pub fn styles_to_xml(styles: &[StyleDef]) -> Result<String, WpdocError> {
    let mut writer = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);

    writer
        .write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))
        .map_err(|e| WpdocError::Xml(e.to_string()))?;

    let mut root = BytesStart::new("styles");
    root.push_attribute(("xmlns", XMLNS));
    root.push_attribute(("version", VERSION));

    if styles.is_empty() {
        writer
            .write_event(Event::Empty(root))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    } else {
        writer
            .write_event(Event::Start(root))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;

        for style in styles {
            write_style_element(&mut writer, style)?;
        }

        writer
            .write_event(Event::End(BytesEnd::new("styles")))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    }

    let result = writer.into_inner().into_inner();
    String::from_utf8(result).map_err(|e| WpdocError::Xml(e.to_string()))
}

fn write_style_element(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    style: &StyleDef,
) -> Result<(), WpdocError> {
    let mut elem = BytesStart::new("style");
    elem.push_attribute(("name", style.name.as_str()));

    if let Some(ref v) = style.extends {
        elem.push_attribute(("extends", v.as_str()));
    }
    if let Some(ref v) = style.font_family {
        elem.push_attribute(("fontFamily", v.as_str()));
    }
    if let Some(ref v) = style.font_size {
        elem.push_attribute(("fontSize", v.as_str()));
    }
    if let Some(ref v) = style.color {
        elem.push_attribute(("color", v.as_str()));
    }
    if let Some(v) = style.line_height {
        let s = format_f64(v);
        elem.push_attribute(("lineHeight", s.as_str()));
    }
    if let Some(true) = style.bold {
        elem.push_attribute(("bold", "true"));
    }
    if let Some(true) = style.italic {
        elem.push_attribute(("italic", "true"));
    }
    if let Some(true) = style.underline {
        elem.push_attribute(("underline", "true"));
    }
    if let Some(true) = style.strikethrough {
        elem.push_attribute(("strikethrough", "true"));
    }
    if let Some(ref v) = style.text_align {
        elem.push_attribute(("textAlign", v.as_str()));
    }
    if let Some(ref v) = style.margin_left {
        elem.push_attribute(("marginLeft", v.as_str()));
    }
    if let Some(ref v) = style.margin_right {
        elem.push_attribute(("marginRight", v.as_str()));
    }
    if let Some(ref v) = style.text_indent {
        elem.push_attribute(("textIndent", v.as_str()));
    }
    if let Some(ref v) = style.space_before {
        elem.push_attribute(("spaceBefore", v.as_str()));
    }
    if let Some(ref v) = style.space_after {
        elem.push_attribute(("spaceAfter", v.as_str()));
    }
    if let Some(ref v) = style.letter_spacing {
        elem.push_attribute(("letterSpacing", v.as_str()));
    }
    if let Some(ref v) = style.text_transform {
        elem.push_attribute(("textTransform", v.as_str()));
    }
    if let Some(ref v) = style.line_spacing {
        elem.push_attribute(("lineSpacing", v.as_str()));
    }
    if let Some(ref v) = style.font_style {
        elem.push_attribute(("fontStyle", v.as_str()));
    }

    writer
        .write_event(Event::Empty(elem))
        .map_err(|e| WpdocError::Xml(e.to_string()))?;

    Ok(())
}

fn write_content_node(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    node: &Value,
) -> Result<(), WpdocError> {
    let obj = node
        .as_object()
        .ok_or_else(|| WpdocError::Xml("Expected JSON object for node".to_string()))?;

    let node_type = obj
        .get("type")
        .and_then(|v| v.as_str())
        .ok_or_else(|| WpdocError::Xml("Node missing 'type' field".to_string()))?;

    match node_type {
        "paragraph" => write_block(writer, "paragraph", obj),
        "heading" => write_heading(writer, obj),
        "text" => write_text_node(writer, obj),
        "hardBreak" => {
            writer
                .write_event(Event::Empty(BytesStart::new("break")))
                .map_err(|e| WpdocError::Xml(e.to_string()))?;
            Ok(())
        }
        "horizontalRule" => {
            writer
                .write_event(Event::Empty(BytesStart::new("rule")))
                .map_err(|e| WpdocError::Xml(e.to_string()))?;
            Ok(())
        }
        "image" => write_image(writer, obj),
        "blockquote" => write_blockquote(writer, obj),
        "bulletList" => write_list(writer, "bullet", obj),
        "orderedList" => write_list(writer, "ordered", obj),
        "listItem" => write_list_item(writer, obj),
        _ => {
            // Unknown node type — skip silently
            Ok(())
        }
    }
}

fn write_heading(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    obj: &Map<String, Value>,
) -> Result<(), WpdocError> {
    let level = obj
        .get("attrs")
        .and_then(|v| v.get("level"))
        .and_then(|v| v.as_i64())
        .unwrap_or(1);

    let mut elem = BytesStart::new("heading");
    let level_str = level.to_string();
    elem.push_attribute(("level", level_str.as_str()));

    // Write properties child if needed
    let props = collect_block_properties(obj);
    let content = obj.get("content").and_then(|v| v.as_array());

    if let Some(children) = content {
        writer
            .write_event(Event::Start(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;

        if !props.is_empty() {
            write_properties(writer, &props)?;
        }

        for child in children {
            write_content_node(writer, child)?;
        }

        writer
            .write_event(Event::End(BytesEnd::new("heading")))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    } else if !props.is_empty() {
        writer
            .write_event(Event::Start(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
        write_properties(writer, &props)?;
        writer
            .write_event(Event::End(BytesEnd::new("heading")))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    } else {
        writer
            .write_event(Event::Empty(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    }

    Ok(())
}

fn write_block(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    tag: &str,
    obj: &Map<String, Value>,
) -> Result<(), WpdocError> {
    let elem = BytesStart::new(tag);
    let props = collect_block_properties(obj);
    let content = obj.get("content").and_then(|v| v.as_array());

    if let Some(children) = content {
        writer
            .write_event(Event::Start(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;

        if !props.is_empty() {
            write_properties(writer, &props)?;
        }

        for child in children {
            write_content_node(writer, child)?;
        }

        writer
            .write_event(Event::End(BytesEnd::new(tag)))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    } else if !props.is_empty() {
        writer
            .write_event(Event::Start(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
        write_properties(writer, &props)?;
        writer
            .write_event(Event::End(BytesEnd::new(tag)))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    } else {
        writer
            .write_event(Event::Empty(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    }

    Ok(())
}

fn write_blockquote(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    obj: &Map<String, Value>,
) -> Result<(), WpdocError> {
    let elem = BytesStart::new("blockquote");
    let content = obj.get("content").and_then(|v| v.as_array());

    if let Some(children) = content {
        writer
            .write_event(Event::Start(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;

        for child in children {
            write_content_node(writer, child)?;
        }

        writer
            .write_event(Event::End(BytesEnd::new("blockquote")))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    } else {
        writer
            .write_event(Event::Empty(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    }

    Ok(())
}

fn write_list(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    list_type: &str,
    obj: &Map<String, Value>,
) -> Result<(), WpdocError> {
    let mut elem = BytesStart::new("list");
    elem.push_attribute(("type", list_type));

    if list_type == "ordered" {
        if let Some(start) = obj
            .get("attrs")
            .and_then(|v| v.get("start"))
            .and_then(|v| v.as_i64())
        {
            if start != 1 {
                let s = start.to_string();
                elem.push_attribute(("start", s.as_str()));
            }
        }
    }

    let content = obj.get("content").and_then(|v| v.as_array());

    if let Some(children) = content {
        writer
            .write_event(Event::Start(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;

        for child in children {
            write_content_node(writer, child)?;
        }

        writer
            .write_event(Event::End(BytesEnd::new("list")))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    } else {
        writer
            .write_event(Event::Empty(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    }

    Ok(())
}

fn write_list_item(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    obj: &Map<String, Value>,
) -> Result<(), WpdocError> {
    let elem = BytesStart::new("item");
    let content = obj.get("content").and_then(|v| v.as_array());

    if let Some(children) = content {
        writer
            .write_event(Event::Start(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;

        for child in children {
            write_content_node(writer, child)?;
        }

        writer
            .write_event(Event::End(BytesEnd::new("item")))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    } else {
        writer
            .write_event(Event::Empty(elem))
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
    }

    Ok(())
}

/// Collect block-level properties from TipTap attrs into key-value pairs for <properties/>.
fn collect_block_properties(obj: &Map<String, Value>) -> Vec<(String, String)> {
    let mut props: Vec<(String, String)> = Vec::new();

    if let Some(attrs) = obj.get("attrs").and_then(|v| v.as_object()) {
        if let Some(align) = attrs.get("textAlign").and_then(|v| v.as_str()) {
            if align != "left" {
                props.push(("textAlign".to_string(), align.to_string()));
            }
        }
        if let Some(indent) = attrs.get("indent").and_then(|v| v.as_i64()) {
            if indent > 0 {
                props.push(("marginLeft".to_string(), format!("{}px", indent)));
            }
        }
        if let Some(hanging) = attrs.get("hangingIndent").and_then(|v| v.as_i64()) {
            if hanging != 0 {
                props.push(("textIndent".to_string(), format!("{}px", hanging)));
            }
        }
        if let Some(ls) = attrs.get("lineSpacing").and_then(|v| v.as_f64()) {
            props.push(("lineSpacing".to_string(), format_f64(ls)));
        }
        if let Some(sb) = attrs.get("spaceBefore") {
            if let Some(v) = sb.as_f64() {
                props.push(("spaceBefore".to_string(), format!("{}pt", format_f64(v))));
            } else if let Some(s) = sb.as_str() {
                props.push(("spaceBefore".to_string(), s.to_string()));
            }
        }
        if let Some(sa) = attrs.get("spaceAfter") {
            if let Some(v) = sa.as_f64() {
                props.push(("spaceAfter".to_string(), format!("{}pt", format_f64(v))));
            } else if let Some(s) = sa.as_str() {
                props.push(("spaceAfter".to_string(), s.to_string()));
            }
        }
        if let Some(tt) = attrs.get("textTransform").and_then(|v| v.as_str()) {
            props.push(("textTransform".to_string(), tt.to_string()));
        }
    }

    props
}

fn write_properties(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    props: &[(String, String)],
) -> Result<(), WpdocError> {
    let mut elem = BytesStart::new("properties");
    for (key, val) in props {
        elem.push_attribute((key.as_str(), val.as_str()));
    }
    writer
        .write_event(Event::Empty(elem))
        .map_err(|e| WpdocError::Xml(e.to_string()))?;
    Ok(())
}

fn write_text_node(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    obj: &Map<String, Value>,
) -> Result<(), WpdocError> {
    let mut elem = BytesStart::new("text");

    // Decompose marks into individual attributes
    if let Some(marks) = obj.get("marks").and_then(|v| v.as_array()) {
        for mark in marks {
            let mark_obj = mark.as_object();
            let mark_type = mark_obj
                .and_then(|m| m.get("type"))
                .and_then(|v| v.as_str())
                .unwrap_or("");

            match mark_type {
                "bold" => elem.push_attribute(("bold", "true")),
                "italic" => elem.push_attribute(("italic", "true")),
                "underline" => elem.push_attribute(("underline", "true")),
                "strike" => elem.push_attribute(("strikethrough", "true")),
                "subscript" => elem.push_attribute(("subscript", "true")),
                "superscript" => elem.push_attribute(("superscript", "true")),
                "textStyle" => {
                    if let Some(attrs) =
                        mark_obj.and_then(|m| m.get("attrs")).and_then(|v| v.as_object())
                    {
                        if let Some(color) = attrs.get("color").and_then(|v| v.as_str()) {
                            elem.push_attribute(("color", color));
                        }
                        if let Some(font) = attrs.get("fontFamily").and_then(|v| v.as_str()) {
                            elem.push_attribute(("fontFamily", font));
                        }
                        if let Some(size) = attrs.get("fontSize").and_then(|v| v.as_str()) {
                            elem.push_attribute(("fontSize", size));
                        }
                        if let Some(ls) = attrs.get("letterSpacing").and_then(|v| v.as_str()) {
                            elem.push_attribute(("letterSpacing", ls));
                        }
                    }
                }
                "highlight" => {
                    if let Some(color) = mark_obj
                        .and_then(|m| m.get("attrs"))
                        .and_then(|v| v.get("color"))
                        .and_then(|v| v.as_str())
                    {
                        elem.push_attribute(("highlight", color));
                    }
                }
                "link" => {
                    if let Some(href) = mark_obj
                        .and_then(|m| m.get("attrs"))
                        .and_then(|v| v.get("href"))
                        .and_then(|v| v.as_str())
                    {
                        elem.push_attribute(("href", href));
                    }
                }
                _ => {} // unknown mark, skip
            }
        }
    }

    let text = obj.get("text").and_then(|v| v.as_str()).unwrap_or("");

    writer
        .write_event(Event::Start(elem))
        .map_err(|e| WpdocError::Xml(e.to_string()))?;

    writer
        .write_event(Event::Text(BytesText::new(text)))
        .map_err(|e| WpdocError::Xml(e.to_string()))?;

    writer
        .write_event(Event::End(BytesEnd::new("text")))
        .map_err(|e| WpdocError::Xml(e.to_string()))?;

    Ok(())
}

fn write_image(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    obj: &Map<String, Value>,
) -> Result<(), WpdocError> {
    let mut elem = BytesStart::new("image");

    if let Some(attrs) = obj.get("attrs").and_then(|v| v.as_object()) {
        if let Some(src) = attrs.get("src").and_then(|v| v.as_str()) {
            elem.push_attribute(("src", src));
        }
        if let Some(alt) = attrs.get("alt").and_then(|v| v.as_str()) {
            if !alt.is_empty() {
                elem.push_attribute(("alt", alt));
            }
        }
        if let Some(title) = attrs.get("title").and_then(|v| v.as_str()) {
            if !title.is_empty() {
                elem.push_attribute(("title", title));
            }
        }
        if let Some(w) = attrs.get("width") {
            if !w.is_null() {
                let w_str = match w {
                    Value::Number(n) => n.to_string(),
                    Value::String(s) => s.clone(),
                    _ => String::new(),
                };
                if !w_str.is_empty() {
                    elem.push_attribute(("width", w_str.as_str()));
                }
            }
        }
        if let Some(h) = attrs.get("height") {
            if !h.is_null() {
                let h_str = match h {
                    Value::Number(n) => n.to_string(),
                    Value::String(s) => s.clone(),
                    _ => String::new(),
                };
                if !h_str.is_empty() {
                    elem.push_attribute(("height", h_str.as_str()));
                }
            }
        }
    }

    writer
        .write_event(Event::Empty(elem))
        .map_err(|e| WpdocError::Xml(e.to_string()))?;

    Ok(())
}
