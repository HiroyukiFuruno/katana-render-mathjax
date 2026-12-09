import profile from "../../crates/katana-mathjax-rust-facts/owner-inputs.json" with { type: "json" };
import { stageRustFactsGitInputs } from "katana-render-validation/native-build/rust-facts-git-inputs";

type RustInput = Readonly<{ logical: string; path: string; sha256?: string }>;

function stageMathJaxRustFactsGitInputs(root: string, metadata: unknown): void {
  const entries: readonly RustInput[] = profile.rustInputs;
  const gitInputs = entries.filter(({ path }) => path.startsWith("target/rust-facts-git/"));
  const inputs = gitInputs
    .map(({ logical, path, sha256 }) => {
      const [, , packageName, revision, ...source] = path.split("/");
      if (!packageName || !revision || source.length === 0 || !sha256)
        throw new Error(`MathJax Rust facts Git input is unpinned: ${logical}`);
      return {
        logical,
        package: packageName,
        repository: `https://github.com/HiroyukiFuruno/${packageName}.git`,
        revision,
        source: source.join("/"),
      };
    });
  const staged = stageRustFactsGitInputs(root, metadata, inputs);
  for (const [index, requested] of gitInputs.entries()) {
    const actual = staged[index];
    if (!actual || actual.logical !== requested.logical || actual.path !== requested.path ||
        actual.sha256 !== requested.sha256) {
      throw new Error(`MathJax Rust facts Git input differs from the owner profile: ${requested.logical}`);
    }
  }
}

if (import.meta.main) {
  const [root, ...rest] = Bun.argv.slice(2);
  if (!root || rest.length !== 0) throw new Error("usage: rust-facts-owner-sources.ts <owner-root>");
  stageMathJaxRustFactsGitInputs(root, await Bun.stdin.json());
}
