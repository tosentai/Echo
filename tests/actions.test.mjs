import test from "node:test";
import assert from "node:assert/strict";
import {
  transforms as t,
  reorder,
  fill,
  variables,
} from "../src/transformations.ts";
import { seal, unseal } from "../src/backup.ts";
test("Unicode transformations and lossless Base64", () => {
  const input = "Ехо • дія\nЕхо • дія";
  assert.equal(t["Base64 ↓"](t["Base64 ↑"](input)), input);
  assert.equal(t.unique(input), "Ехо • дія");
  assert.equal(t.title("майстер ЗВУКУ"), "Майстер Звуку");
  assert.equal(t.blank("A\n \nB"), "A\nB");
  assert.equal(t.list("A\nB"), "• A\n• B");
});
test("Link cleanup preserves useful parameters", () => {
  const s = "https://example.org/a?utm_source=ads&x=1&fbclid=b#clip";
  assert.equal(t.clean(s), "https://example.org/a?x=1#clip");
  assert.equal(t.domain(s), "example.org");
});
test("JSON validation is explicit", () => {
  assert.throws(() => t.valid("[oops"));
  assert.equal(t.minify(t.pretty('{"n":2}')), '{"n":2}');
});
test("Queue reordering is immutable", () => {
  const q = ["a", "b", "c"];
  assert.deepEqual(reorder(q, 0, 2), ["b", "c", "a"]);
  assert.equal(q[0], "a");
});
test("Template variables preserve user text", () => {
  const s = { text: "[name] [date] [name] [clipboard] [час]" };
  assert.deepEqual(variables(s), ["name", "час"]);
  assert.equal(
    fill(s, { name: "$&", date: "now", clipboard: "[a]", час: "12" }),
    "$& now $& [a] 12",
  );
});
test("Encrypted archive round trip, wrong password and tamper rejection", async () => {
  const v = { text: "Привіт, Echo!" },
    secret = "local-test-only";
  const file = await seal(v, secret);
  assert.deepEqual(await unseal(file, secret), v);
  await assert.rejects(unseal(file, "incorrect"));
  await assert.rejects(
    unseal(file.slice(0, -8) + "AAAA" + file.slice(-4), secret),
  );
});
