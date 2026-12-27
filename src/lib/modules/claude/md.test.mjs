import assert from "node:assert/strict";
import { test } from "node:test";
import { parseMd, spans } from "./md.ts";

test("headings, lists, code and wrapped paragraphs", () => {
  const b = parseMd("# Plan\n\nfirst\nsecond\n\n- a\n  1. b\n\n```ts\n# not a heading\n```\n---");
  assert.deepEqual(b.map((x) => x.kind), ["h", "p", "li", "li", "code", "hr"]);
  assert.equal(b[1].spans.map((s) => s.text).join(""), "first\nsecond");
  assert.equal(b[3].depth, 1);
  assert.equal(b[4].text, "# not a heading");
});

test("tables drop the ruler and an open fence still ends", () => {
  const [table, code] = parseMd("| a | **b** |\n|---|---|\n| 1 | 2 |\n```\nx");
  assert.equal(table.text, "a  ·  b\n1  ·  2");
  assert.equal(code.text, "x");
});

test("inline styles; html stays text", () => {
  assert.deepEqual(spans("a **b** `c` [d](http://x)"), [
    { text: "a ", style: "plain" },
    { text: "b", style: "bold" },
    { text: " ", style: "plain" },
    { text: "c", style: "code" },
    { text: " d", style: "plain" },
  ]);
  assert.equal(spans("<img onerror=x>")[0].text, "<img onerror=x>");
  assert.deepEqual(parseMd(""), []);
});
