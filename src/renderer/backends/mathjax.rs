use crate::markdown::runtime_resource_loader::RuntimeResourceLoader as runtime_resource_loader;
use crate::markdown::{DiagramBlock, mathjax_renderer::MathJaxRendererOps};
use crate::renderer::api::{DiagramKind, RenderError, RenderInput, RenderOutput, Renderer};
use crate::renderer::runtime;
use katana_render_support::color_preset::DiagramColorPreset;
use katana_render_support::legacy::DiagramResult;
use katana_render_support::output::RenderOutputFactory;
use std::path::PathBuf;

const PACKAGE_VERSION: &str = env!("CARGO_PKG_VERSION");
const RUNTIME_BUNDLES_CHECKSUM: &str =
    include_str!("../../markdown/diagram_runtime/generated/runtime-bundles.sha256");

#[derive(Debug, Clone)]
pub struct MathJaxRenderer {
    runtime_path: PathBuf,
    bundled: bool,
}

impl MathJaxRenderer {
    pub fn with_runtime_path(runtime_path: PathBuf) -> Self {
        Self {
            runtime_path,
            bundled: false,
        }
    }
    pub(crate) fn with_bundled_runtime_path(runtime_path: PathBuf) -> Self {
        Self {
            runtime_path,
            bundled: true,
        }
    }
}

impl Renderer for MathJaxRenderer {
    fn render(&self, input: &RenderInput) -> Result<RenderOutput, RenderError> {
        if input.kind != DiagramKind::MathJax {
            return Err(RenderError::UnsupportedKind);
        }
        let runtime = runtime::mathjax();
        let (result, digest) = self.render_block(input);
        match result {
            Ok(svg) => RenderOutputFactory::from_diagram_result(
                input,
                DiagramResult::Ok(svg),
                runtime,
                PACKAGE_VERSION,
                RUNTIME_BUNDLES_CHECKSUM,
            )
            .map(|output| RenderOutputFactory::bind_resource(output, digest.as_deref())),
            Err(warning) => {
                let error_key = format!("error:{}:{warning}", digest.as_deref().unwrap_or(""));
                Ok(RenderOutputFactory::bind_resource(
                    RenderOutputFactory::from_raw_string(
                        input,
                        input.source.clone(),
                        warning,
                        runtime,
                        PACKAGE_VERSION,
                        RUNTIME_BUNDLES_CHECKSUM,
                    ),
                    Some(&error_key),
                ))
            }
        }
    }
}

impl MathJaxRenderer {
    fn render_block(&self, input: &RenderInput) -> (Result<String, String>, Option<String>) {
        let block = DiagramBlock {
            kind: crate::markdown::DiagramKind::MathJax,
            source: input.source.clone(),
        };
        if block.source.trim().is_empty() {
            return (Err("MathJax source is empty".to_string()), None);
        }
        let resource = match self.read_resource() {
            Ok(resource) => resource,
            Err(error) => return (Err(error), None),
        };
        let preset = DiagramColorPreset::for_render_input(input);
        let result = MathJaxRendererOps::render_mathjax_with_loaded(
            &block,
            &preset,
            MathJaxRenderConfig::display(input),
            &resource,
        );
        (result, resource.into_digest())
    }
    fn read_resource(
        &self,
    ) -> Result<crate::markdown::runtime_resource_loader::LoadedResource, String> {
        runtime_resource_loader::load(
            &self.runtime_path,
            self.bundled
                .then_some(crate::markdown::mathjax_renderer::bundled_script()),
        )
        .map_err(|error| self.resource_error(error))
    }

    fn resource_error(&self, error: std::io::Error) -> String {
        if error.kind() == std::io::ErrorKind::NotFound {
            return format!(
                "MathJax runtime asset is not installed: {}",
                self.runtime_path.display()
            );
        }
        format!(
            "MathJax runtime asset could not be read: {}: {error}",
            self.runtime_path.display()
        )
    }
}

struct MathJaxRenderConfig;

impl MathJaxRenderConfig {
    fn display(input: &RenderInput) -> bool {
        input
            .config
            .vendor_config
            .get("display")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::api::{RenderConfig, RenderContext, RenderPolicy};

    #[test]
    fn display_config_accepts_only_boolean_values() {
        assert!(MathJaxRenderConfig::display(&input(serde_json::json!({
            "display": true
        }))));
        assert!(!MathJaxRenderConfig::display(&input(serde_json::json!({
            "display": "true"
        }))));
        assert!(!MathJaxRenderConfig::display(&input(serde_json::json!({}))));
    }

    #[test]
    fn bundled_renderer_uses_the_embedded_runtime_fixture() -> Result<(), RenderError> {
        let mut input = input(serde_json::json!({"display": false}));
        input.source = "x^2".to_string();
        let renderer = MathJaxRenderer::with_bundled_runtime_path(
            std::env::temp_dir().join("mathjax-bundled-test.js"),
        );

        let output = renderer.render(&input)?;

        assert!(output.svg.contains("<svg"));
        assert!(output.diagnostics.errors.is_empty());
        Ok(())
    }

    fn input(vendor_config: serde_json::Value) -> RenderInput {
        RenderInput {
            kind: DiagramKind::MathJax,
            source: String::new(),
            config: RenderConfig { vendor_config },
            policy: RenderPolicy::default(),
            context: RenderContext::default(),
        }
    }
}
