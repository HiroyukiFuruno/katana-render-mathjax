import { RuntimeBundleDefinition } from "katana-diagram-bridge-scripts/bundle/runtime_bundle";

const MATHJAX_JS_RUNTIME = "src/markdown/mathjax_renderer/js_runtime";

export const MathJaxRuntimeBundleDefinition = {
  create(): RuntimeBundleDefinition {
    return new RuntimeBundleDefinition(
      "mathjax",
      "mathjax-runtime.min.js",
      [],
      MATHJAX_RUNTIME_ENTRYPOINT,
      `${MATHJAX_JS_RUNTIME}/render_mathjax.js`,
    );
  },
};

const MATHJAX_RUNTIME_ENTRYPOINT = `
`;
