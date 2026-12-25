import { test } from "node:test";
import assert from "node:assert/strict";
import { invoke } from "../platforms/web/index.js";

const call = async (op, url, extra) =>
  JSON.parse(await invoke(JSON.stringify({ op, mode: "default", url, ...extra })));

test("can only reports schemes that browsers are known to handle", async () => {
  for (const url of ["sms:42", "mailto:example@example.org", "tel:42", "https://maui.rs"])
    assert.equal(await call("can", url), true);
  for (const url of ["example-unknown:1", "data:text/plain,hi", "file:///tmp"])
    assert.equal(await call("can", url), false);
});

test("Safari phone links use the top window unless a target was chosen", async () => {
  const opened = [];
  Object.defineProperty(globalThis, "navigator", {value: {userAgent: "Version/18 Safari/605.1"}});
  globalThis.window = {open: (...args) => opened.push(args)};
  await call("open", "tel:42");
  await call("open", "mailto:user@example.org", { window: "compose" });
  await call("open", "https://maui.rs");
  assert.equal(await call("open", "javascript:void(0)"), false);
  assert.deepEqual(opened.map(args => args[1]), ["_top", "compose", "_blank"]);
});
