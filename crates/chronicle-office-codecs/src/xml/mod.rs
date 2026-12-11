//! XML processing module.

pub mod dom;

pub use dom::{XEl, XNode, XmlParseError, escape_xml, parse_xml, unescape_xml};
