const VERSION_BUMPS = new Set(["patch", "minor", "major", "pre", "release"]);

export function directivePrefix(line: string, column: number): string | undefined {
  // Skip complete expressions, including quoted and escaped semicolons.
  return /^(?:(?:\\.|"[^"\\]*(?:\\.[^"\\]*)*"|'[^'\\]*(?:\\.[^'\\]*)*'|[^;'"\\])*;)*[ \t]*(@[a-z-]*)$/i
    .exec(line.slice(0, column))?.[1];
}

export function directiveTopics(source: string) {
  const markdown = source.replace(/\r\n/g, "\n");
  const index = new Map(
    Array.from(markdown.matchAll(/^- \[`(@[^\s`]+)`\]\(#([\w-]+)\) - (.+)$/gm),
      ([, label, anchor, description]) => [anchor, { label, description }] as const)
  );
  const sections = Array.from(markdown.matchAll(
    /(?:^<a id="[\w-]+"><\/a>\n)+\n### [^\n]+\n([\s\S]*?)(?=^<a id=|^## |(?![\s\S]))/gm
  ));
  const rules = sections.find(([section]) => section.startsWith('<a id="version-bump-rules">'));
  return sections.flatMap(([section, body]) => {
    const anchors = Array.from(section.matchAll(/^<a id="([\w-]+)"><\/a>$/gm), ([, anchor]) => anchor);
    const primary = anchors.map((anchor) => index.get(anchor)).find(Boolean);
    if (!primary) {
      return [];
    }

    return anchors.map((anchor) => {
      const entry = index.get(anchor);
      const sharedRules = rules && VERSION_BUMPS.has(anchor) ? `\n\n${rules[1].trim()}` : "";
      return {
        label: entry?.label ?? `@${anchor}`,
        description: entry?.description ?? `See ${primary.label}.`,
        body: body.trim() + sharedRules
      };
    });
  });
}
