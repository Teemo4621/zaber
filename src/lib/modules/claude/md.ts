export type Span = { text: string; style: "plain" | "bold" | "code" };
export type Block =
  | { kind: "h"; level: number; spans: Span[] }
  | { kind: "li"; depth: number; mark: string; spans: Span[] }
  | { kind: "p"; spans: Span[] }
  | { kind: "code"; text: string }
  | { kind: "hr" };

export function spans(text: string): Span[] {
  const plain = text.replace(/\[([^\]]+)\]\([^)\s]+\)/g, "$1");
  return plain
    .split(/(`[^`]+`|\*\*[^*]+\*\*)/)
    .filter(Boolean)
    .map((s): Span => {
      if (s.length > 2 && s.startsWith("`") && s.endsWith("`")) return { text: s.slice(1, -1), style: "code" };
      if (s.length > 4 && s.startsWith("**") && s.endsWith("**")) return { text: s.slice(2, -2).replaceAll("`", ""), style: "bold" };
      return { text: s, style: "plain" };
    });
}

export function parseMd(source: string): Block[] {
  const out: Block[] = [];
  const lines = source.replaceAll("\r", "").split("\n");
  const mono = (text: string[]) => out.push({ kind: "code", text: text.join("\n") });
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const fence = line.match(/^\s*(```+|~~~+)/);
    if (fence) {
      const body: string[] = [];
      while (++i < lines.length && !lines[i].trim().startsWith(fence[1])) body.push(lines[i]);
      mono(body);
      continue;
    }
    if (/^\s*\|.*\|\s*$/.test(line)) {
      const rows: string[] = [];
      for (; i < lines.length && /^\s*\|.*\|\s*$/.test(lines[i]); i++) {
        const cells = lines[i].trim().slice(1, -1).split("|").map((c) => c.trim());
        if (!cells.every((c) => /^:?-+:?$/.test(c))) rows.push(cells.join("  ·  ").replace(/\*\*|`/g, ""));
      }
      i--;
      mono(rows);
      continue;
    }
    if (!line.trim()) continue;
    const h = line.match(/^(#{1,6})\s+(.*)/);
    const li = line.match(/^(\s*)([-*+]|\d+[.)])\s+(.*)/);
    const last = out.at(-1);
    if (h) out.push({ kind: "h", level: h[1].length, spans: spans(h[2]) });
    else if (/^\s*([-*_])(\s*\1){2,}\s*$/.test(line)) out.push({ kind: "hr" });
    else if (li) out.push({ kind: "li", depth: Math.min(3, Math.floor(li[1].length / 2)), mark: /\d/.test(li[2]) ? li[2] : "•", spans: spans(li[3]) });
    else if (last?.kind === "p" && lines[i - 1]?.trim()) last.spans.push({ text: "\n", style: "plain" }, ...spans(line.trim()));
    else out.push({ kind: "p", spans: spans(line.trim().replace(/^>\s?/, "")) });
  }
  return out;
}
