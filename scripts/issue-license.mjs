// Issues a Cryptexa Pro license key signed with the license private key.
//
// Usage:
//   node scripts/issue-license.mjs "Customer Name"
//   node scripts/issue-license.mjs "Customer Name" --key C:\path\to\cryptexa-license.key
//
// The private key is created once with:
//   npm run tauri signer generate -- -w %USERPROFILE%\.tauri\cryptexa-license.key --ci
// Keep it secret: anyone who has it can create Pro licenses.

import { execSync } from "node:child_process"
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs"
import { homedir, tmpdir } from "node:os"
import { join } from "node:path"

const args = process.argv.slice(2)
const name = args[0] && !args[0].startsWith("--") ? args[0] : undefined
const keyFlag = args.indexOf("--key")
const keyPath = keyFlag > -1 ? args[keyFlag + 1] : join(homedir(), ".tauri", "cryptexa-license.key")
const daysFlag = args.indexOf("--days")
const days = daysFlag > -1 ? Number(args[daysFlag + 1]) : 0

if (!name || !keyPath) {
  console.error('usage: node scripts/issue-license.mjs "Customer Name" [--key path] [--days 365]')
  process.exit(1)
}

const license = { v: 1, name }
if (days > 0) license.exp = Math.floor(Date.now() / 1000) + days * 86400
const payload = JSON.stringify(license)
const dir = mkdtempSync(join(tmpdir(), "cryptexa-license-"))
const file = join(dir, "license.json")
writeFileSync(file, payload)

execSync(`npx tauri signer sign -f "${keyPath}" -p "" "${file}"`, { stdio: "inherit" })

const sig = readFileSync(`${file}.sig`, "utf8").trim()
const license = `${Buffer.from(payload).toString("base64url")}.${sig}`

console.log(`\nLicense key for ${name}:\n\n${license}\n`)
