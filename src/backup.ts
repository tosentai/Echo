import { b64, bytes } from "./transformations.ts";
const encoder = new TextEncoder();
async function key(password: string, salt: Uint8Array<ArrayBuffer>) {
  const k = await crypto.subtle.importKey(
    "raw",
    encoder.encode(password),
    "PBKDF2",
    false,
    ["deriveKey"],
  );
  return crypto.subtle.deriveKey(
    { name: "PBKDF2", hash: "SHA-256", salt, iterations: 600000 },
    k,
    { name: "AES-GCM", length: 256 },
    false,
    ["encrypt", "decrypt"],
  );
}
export async function seal(data: unknown, password: string) {
  const salt = crypto.getRandomValues(new Uint8Array(16)),
    iv = crypto.getRandomValues(new Uint8Array(12));
  const encrypted = await crypto.subtle.encrypt(
    { name: "AES-GCM", iv },
    await key(password, salt),
    encoder.encode(JSON.stringify(data)),
  );
  const file = new Uint8Array(32 + encrypted.byteLength);
  file.set(encoder.encode("ECH1"));
  file.set(salt, 4);
  file.set(iv, 20);
  file.set(new Uint8Array(encrypted), 32);
  return b64(file);
}
export async function unseal(file: string, password: string) {
  const raw = bytes(file);
  if (new TextDecoder().decode(raw.slice(0, 4)) !== "ECH1") throw Error();
  const decrypted = await crypto.subtle.decrypt(
    { name: "AES-GCM", iv: raw.slice(20, 32) },
    await key(password, raw.slice(4, 20)),
    raw.slice(32),
  );
  return JSON.parse(new TextDecoder().decode(decrypted));
}
