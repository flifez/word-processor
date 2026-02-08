mod reader;
mod writer;

#[cfg(test)]
mod tests;

pub use reader::{xml_to_styles, xml_to_tiptap_json};
pub use writer::{styles_to_xml, tiptap_json_to_xml};

use crate::error::WpdocError;
use quick_xml::events::BytesStart;

pub(crate) const XMLNS: &str = "urn:wordprocessor:document:2";
pub(crate) const VERSION: &str = "2";

pub(crate) fn elem_name(e: &BytesStart) -> Result<String, WpdocError> {
    String::from_utf8(e.name().as_ref().to_vec()).map_err(|e| WpdocError::Xml(e.to_string()))
}

pub(crate) fn parse_pt(val: &str) -> f64 {
    let trimmed = val.trim_end_matches("pt");
    trimmed.parse::<f64>().unwrap_or(0.0)
}

pub(crate) fn parse_px(val: &str) -> i64 {
    let trimmed = val.trim_end_matches("px");
    trimmed
        .parse::<f64>()
        .map(|f| f.round() as i64)
        .unwrap_or(0)
}

pub(crate) fn format_f64(v: f64) -> String {
    if v == v.floor() {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}
