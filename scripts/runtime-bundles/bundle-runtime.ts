import { runRuntimeBundleProgram } from "katana-diagram-bridge-scripts/bundle/bundle-runtime";
import { MathJaxRuntimeBundleDefinition } from "../../src/markdown/diagram_runtime/source/mathjax/runtime_definition";

await runRuntimeBundleProgram(process.cwd(), process.argv.slice(2), {
  definitions: [MathJaxRuntimeBundleDefinition.create()],
  generatedDirectory: "src/markdown/diagram_runtime/generated",
  classicGenerationControlInputs: [
    "src/markdown/diagram_runtime/source/mathjax/runtime_definition.ts",
    "src/markdown/mathjax_renderer/js_runtime/render_mathjax.js",
  ],
});
