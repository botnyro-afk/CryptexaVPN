// Sets the same version in package.json, src-tauri/tauri.conf.json and
// src-tauri/Cargo.toml, so the CI version check always passes.
//
// Usage: npm run version:set -- 1.2.3

import { readFileSync, writeFileSync } from "node:fs"

const version = process.argv[2]
if (!version || !/^\d+\.\d+\.\d+$/.test(version)) {
  console.error("usage: npm run version:set -- 1.2.3")
  process.exit(1)
}

const targets = [
  ["package.json", /("version":\s*")[^"]+/],
  ["src-tauri/tauri.conf.json", /("version":\s*")[^"]+/],
  ["src-tauri/Cargo.toml", /(^version = ")[^"]+/m],
]

for (const [file, pattern] of targets) {
  const text = readFileSync(file, "utf8")
  if (!pattern.test(text)) {
    console.error(`could not find the version in ${file}`)
    process.exit(1)
  }
  writeFileSync(file, text.replace(pattern, `$1${version}`))
}

console.log(`version set to ${version} in package.json, tauri.conf.json and Cargo.toml`)
