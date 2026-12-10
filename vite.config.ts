import { cloudflare } from "@cloudflare/vite-plugin";
import { defineConfig, type Plugin } from "vite";

// Vite 8.4 rewrites `import source x from "./x.wasm"` to `./x.wasm?source`
// and compiles it with a Node.js file reader that fails in Workers. Resolve
// the plain path instead so the Cloudflare plugin emits a CompiledWasm module.
const wasmSourcePhase: Plugin = {
  name: "wasm-source-phase",
  enforce: "pre",
  resolveId: {
    filter: { id: /\.wasm\?source$/u },
    handler(source, importer, options) {
      return this.resolve(source.slice(0, -"?source".length), importer, options);
    },
  },
};

// Bundles the Rust Worker that scripts/build-worker.sh writes to build/.
export default defineConfig({ plugins: [wasmSourcePhase, cloudflare()] });
