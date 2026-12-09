use super::MathJaxRenderer;
use super::api::{DiagramKind, RenderError, Renderer};
use crate::markdown::mathjax_renderer::MathJaxRendererOps;
use std::path::PathBuf;

type RendererWithPath = (PathBuf, Box<dyn Renderer>);

pub struct RuntimePathResolver;

impl RuntimePathResolver {
    pub fn resolve_renderer(
        kind: DiagramKind,
        runtime_path: Option<PathBuf>,
        _plantuml_cache_dir: Option<PathBuf>,
    ) -> Result<RendererWithPath, RenderError> {
        if kind != DiagramKind::MathJax {
            return Err(RenderError::UnsupportedKind);
        }
        let env_value = if runtime_path.is_none() {
            std::env::var_os("MATHJAX_JS")
        } else {
            None
        };
        let bundled = runtime_path.is_none() && env_value.is_none();
        let path = match runtime_path {
            Some(path) => path,
            None => MathJaxRendererOps::resolve_mathjax_js_with_env(
                env_value,
                MathJaxRendererOps::default_install_path(),
            )
            .map_err(RenderError::RuntimeResolution)?,
        };
        let renderer = if bundled {
            MathJaxRenderer::with_bundled_runtime_path(path.clone())
        } else {
            MathJaxRenderer::with_runtime_path(path.clone())
        };
        Ok((path, Box::new(renderer)))
    }

    pub fn resolve(
        kind: DiagramKind,
        runtime_path: Option<PathBuf>,
    ) -> Result<PathBuf, RenderError> {
        if let Some(path) = runtime_path {
            return Ok(path);
        }
        if kind != DiagramKind::MathJax {
            return Err(RenderError::UnsupportedKind);
        }
        MathJaxRendererOps::resolve_mathjax_js().map_err(RenderError::RuntimeResolution)
    }
}
