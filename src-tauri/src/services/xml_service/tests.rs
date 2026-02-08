use super::*;
use crate::models::styles::{DocDefaults, StyleDef};
use serde_json::json;

fn defaults() -> DocDefaults {
    DocDefaults::default()
}

#[test]
fn test_simple_paragraph_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [
            {
                "type": "paragraph",
                "content": [
                    { "type": "text", "text": "Hello world" }
                ]
            }
        ]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    let (result, dd) = xml_to_tiptap_json(&xml).unwrap();

    assert_eq!(json, result);
    assert_eq!(dd.font_family, "Sans-Serif");
}

#[test]
fn test_bold_text_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [
            {
                "type": "paragraph",
                "content": [
                    {
                        "type": "text",
                        "text": "Bold text",
                        "marks": [{ "type": "bold" }]
                    }
                ]
            }
        ]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("bold=\"true\""));
    assert!(!xml.contains("marks="));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_multi_mark_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [
            {
                "type": "paragraph",
                "content": [
                    { "type": "text", "text": "Normal " },
                    {
                        "type": "text",
                        "text": "bold and italic",
                        "marks": [
                            { "type": "bold" },
                            { "type": "italic" }
                        ]
                    }
                ]
            }
        ]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_heading_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [
            {
                "type": "heading",
                "attrs": { "level": 1 },
                "content": [
                    { "type": "text", "text": "Title" }
                ]
            }
        ]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("<heading level=\"1\""));
    assert!(!xml.contains("style=\"heading1\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_image_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [
            {
                "type": "image",
                "attrs": {
                    "src": "assets/images/abc.png",
                    "alt": "test image",
                    "title": "Test"
                }
            }
        ]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("<image "));
    assert!(xml.contains("src=\"assets/images/abc.png\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_empty_document_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [
            { "type": "paragraph" }
        ]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_hard_break_and_rule() {
    let json = json!({
        "type": "doc",
        "content": [
            {
                "type": "paragraph",
                "content": [
                    { "type": "text", "text": "Before" },
                    { "type": "hardBreak" },
                    { "type": "text", "text": "After" }
                ]
            },
            { "type": "horizontalRule" },
            { "type": "paragraph" }
        ]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("<break") || xml.contains("<break/>")); // <break />
    assert!(xml.contains("<rule") || xml.contains("<rule/>")); // <rule />

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_paragraph_with_properties() {
    let json = json!({
        "type": "doc",
        "content": [
            {
                "type": "paragraph",
                "attrs": {
                    "textAlign": "center",
                    "indent": 38,
                    "hangingIndent": -20
                },
                "content": [
                    { "type": "text", "text": "Indented" }
                ]
            }
        ]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("<properties"));
    assert!(xml.contains("textAlign=\"center\""));
    assert!(xml.contains("marginLeft=\"38px\""));
    assert!(xml.contains("textIndent=\"-20px\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_text_style_marks_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [
            {
                "type": "paragraph",
                "content": [
                    {
                        "type": "text",
                        "text": "Styled",
                        "marks": [
                            {
                                "type": "textStyle",
                                "attrs": {
                                    "color": "#ff0000",
                                    "fontFamily": "Georgia",
                                    "fontSize": "20px"
                                }
                            }
                        ]
                    }
                ]
            }
        ]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("color=\"#ff0000\""));
    assert!(xml.contains("fontFamily=\"Georgia\""));
    assert!(xml.contains("fontSize=\"20px\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_doc_defaults_roundtrip() {
    let dd = DocDefaults {
        font_family: "Georgia".to_string(),
        font_size: "14px".to_string(),
        color: "#333333".to_string(),
        line_height: 1.8,
    };

    let json = json!({"type": "doc", "content": [{"type": "paragraph"}]});
    let xml = tiptap_json_to_xml(&json, &dd).unwrap();

    let (_, parsed_dd) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(parsed_dd.font_family, "Georgia");
    assert_eq!(parsed_dd.font_size, "14px");
    assert_eq!(parsed_dd.color, "#333333");
    assert!((parsed_dd.line_height - 1.8).abs() < f64::EPSILON);
}

#[test]
fn test_highlight_mark() {
    let json = json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "content": [{
                "type": "text",
                "text": "highlighted",
                "marks": [{"type": "highlight", "attrs": {"color": "#ffff00"}}]
            }]
        }]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("highlight=\"#ffff00\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_subscript_superscript_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "content": [
                {
                    "type": "text",
                    "text": "sub",
                    "marks": [{"type": "subscript"}]
                },
                {
                    "type": "text",
                    "text": "super",
                    "marks": [{"type": "superscript"}]
                }
            ]
        }]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("subscript=\"true\""));
    assert!(xml.contains("superscript=\"true\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_letter_spacing_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "content": [{
                "type": "text",
                "text": "spaced",
                "marks": [{
                    "type": "textStyle",
                    "attrs": { "letterSpacing": "2px" }
                }]
            }]
        }]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("letterSpacing=\"2px\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_blockquote_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [{
            "type": "blockquote",
            "content": [{
                "type": "paragraph",
                "content": [{"type": "text", "text": "Quoted text"}]
            }]
        }]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("<blockquote>"));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_bullet_list_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [{
            "type": "bulletList",
            "content": [
                {
                    "type": "listItem",
                    "content": [{
                        "type": "paragraph",
                        "content": [{"type": "text", "text": "First item"}]
                    }]
                },
                {
                    "type": "listItem",
                    "content": [{
                        "type": "paragraph",
                        "content": [{"type": "text", "text": "Second item"}]
                    }]
                }
            ]
        }]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("<list type=\"bullet\""));
    assert!(xml.contains("<item>"));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_ordered_list_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [{
            "type": "orderedList",
            "attrs": { "start": 5 },
            "content": [{
                "type": "listItem",
                "content": [{
                    "type": "paragraph",
                    "content": [{"type": "text", "text": "Fifth item"}]
                }]
            }]
        }]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("<list type=\"ordered\""));
    assert!(xml.contains("start=\"5\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_nested_list_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [{
            "type": "bulletList",
            "content": [{
                "type": "listItem",
                "content": [
                    {
                        "type": "paragraph",
                        "content": [{"type": "text", "text": "Parent"}]
                    },
                    {
                        "type": "bulletList",
                        "content": [{
                            "type": "listItem",
                            "content": [{
                                "type": "paragraph",
                                "content": [{"type": "text", "text": "Nested"}]
                            }]
                        }]
                    }
                ]
            }]
        }]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_link_mark_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "content": [{
                "type": "text",
                "text": "click here",
                "marks": [{
                    "type": "link",
                    "attrs": {
                        "href": "https://example.com",
                        "target": "_blank",
                        "rel": "noopener noreferrer nofollow",
                        "class": null
                    }
                }]
            }]
        }]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("href=\"https://example.com\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_paragraph_spacing_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "attrs": {
                "spaceBefore": 12.0,
                "spaceAfter": 8.0
            },
            "content": [{"type": "text", "text": "Spaced"}]
        }]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("spaceBefore=\"12pt\""));
    assert!(xml.contains("spaceAfter=\"8pt\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_text_transform_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "attrs": { "textTransform": "uppercase" },
            "content": [{"type": "text", "text": "UPPER"}]
        }]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("textTransform=\"uppercase\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_line_spacing_roundtrip() {
    let json = json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "attrs": { "lineSpacing": 2.0 },
            "content": [{"type": "text", "text": "Double spaced"}]
        }]
    });

    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();
    assert!(xml.contains("lineSpacing=\"2\""));

    let (result, _) = xml_to_tiptap_json(&xml).unwrap();
    assert_eq!(json, result);
}

#[test]
fn test_namespace_and_version() {
    let json = json!({"type": "doc", "content": [{"type": "paragraph"}]});
    let xml = tiptap_json_to_xml(&json, &defaults()).unwrap();

    assert!(xml.contains("xmlns=\"urn:wordprocessor:document:2\""));
    assert!(xml.contains("version=\"2\""));
}

#[test]
fn test_styles_xml_roundtrip() {
    let styles = vec![
        StyleDef {
            font_size: Some("32px".to_string()),
            bold: Some(true),
            color: Some("#1a1a2e".to_string()),
            ..StyleDef::empty("heading1")
        },
        StyleDef {
            extends: Some("heading1".to_string()),
            font_size: Some("24px".to_string()),
            ..StyleDef::empty("heading2")
        },
    ];

    let xml = styles_to_xml(&styles).unwrap();
    assert!(xml.contains("xmlns=\"urn:wordprocessor:document:2\""));
    assert!(xml.contains("name=\"heading1\""));
    assert!(xml.contains("name=\"heading2\""));
    assert!(xml.contains("extends=\"heading1\""));

    let parsed = xml_to_styles(&xml).unwrap();
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].name, "heading1");
    assert_eq!(parsed[0].font_size, Some("32px".to_string()));
    assert_eq!(parsed[0].bold, Some(true));
    assert_eq!(parsed[1].name, "heading2");
    assert_eq!(parsed[1].extends, Some("heading1".to_string()));
}

#[test]
fn test_empty_styles_xml_roundtrip() {
    let xml = styles_to_xml(&[]).unwrap();
    assert!(xml.contains("<styles"));

    let parsed = xml_to_styles(&xml).unwrap();
    assert!(parsed.is_empty());
}
