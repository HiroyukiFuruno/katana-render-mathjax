use crate::markdown::mathjax_renderer::{MATHJAX_RUNTIME_CHECKSUM, MATHJAX_RUNTIME_VERSION};
use katana_render_support::runtime::RuntimeDescriptor;

pub(super) fn mathjax() -> RuntimeDescriptor {
    RuntimeDescriptor {
        name: "MathJax",
        version: MATHJAX_RUNTIME_VERSION,
        checksum: MATHJAX_RUNTIME_CHECKSUM,
        profile_id: "katana-mathjax-svg",
    }
}
