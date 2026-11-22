//! # Joaju Chem
//!
//! Chemical structure and SMILES depiction engine for Typst and SVG in Rust.
//! Parses `openchemlib` and `openbabel` code blocks or raw SMILES strings
//! and renders deterministic 2D SVG molecular diagrams.

use regex::Regex;

/// Canonical SemVer version of the crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod ffi;

/// Renders chemical SMILES or code block to 2D SVG representation.
///
/// Returns `Ok((detected_format, svg_string))` or an error message.
pub fn render_chem(
    raw_code: &str,
    forced_format: Option<&str>,
) -> Result<(String, String), String> {
    let re_fence = Regex::new(r"(?s)```(openchemlib|openbabel)\s*\n(.*?)```").unwrap();
    let (detected_format, content) = if let Some(caps) = re_fence.captures(raw_code) {
        let fmt = caps.get(1).map(|m| m.as_str()).unwrap_or("openchemlib");
        let body = caps.get(2).map(|m| m.as_str()).unwrap_or(raw_code);
        (fmt, body)
    } else {
        (forced_format.unwrap_or("openchemlib"), raw_code)
    };

    let clean_smiles: String = content
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.starts_with("%%") && !l.is_empty())
        .collect::<Vec<_>>()
        .join("");

    if clean_smiles.is_empty() {
        return Err("Código SMILES vazio ou não fornecido".to_string());
    }

    let mol = chematic_smiles::parse(&clean_smiles)
        .map_err(|e| format!("Erro no parsing SMILES: {:?}", e))?;
    let layout = chematic_depict::compute_layout(&mol);
    let svg = chematic_depict::render_svg(&mol, &layout);

    Ok((detected_format.to_string(), svg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_ethanol_smiles() {
        let smiles = "CCO";
        let (fmt, svg) = render_chem(smiles, None).expect("Failed to render ethanol");
        assert_eq!(fmt, "chem");
        assert!(svg.contains("<svg"));
    }

    #[test]
    fn test_render_code_block() {
        let block = "```chem\n%% width=300\nc1ccccc1\n```";
        let (fmt, svg) = render_chem(block, None).expect("Failed to render benzene block");
        assert_eq!(fmt, "chem");
        assert!(svg.contains("<svg"));
    }

    #[test]
    fn test_legacy_alias_fence_not_stripped() {
        let block = "```openbabel\nc1ccccc1\n```";
        let res = render_chem(block, None);
        assert!(res.is_err(), "Legacy alias openbabel must not be accepted as chem fence");
    }

    #[test]
    fn test_render_empty_fails() {
        let res = render_chem("", None);
        assert!(res.is_err());
    }
}
