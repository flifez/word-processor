use crate::error::WpdocError;
use crate::models::styles::{DocDefaults, StyleDef};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde_json::{Map, Value};

use super::{elem_name, parse_pt, parse_px};

/// Convert XML v2 string back to TipTap JSON, extracting doc defaults.
pub fn xml_to_tiptap_json(xml: &str) -> Result<(Value, DocDefaults), WpdocError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    // Find <document> element
    let doc_start = loop {
        match reader.read_event() {
            Ok(Event::Decl(_)) => continue,
            Ok(Event::Start(e)) => {
                let name = elem_name(&e)?;
                if name == "document" {
                    break e.into_owned();
                }
                return Err(WpdocError::Xml(format!(
                    "Expected <document>, got <{}>",
                    name
                )));
            }
            Ok(Event::Eof) => return Err(WpdocError::Xml("Empty XML document".to_string())),
            Err(e) => return Err(WpdocError::Xml(e.to_string())),
            _ => continue,
        }
    };

    // Parse doc defaults from attributes (skip xmlns, version)
    let doc_defaults = parse_doc_defaults(&doc_start)?;

    // Parse content elements
    let mut content: Vec<Value> = Vec::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let name = elem_name(e)?;
                match name.as_str() {
                    "paragraph" => content.push(read_paragraph(&mut reader, e)?),
                    "heading" => content.push(read_heading(&mut reader, e)?),
                    "blockquote" => content.push(read_blockquote(&mut reader)?),
                    "list" => content.push(read_list(&mut reader, e)?),
                    "text" => content.push(read_text_element(&mut reader, e)?),
                    _ => skip_to_end(&mut reader, &name)?,
                }
            }
            Ok(Event::Empty(ref e)) => {
                let name = elem_name(e)?;
                match name.as_str() {
                    "paragraph" => content.push(empty_block_from_attrs("paragraph", e)?),
                    "heading" => content.push(empty_heading_from_attrs(e)?),
                    "break" => content.push(serde_json::json!({"type": "hardBreak"})),
                    "rule" => content.push(serde_json::json!({"type": "horizontalRule"})),
                    "image" => content.push(read_image_empty(e)?),
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let name = String::from_utf8(e.name().as_ref().to_vec())
                    .map_err(|e| WpdocError::Xml(e.to_string()))?;
                if name == "document" {
                    break;
                }
            }
            Ok(Event::Text(_)) => {}
            Ok(Event::Eof) => break,
            Err(e) => return Err(WpdocError::Xml(e.to_string())),
            _ => {}
        }
    }

    let mut doc = Map::new();
    doc.insert("type".to_string(), Value::String("doc".to_string()));
    if !content.is_empty() {
        doc.insert("content".to_string(), Value::Array(content));
    }

    Ok((Value::Object(doc), doc_defaults))
}

/// Parse Styles.xml back to Vec<StyleDef>.
pub fn xml_to_styles(xml: &str) -> Result<Vec<StyleDef>, WpdocError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut styles: Vec<StyleDef> = Vec::new();

    // Find <styles> root
    loop {
        match reader.read_event() {
            Ok(Event::Decl(_)) => continue,
            Ok(Event::Start(ref e)) => {
                let name = elem_name(e)?;
                if name == "styles" {
                    break;
                }
                return Err(WpdocError::Xml(format!(
                    "Expected <styles>, got <{}>",
                    name
                )));
            }
            Ok(Event::Empty(ref e)) => {
                let name = elem_name(e)?;
                if name == "styles" {
                    // Empty styles element
                    return Ok(styles);
                }
                return Err(WpdocError::Xml(format!(
                    "Expected <styles>, got <{}>",
                    name
                )));
            }
            Ok(Event::Eof) => return Err(WpdocError::Xml("Empty styles XML".to_string())),
            Err(e) => return Err(WpdocError::Xml(e.to_string())),
            _ => continue,
        }
    }

    // Read style elements
    loop {
        match reader.read_event() {
            Ok(Event::Empty(ref e)) => {
                let name = elem_name(e)?;
                if name == "style" {
                    styles.push(parse_style_from_start(e)?);
                }
            }
            Ok(Event::Start(ref e)) => {
                let name = elem_name(e)?;
                if name == "style" {
                    let style = parse_style_from_start(e)?;
                    skip_to_end(&mut reader, "style")?;
                    styles.push(style);
                }
            }
            Ok(Event::End(ref e)) => {
                let name = String::from_utf8(e.name().as_ref().to_vec())
                    .map_err(|e| WpdocError::Xml(e.to_string()))?;
                if name == "styles" {
                    break;
                }
            }
            Ok(Event::Text(_)) => {}
            Ok(Event::Eof) => break,
            Err(e) => return Err(WpdocError::Xml(e.to_string())),
            _ => {}
        }
    }

    Ok(styles)
}

// ============================================================================
// Reader helpers
// ============================================================================

fn parse_doc_defaults(start: &BytesStart) -> Result<DocDefaults, WpdocError> {
    let mut defaults = DocDefaults::default();

    for attr_result in start.attributes() {
        let attr = attr_result.map_err(|e| WpdocError::Xml(e.to_string()))?;
        let key = String::from_utf8(attr.key.as_ref().to_vec())
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
        let val = attr
            .unescape_value()
            .map_err(|e| WpdocError::Xml(e.to_string()))?
            .into_owned();

        match key.as_str() {
            "fontFamily" => defaults.font_family = val,
            "fontSize" => defaults.font_size = val,
            "color" => defaults.color = val,
            "lineHeight" => {
                defaults.line_height = val.parse::<f64>().unwrap_or(1.5);
            }
            "xmlns" | "version" => {} // skip namespace attrs
            _ => {}
        }
    }

    Ok(defaults)
}

fn parse_style_from_start(e: &BytesStart) -> Result<StyleDef, WpdocError> {
    let mut style = StyleDef::empty("");

    for attr_result in e.attributes() {
        let attr = attr_result.map_err(|e| WpdocError::Xml(e.to_string()))?;
        let key = String::from_utf8(attr.key.as_ref().to_vec())
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
        let val = attr
            .unescape_value()
            .map_err(|e| WpdocError::Xml(e.to_string()))?
            .into_owned();

        match key.as_str() {
            "name" => style.name = val,
            "extends" => style.extends = Some(val),
            "fontFamily" => style.font_family = Some(val),
            "fontSize" => style.font_size = Some(val),
            "color" => style.color = Some(val),
            "lineHeight" => style.line_height = val.parse::<f64>().ok(),
            "bold" => style.bold = Some(val == "true"),
            "italic" => style.italic = Some(val == "true"),
            "underline" => style.underline = Some(val == "true"),
            "strikethrough" => style.strikethrough = Some(val == "true"),
            "textAlign" => style.text_align = Some(val),
            "marginLeft" => style.margin_left = Some(val),
            "marginRight" => style.margin_right = Some(val),
            "textIndent" => style.text_indent = Some(val),
            "spaceBefore" => style.space_before = Some(val),
            "spaceAfter" => style.space_after = Some(val),
            "letterSpacing" => style.letter_spacing = Some(val),
            "textTransform" => style.text_transform = Some(val),
            "lineSpacing" => style.line_spacing = Some(val),
            "fontStyle" => style.font_style = Some(val),
            _ => {}
        }
    }

    Ok(style)
}

fn skip_to_end(reader: &mut Reader<&[u8]>, tag_name: &str) -> Result<(), WpdocError> {
    let mut depth = 1u32;
    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let n = elem_name(e)?;
                if n == tag_name {
                    depth += 1;
                }
            }
            Ok(Event::End(ref e)) => {
                let n = String::from_utf8(e.name().as_ref().to_vec())
                    .map_err(|e| WpdocError::Xml(e.to_string()))?;
                if n == tag_name {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(());
                    }
                }
            }
            Ok(Event::Eof) => {
                return Err(WpdocError::Xml(format!(
                    "Unexpected EOF in <{}>",
                    tag_name
                )))
            }
            Err(e) => return Err(WpdocError::Xml(e.to_string())),
            _ => {}
        }
    }
}

fn read_paragraph(
    reader: &mut Reader<&[u8]>,
    start: &BytesStart,
) -> Result<Value, WpdocError> {
    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String("paragraph".to_string()));

    let _ = start; // attrs are handled via <properties> child

    let mut content: Vec<Value> = Vec::new();
    let mut attrs = Map::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let name = elem_name(e)?;
                match name.as_str() {
                    "text" => content.push(read_text_element(reader, e)?),
                    "properties" => {
                        merge_properties_into_attrs(&mut attrs, e)?;
                        skip_to_end(reader, "properties")?;
                    }
                    _ => skip_to_end(reader, &name)?,
                }
            }
            Ok(Event::Empty(ref e)) => {
                let name = elem_name(e)?;
                match name.as_str() {
                    "break" => content.push(serde_json::json!({"type": "hardBreak"})),
                    "image" => content.push(read_image_empty(e)?),
                    "properties" => merge_properties_into_attrs(&mut attrs, e)?,
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let name = String::from_utf8(e.name().as_ref().to_vec())
                    .map_err(|e| WpdocError::Xml(e.to_string()))?;
                if name == "paragraph" {
                    break;
                }
            }
            Ok(Event::Text(_)) => {}
            Ok(Event::Eof) => break,
            Err(e) => return Err(WpdocError::Xml(e.to_string())),
            _ => {}
        }
    }

    if !attrs.is_empty() {
        obj.insert("attrs".to_string(), Value::Object(attrs));
    }
    if !content.is_empty() {
        obj.insert("content".to_string(), Value::Array(content));
    }

    Ok(Value::Object(obj))
}

fn read_heading(
    reader: &mut Reader<&[u8]>,
    start: &BytesStart,
) -> Result<Value, WpdocError> {
    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String("heading".to_string()));

    let mut attrs = Map::new();

    // Get level from attributes
    for attr_result in start.attributes() {
        let attr = attr_result.map_err(|e| WpdocError::Xml(e.to_string()))?;
        let key = String::from_utf8(attr.key.as_ref().to_vec())
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
        let val = attr
            .unescape_value()
            .map_err(|e| WpdocError::Xml(e.to_string()))?
            .into_owned();

        if key == "level" {
            let level = val.parse::<i64>().unwrap_or(1);
            attrs.insert("level".to_string(), Value::Number(level.into()));
        }
    }

    let mut content: Vec<Value> = Vec::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let name = elem_name(e)?;
                match name.as_str() {
                    "text" => content.push(read_text_element(reader, e)?),
                    "properties" => {
                        merge_properties_into_attrs(&mut attrs, e)?;
                        skip_to_end(reader, "properties")?;
                    }
                    _ => skip_to_end(reader, &name)?,
                }
            }
            Ok(Event::Empty(ref e)) => {
                let name = elem_name(e)?;
                match name.as_str() {
                    "break" => content.push(serde_json::json!({"type": "hardBreak"})),
                    "properties" => merge_properties_into_attrs(&mut attrs, e)?,
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let name = String::from_utf8(e.name().as_ref().to_vec())
                    .map_err(|e| WpdocError::Xml(e.to_string()))?;
                if name == "heading" {
                    break;
                }
            }
            Ok(Event::Text(_)) => {}
            Ok(Event::Eof) => break,
            Err(e) => return Err(WpdocError::Xml(e.to_string())),
            _ => {}
        }
    }

    if !attrs.is_empty() {
        obj.insert("attrs".to_string(), Value::Object(attrs));
    }
    if !content.is_empty() {
        obj.insert("content".to_string(), Value::Array(content));
    }

    Ok(Value::Object(obj))
}

fn read_blockquote(reader: &mut Reader<&[u8]>) -> Result<Value, WpdocError> {
    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String("blockquote".to_string()));

    let mut content: Vec<Value> = Vec::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let name = elem_name(e)?;
                match name.as_str() {
                    "paragraph" => content.push(read_paragraph(reader, e)?),
                    "heading" => content.push(read_heading(reader, e)?),
                    "list" => content.push(read_list(reader, e)?),
                    _ => skip_to_end(reader, &name)?,
                }
            }
            Ok(Event::Empty(ref e)) => {
                let name = elem_name(e)?;
                match name.as_str() {
                    "paragraph" => content.push(empty_block_from_attrs("paragraph", e)?),
                    "break" => content.push(serde_json::json!({"type": "hardBreak"})),
                    "rule" => content.push(serde_json::json!({"type": "horizontalRule"})),
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let name = String::from_utf8(e.name().as_ref().to_vec())
                    .map_err(|e| WpdocError::Xml(e.to_string()))?;
                if name == "blockquote" {
                    break;
                }
            }
            Ok(Event::Text(_)) => {}
            Ok(Event::Eof) => break,
            Err(e) => return Err(WpdocError::Xml(e.to_string())),
            _ => {}
        }
    }

    if !content.is_empty() {
        obj.insert("content".to_string(), Value::Array(content));
    }

    Ok(Value::Object(obj))
}

fn read_list(
    reader: &mut Reader<&[u8]>,
    start: &BytesStart,
) -> Result<Value, WpdocError> {
    let mut list_type = "bulletList".to_string();
    let mut attrs = Map::new();

    for attr_result in start.attributes() {
        let attr = attr_result.map_err(|e| WpdocError::Xml(e.to_string()))?;
        let key = String::from_utf8(attr.key.as_ref().to_vec())
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
        let val = attr
            .unescape_value()
            .map_err(|e| WpdocError::Xml(e.to_string()))?
            .into_owned();

        match key.as_str() {
            "type" => {
                list_type = if val == "ordered" {
                    "orderedList".to_string()
                } else {
                    "bulletList".to_string()
                };
            }
            "start" => {
                if let Ok(n) = val.parse::<i64>() {
                    if n != 1 {
                        attrs.insert("start".to_string(), Value::Number(n.into()));
                    }
                }
            }
            _ => {}
        }
    }

    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String(list_type));
    if !attrs.is_empty() {
        obj.insert("attrs".to_string(), Value::Object(attrs));
    }

    let mut content: Vec<Value> = Vec::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let name = elem_name(e)?;
                match name.as_str() {
                    "item" => content.push(read_list_item(reader)?),
                    _ => skip_to_end(reader, &name)?,
                }
            }
            Ok(Event::Empty(ref e)) => {
                let name = elem_name(e)?;
                if name == "item" {
                    content.push(serde_json::json!({"type": "listItem"}));
                }
            }
            Ok(Event::End(ref e)) => {
                let name = String::from_utf8(e.name().as_ref().to_vec())
                    .map_err(|e| WpdocError::Xml(e.to_string()))?;
                if name == "list" {
                    break;
                }
            }
            Ok(Event::Text(_)) => {}
            Ok(Event::Eof) => break,
            Err(e) => return Err(WpdocError::Xml(e.to_string())),
            _ => {}
        }
    }

    if !content.is_empty() {
        obj.insert("content".to_string(), Value::Array(content));
    }

    Ok(Value::Object(obj))
}

fn read_list_item(reader: &mut Reader<&[u8]>) -> Result<Value, WpdocError> {
    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String("listItem".to_string()));

    let mut content: Vec<Value> = Vec::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let name = elem_name(e)?;
                match name.as_str() {
                    "paragraph" => content.push(read_paragraph(reader, e)?),
                    "heading" => content.push(read_heading(reader, e)?),
                    "list" => content.push(read_list(reader, e)?),
                    "blockquote" => content.push(read_blockquote(reader)?),
                    _ => skip_to_end(reader, &name)?,
                }
            }
            Ok(Event::Empty(ref e)) => {
                let name = elem_name(e)?;
                match name.as_str() {
                    "paragraph" => content.push(empty_block_from_attrs("paragraph", e)?),
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let name = String::from_utf8(e.name().as_ref().to_vec())
                    .map_err(|e| WpdocError::Xml(e.to_string()))?;
                if name == "item" {
                    break;
                }
            }
            Ok(Event::Text(_)) => {}
            Ok(Event::Eof) => break,
            Err(e) => return Err(WpdocError::Xml(e.to_string())),
            _ => {}
        }
    }

    if !content.is_empty() {
        obj.insert("content".to_string(), Value::Array(content));
    }

    Ok(Value::Object(obj))
}

fn read_text_element(
    reader: &mut Reader<&[u8]>,
    start: &BytesStart,
) -> Result<Value, WpdocError> {
    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String("text".to_string()));

    let mut marks: Vec<Value> = Vec::new();
    let mut text_style_attrs = Map::new();

    for attr_result in start.attributes() {
        let attr = attr_result.map_err(|e| WpdocError::Xml(e.to_string()))?;
        let key = String::from_utf8(attr.key.as_ref().to_vec())
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
        let val = attr
            .unescape_value()
            .map_err(|e| WpdocError::Xml(e.to_string()))?
            .into_owned();

        match key.as_str() {
            "bold" if val == "true" => {
                marks.push(serde_json::json!({"type": "bold"}));
            }
            "italic" if val == "true" => {
                marks.push(serde_json::json!({"type": "italic"}));
            }
            "underline" if val == "true" => {
                marks.push(serde_json::json!({"type": "underline"}));
            }
            "strikethrough" if val == "true" => {
                marks.push(serde_json::json!({"type": "strike"}));
            }
            "subscript" if val == "true" => {
                marks.push(serde_json::json!({"type": "subscript"}));
            }
            "superscript" if val == "true" => {
                marks.push(serde_json::json!({"type": "superscript"}));
            }
            "color" => {
                text_style_attrs.insert("color".to_string(), Value::String(val));
            }
            "fontFamily" => {
                text_style_attrs.insert("fontFamily".to_string(), Value::String(val));
            }
            "fontSize" => {
                text_style_attrs.insert("fontSize".to_string(), Value::String(val));
            }
            "letterSpacing" => {
                text_style_attrs.insert("letterSpacing".to_string(), Value::String(val));
            }
            "highlight" => {
                marks.push(
                    serde_json::json!({"type": "highlight", "attrs": {"color": val}}),
                );
            }
            "href" => {
                marks.push(serde_json::json!({"type": "link", "attrs": {"href": val, "target": "_blank", "rel": "noopener noreferrer nofollow", "class": null}}));
            }
            _ => {}
        }
    }

    // If we collected textStyle attrs, add the textStyle mark
    if !text_style_attrs.is_empty() {
        marks.push(
            serde_json::json!({"type": "textStyle", "attrs": Value::Object(text_style_attrs)}),
        );
    }

    if !marks.is_empty() {
        obj.insert("marks".to_string(), Value::Array(marks));
    }

    // Read text content
    let mut text_content = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Text(ref e)) => {
                text_content.push_str(
                    &e.unescape()
                        .map_err(|e| WpdocError::Xml(e.to_string()))?
                        .into_owned(),
                );
            }
            Ok(Event::End(ref e)) => {
                let name = String::from_utf8(e.name().as_ref().to_vec())
                    .map_err(|e| WpdocError::Xml(e.to_string()))?;
                if name == "text" {
                    break;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(WpdocError::Xml(e.to_string())),
            _ => {}
        }
    }

    obj.insert("text".to_string(), Value::String(text_content));

    Ok(Value::Object(obj))
}

fn empty_block_from_attrs(block_type: &str, _e: &BytesStart) -> Result<Value, WpdocError> {
    let mut obj = Map::new();
    obj.insert(
        "type".to_string(),
        Value::String(block_type.to_string()),
    );
    Ok(Value::Object(obj))
}

fn empty_heading_from_attrs(e: &BytesStart) -> Result<Value, WpdocError> {
    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String("heading".to_string()));

    let mut attrs = Map::new();
    for attr_result in e.attributes() {
        let attr = attr_result.map_err(|er| WpdocError::Xml(er.to_string()))?;
        let key = String::from_utf8(attr.key.as_ref().to_vec())
            .map_err(|er| WpdocError::Xml(er.to_string()))?;
        let val = attr
            .unescape_value()
            .map_err(|er| WpdocError::Xml(er.to_string()))?
            .into_owned();

        if key == "level" {
            let level = val.parse::<i64>().unwrap_or(1);
            attrs.insert("level".to_string(), Value::Number(level.into()));
        }
    }

    if !attrs.is_empty() {
        obj.insert("attrs".to_string(), Value::Object(attrs));
    }

    Ok(Value::Object(obj))
}

fn read_image_empty(e: &BytesStart) -> Result<Value, WpdocError> {
    let mut attrs = Map::new();

    for attr_result in e.attributes() {
        let attr = attr_result.map_err(|er| WpdocError::Xml(er.to_string()))?;
        let key = String::from_utf8(attr.key.as_ref().to_vec())
            .map_err(|er| WpdocError::Xml(er.to_string()))?;
        let val = attr
            .unescape_value()
            .map_err(|er| WpdocError::Xml(er.to_string()))?
            .into_owned();

        match key.as_str() {
            "src" | "alt" | "title" => {
                attrs.insert(key, Value::String(val));
            }
            "width" | "height" => {
                if let Ok(n) = val.parse::<i64>() {
                    attrs.insert(key, Value::Number(n.into()));
                } else {
                    attrs.insert(key, Value::String(val));
                }
            }
            _ => {}
        }
    }

    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String("image".to_string()));
    if !attrs.is_empty() {
        obj.insert("attrs".to_string(), Value::Object(attrs));
    }

    Ok(Value::Object(obj))
}

/// Convert <properties> attributes back into TipTap attrs.
fn merge_properties_into_attrs(
    attrs: &mut Map<String, Value>,
    e: &BytesStart,
) -> Result<(), WpdocError> {
    for attr_result in e.attributes() {
        let attr = attr_result.map_err(|e| WpdocError::Xml(e.to_string()))?;
        let key = String::from_utf8(attr.key.as_ref().to_vec())
            .map_err(|e| WpdocError::Xml(e.to_string()))?;
        let val = attr
            .unescape_value()
            .map_err(|e| WpdocError::Xml(e.to_string()))?
            .into_owned();

        match key.as_str() {
            "textAlign" => {
                attrs.insert("textAlign".to_string(), Value::String(val));
            }
            "marginLeft" => {
                let px = parse_px(&val);
                if px != 0 {
                    attrs.insert("indent".to_string(), Value::Number(px.into()));
                }
            }
            "textIndent" => {
                let px = parse_px(&val);
                if px != 0 {
                    attrs.insert("hangingIndent".to_string(), Value::Number(px.into()));
                }
            }
            "lineSpacing" => {
                if let Ok(v) = val.parse::<f64>() {
                    attrs.insert(
                        "lineSpacing".to_string(),
                        Value::Number(serde_json::Number::from_f64(v).unwrap_or(1.into())),
                    );
                }
            }
            "spaceBefore" => {
                let pt = parse_pt(&val);
                attrs.insert(
                    "spaceBefore".to_string(),
                    Value::Number(serde_json::Number::from_f64(pt).unwrap_or(0.into())),
                );
            }
            "spaceAfter" => {
                let pt = parse_pt(&val);
                attrs.insert(
                    "spaceAfter".to_string(),
                    Value::Number(serde_json::Number::from_f64(pt).unwrap_or(0.into())),
                );
            }
            "textTransform" => {
                attrs.insert("textTransform".to_string(), Value::String(val));
            }
            _ => {}
        }
    }

    Ok(())
}
