pub const MATHJAX_JS_VERSION: &str = "4.1.3";
pub const MATHJAX_JS_CHECKSUM: &str =
    "23c036deccc0f2374834a47e4032e452419f3ac027bf17e17c104e2746b19f4c";
pub const MATHJAX_DOWNLOAD_URL: &str = "https://cdn.jsdelivr.net/npm/mathjax@4.1.3/tex-svg.js";

pub(crate) struct RuntimeAsset;

impl RuntimeAsset {
    pub(super) fn exists_with_matching_bytes(
        path: &std::path::Path,
        matches: impl FnOnce(&[u8]) -> Result<bool, String>,
    ) -> Result<bool, String> {
        match std::fs::read(path) {
            Ok(existing) => matches(&existing),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error.to_string()),
        }
    }
}
