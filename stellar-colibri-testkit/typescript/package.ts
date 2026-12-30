// Compile with the standard libraries so computed properties such as
// Symbol.dispose have their real types during declaration generation.
import { dirname } from "node:path"
import ts from "npm:typescript@6.0.3"

if (Deno.args[0] === "--lib-dir") {
  // Only this directory from the pinned compiler cache needs read access.
  console.log(dirname(ts.sys.getExecutingFilePath()))
  Deno.exit(0)
}

const out = "target/env-web/"
function compile(file: string, emit: boolean) {
  const program = ts.createProgram([out + file], {
    target: ts.ScriptTarget.ES2022,
    module: ts.ModuleKind.NodeNext,
    lib: ["lib.es2022.d.ts", "lib.dom.d.ts", "lib.esnext.disposable.d.ts"],
    types: [],
    strict: true,
    declaration: true,
    noEmitOnError: true,
    noEmit: !emit,
  })
  const errors = ts.getPreEmitDiagnostics(program)
  if (errors.length) {
    throw new Error(ts.formatDiagnostics(errors, {
      getCanonicalFileName: (name) => name,
      getCurrentDirectory: Deno.cwd,
      getNewLine: () => "\n",
    }))
  }
  if (emit && program.emit().emitSkipped) {
    throw new Error("Could not emit the TypeScript package")
  }
}

compile("mod.ts", true)
// Check the actual declarations as a consumer would. An isolated transpiler
// can emit an invalid .d.ts even for a valid TypeScript source module.
compile("mod.d.ts", false)
compile("server.d.ts", false)

const manifest = await Deno.readTextFile("Cargo.toml")
const version = /^version = "([\d.]+)"$/m.exec(manifest)?.[1]
if (!version) throw new Error("Missing workspace version")
const metadata = {
  name: "stellar-colibri-env",
  version,
  private: true,
  type: "module",
  types: "./mod.d.ts",
  main: "./mod.js",
  exports: {
    ".": { types: "./mod.d.ts", import: "./mod.js" },
    "./server": { types: "./server.d.ts", import: "./server.js" },
    "./wasm": "./stellar_colibri_env_bg.wasm",
  },
}
await Deno.writeTextFile(
  out + "package.json",
  JSON.stringify(metadata, null, 2) + "\n",
)
