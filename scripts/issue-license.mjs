// Issues a short Cryptexa Pro license key (CX-...).
//
// Usage:
//   node scripts/issue-license.mjs
//   node scripts/issue-license.mjs --days 365
//   node scripts/issue-license.mjs --days 365 --machine f0a179dad895 --id 145645
//   node scripts/issue-license.mjs --name "Customer Name" --days 365
//
// The key is checked offline by the app with a shared secret. The secret is
// read from CRYPTEXA_LICENSE_SECRET or ~/.tauri/cryptexa-license-hmac.key.
// Keep it secret: anyone who has it can create Pro licenses.

import { createHmac, randomInt } from "node:crypto"
import { readFileSync, writeFileSync } from "node:fs"
import { homedir } from "node:os"
import { join } from "node:path"

const ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"
const EPOCH = Date.UTC(2020, 0, 1) / 1000
const TAG = 12

const args = process.argv.slice(2)
const flag = (name) => {
  const index = args.indexOf(`--${name}`)
  return index > -1 ? args[index + 1] : undefined
}

const secret =
  process.env.CRYPTEXA_LICENSE_SECRET ??
  (() => {
    try {
      return readFileSync(join(homedir(), ".tauri", "cryptexa-license-hmac.key"), "utf8").trim()
    } catch {
      return ""
    }
  })()

if (!secret) {
  console.error("license secret not found: set CRYPTEXA_LICENSE_SECRET or create ~/.tauri/cryptexa-license-hmac.key")
  process.exit(1)
}

const id = Number(flag("id") ?? randomInt(100_000, 1_000_000))
if (!Number.isInteger(id) || id < 0 || id > 0xffffff) {
  console.error("--id must be a number between 0 and 16777215")
  process.exit(1)
}

const days = Number(flag("days") ?? 0)
if (!Number.isFinite(days) || days < 0) {
  console.error("--days must be a positive number")
  process.exit(1)
}

const machine = (flag("machine") ?? "").trim().replace(/^#/, "").toLowerCase()
if (machine && !/^[0-9a-f]{12}$/.test(machine)) {
  console.error("--machine must be the 12 character device id shown in the app")
  process.exit(1)
}

const expires = days > 0 ? Math.floor(Date.now() / 1000) + days * 86_400 : 0
const expiryDays = expires ? Math.min(0xffff, Math.floor((expires - EPOCH) / 86_400)) : 0

const payload = [3]
payload.push((id >> 16) & 0xff, (id >> 8) & 0xff, id & 0xff)
payload.push((expiryDays >> 8) & 0xff, expiryDays & 0xff)
if (machine) {
  payload.push(1)
  for (let index = 0; index < 12; index += 2) payload.push(parseInt(machine.slice(index, index + 2), 16))
} else {
  payload.push(0)
}

const tag = createHmac("sha256", secret).update(Buffer.from(payload)).digest().subarray(0, TAG)
const bytes = Buffer.concat([Buffer.from(payload), tag])

let buffer = 0
let bits = 0
let text = ""
for (const byte of bytes) {
  buffer = (buffer << 8) | byte
  bits += 8
  while (bits >= 5) {
    bits -= 5
    text += ALPHABET[(buffer >> bits) & 31]
  }
}
if (bits > 0) text += ALPHABET[(buffer << (5 - bits)) & 31]

const key = `CX-${text.match(/.{1,5}/g).join("-")}`

const name = (flag("name") ?? "").trim()
const ledgerPath = join(homedir(), ".tauri", "cryptexa-licenses.json")
if (name) {
  let entries = []
  try {
    entries = JSON.parse(readFileSync(ledgerPath, "utf8"))
  } catch {}
  entries.push({ id, name, machine: machine || null, expires: expires || null, key, created: Math.floor(Date.now() / 1000) })
  writeFileSync(ledgerPath, `${JSON.stringify(entries, null, 2)}\n`)
}

console.log(`\nLicense #${id}${name ? ` (${name})` : ""}`)
console.log(`  machine: ${machine ? `#${machine}` : "any"}`)
console.log(`  expires: ${expires ? new Date(expires * 1000).toISOString().slice(0, 10) : "never"}`)
console.log(`  key (${key.length} chars):\n\n${key}\n`)
