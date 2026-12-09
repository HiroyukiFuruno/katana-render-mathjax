import { runRustFactsHostCli } from "katana-render-validation/native-build/rust-facts-host";
import { mathjaxRustFactsHostProfile } from "../mathjax/owner-profile";

if (import.meta.main && process.argv.length > 2) runRustFactsHostCli(mathjaxRustFactsHostProfile);
