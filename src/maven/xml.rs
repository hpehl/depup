//! Shared quick-xml text helpers.
//!
//! Since quick-xml 0.38, `Event::Text` no longer contains entity references.
//! Entities such as `&amp;` or `&#38;` arrive as separate `Event::GeneralRef`
//! events and must be resolved by the caller.

use anyhow::{Context, Result, bail};
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, BytesText};

/// Decodes a text event and returns its content.
pub fn text_content(e: &BytesText) -> Result<String> {
    Ok(e.decode()
        .context("Failed to decode XML text")?
        .into_owned())
}

/// Resolves a character reference (`&#38;`, `&#x26;`) or one of the five
/// predefined XML entities (`&amp;`, `&lt;`, `&gt;`, `&apos;`, `&quot;`).
pub fn resolve_entity(e: &BytesRef) -> Result<String> {
    if let Some(ch) = e
        .resolve_char_ref()
        .context("Invalid XML character reference")?
    {
        return Ok(ch.to_string());
    }
    let name = e.decode().context("Failed to decode XML entity")?;
    match resolve_predefined_entity(&name) {
        Some(value) => Ok(value.to_string()),
        None => bail!("Unknown XML entity: &{name};"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quick_xml::Reader;
    use quick_xml::events::Event;

    fn collect_text(xml: &str) -> Result<String> {
        let mut reader = Reader::from_str(xml);
        let mut buf = String::new();
        loop {
            match reader.read_event()? {
                Event::Text(e) => buf.push_str(&text_content(&e)?),
                Event::GeneralRef(e) => buf.push_str(&resolve_entity(&e)?),
                Event::Eof => break,
                _ => {}
            }
        }
        Ok(buf)
    }

    #[test]
    fn decodes_plain_text() {
        assert_eq!(collect_text("<a>1.2.3</a>").unwrap(), "1.2.3");
    }

    #[test]
    fn resolves_predefined_entities() {
        assert_eq!(
            collect_text("<a>&lt;a&gt; &amp; &apos;b&apos; &quot;c&quot;</a>").unwrap(),
            "<a> & 'b' \"c\""
        );
    }

    #[test]
    fn resolves_decimal_and_hex_char_refs() {
        assert_eq!(collect_text("<a>x&#38;y&#x26;z</a>").unwrap(), "x&y&z");
    }

    #[test]
    fn rejects_unknown_entity() {
        let err = collect_text("<a>&foo;</a>").unwrap_err();
        assert!(err.to_string().contains("Unknown XML entity"));
    }
}
