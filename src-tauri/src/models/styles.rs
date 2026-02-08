use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocDefaults {
    pub font_family: String,
    pub font_size: String,
    pub color: String,
    pub line_height: f64,
}

impl Default for DocDefaults {
    fn default() -> Self {
        Self {
            font_family: "Sans-Serif".to_string(),
            font_size: "16px".to_string(),
            color: "#000000".to_string(),
            line_height: 1.5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleDef {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_height: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bold: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub italic: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub underline: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strikethrough: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_align: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_left: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_right: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_indent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub space_before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub space_after: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letter_spacing: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_transform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_spacing: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_style: Option<String>,
}

impl StyleDef {
    pub fn empty(name: &str) -> Self {
        Self {
            name: name.to_string(),
            extends: None,
            font_family: None,
            font_size: None,
            color: None,
            line_height: None,
            bold: None,
            italic: None,
            underline: None,
            strikethrough: None,
            text_align: None,
            margin_left: None,
            margin_right: None,
            text_indent: None,
            space_before: None,
            space_after: None,
            letter_spacing: None,
            text_transform: None,
            line_spacing: None,
            font_style: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResolvedStyle {
    pub font_family: String,
    pub font_size: String,
    pub color: String,
    pub line_height: f64,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub text_align: Option<String>,
    pub margin_left: Option<String>,
    pub margin_right: Option<String>,
    pub text_indent: Option<String>,
    pub space_before: Option<String>,
    pub space_after: Option<String>,
    pub letter_spacing: Option<String>,
    pub text_transform: Option<String>,
    pub line_spacing: Option<String>,
    pub font_style: Option<String>,
}

/// Walk the extends chain and merge overrides onto doc defaults.
pub fn resolve_cascade(
    doc_defaults: &DocDefaults,
    styles: &[StyleDef],
    style_name: &str,
) -> ResolvedStyle {
    // Build the chain from most-specific to least-specific
    let mut chain: Vec<&StyleDef> = Vec::new();
    let mut current_name = Some(style_name.to_string());

    while let Some(name) = current_name {
        if let Some(style) = styles.iter().find(|s| s.name == name) {
            current_name = style.extends.clone();
            chain.push(style);
        } else {
            break;
        }
        // Guard against circular extends
        if chain.len() > 20 {
            break;
        }
    }

    // Start from doc defaults, then apply from least-specific to most-specific
    let mut resolved = ResolvedStyle {
        font_family: doc_defaults.font_family.clone(),
        font_size: doc_defaults.font_size.clone(),
        color: doc_defaults.color.clone(),
        line_height: doc_defaults.line_height,
        bold: false,
        italic: false,
        underline: false,
        strikethrough: false,
        text_align: None,
        margin_left: None,
        margin_right: None,
        text_indent: None,
        space_before: None,
        space_after: None,
        letter_spacing: None,
        text_transform: None,
        line_spacing: None,
        font_style: None,
    };

    for style in chain.iter().rev() {
        if let Some(ref v) = style.font_family {
            resolved.font_family = v.clone();
        }
        if let Some(ref v) = style.font_size {
            resolved.font_size = v.clone();
        }
        if let Some(ref v) = style.color {
            resolved.color = v.clone();
        }
        if let Some(v) = style.line_height {
            resolved.line_height = v;
        }
        if let Some(v) = style.bold {
            resolved.bold = v;
        }
        if let Some(v) = style.italic {
            resolved.italic = v;
        }
        if let Some(v) = style.underline {
            resolved.underline = v;
        }
        if let Some(v) = style.strikethrough {
            resolved.strikethrough = v;
        }
        if let Some(ref v) = style.text_align {
            resolved.text_align = Some(v.clone());
        }
        if let Some(ref v) = style.margin_left {
            resolved.margin_left = Some(v.clone());
        }
        if let Some(ref v) = style.margin_right {
            resolved.margin_right = Some(v.clone());
        }
        if let Some(ref v) = style.text_indent {
            resolved.text_indent = Some(v.clone());
        }
        if let Some(ref v) = style.space_before {
            resolved.space_before = Some(v.clone());
        }
        if let Some(ref v) = style.space_after {
            resolved.space_after = Some(v.clone());
        }
        if let Some(ref v) = style.letter_spacing {
            resolved.letter_spacing = Some(v.clone());
        }
        if let Some(ref v) = style.text_transform {
            resolved.text_transform = Some(v.clone());
        }
        if let Some(ref v) = style.line_spacing {
            resolved.line_spacing = Some(v.clone());
        }
        if let Some(ref v) = style.font_style {
            resolved.font_style = Some(v.clone());
        }
    }

    resolved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_defaults_only() {
        let defaults = DocDefaults::default();
        let styles = vec![StyleDef::empty("normal")];

        let resolved = resolve_cascade(&defaults, &styles, "normal");
        assert_eq!(resolved.font_family, "Sans-Serif");
        assert_eq!(resolved.font_size, "16px");
        assert!(!resolved.bold);
    }

    #[test]
    fn test_resolve_with_extends() {
        let defaults = DocDefaults::default();
        let styles = vec![
            StyleDef {
                font_size: Some("24px".to_string()),
                bold: Some(true),
                ..StyleDef::empty("heading")
            },
            StyleDef {
                extends: Some("heading".to_string()),
                font_size: Some("32px".to_string()),
                ..StyleDef::empty("heading1")
            },
        ];

        let resolved = resolve_cascade(&defaults, &styles, "heading1");
        assert_eq!(resolved.font_size, "32px");
        assert!(resolved.bold); // inherited from "heading"
        assert_eq!(resolved.font_family, "Sans-Serif"); // from doc defaults
    }
}
