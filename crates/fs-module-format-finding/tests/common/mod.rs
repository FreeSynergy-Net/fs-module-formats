//! Shared helpers of the finding rows: small declarations made by hand, never a list of real formats.

use fs_core_format::{Ending, FormatSpec, MagicRule};
use fs_core_value::{CheckedName, KindKey, MediaType};
use fs_module_format_finding::PackageId;

pub fn media(text: &str) -> MediaType {
    MediaType::parse(text).expect("a media type")
}

/// A declaration that is in order apart from what a row adds.
pub fn spec(media_type: &str, endings: &[&str], rules: Vec<MagicRule>) -> FormatSpec {
    let mut spec = FormatSpec::new(media(media_type));
    spec.reads = true;
    spec.shapes = vec![KindKey::parse("document").expect("a kind key")];
    spec.endings = endings
        .iter()
        .map(|text| Ending::new(text).expect("an ending"))
        .collect();
    spec.magic = rules;
    spec
}

/// The media type names of the candidates that count, in their order.
pub fn counted(finding: &fs_module_format_finding::Finding) -> Vec<String> {
    finding
        .counting()
        .map(|one| one.media_type.as_str().to_owned())
        .collect()
}

pub fn pkg(name: &str) -> PackageId {
    PackageId::new(name).expect("a package identity")
}
