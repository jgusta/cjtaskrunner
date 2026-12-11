import * as vscode from "vscode";
import reference from "../../../docs/src/reference/directives.md";
import { directivePrefix, directiveTopics } from "./directiveTopics";

const topics = directiveTopics(reference);

export function registerDirectiveCompletions(): vscode.Disposable {
  return vscode.languages.registerCompletionItemProvider(
    [
      { scheme: "file", language: "cjtasks" },
      { scheme: "untitled", language: "cjtasks" }
    ],
    {
      provideCompletionItems(document, position) {
        const prefix = directivePrefix(document.lineAt(position.line).text, position.character);
        if (!prefix) {
          return undefined;
        }
        const range = new vscode.Range(position.translate(0, -prefix.length), position);
        return topics.map(({ label, description, body }) => {
          const item = new vscode.CompletionItem(label, vscode.CompletionItemKind.Keyword);
          item.range = range;
          item.detail = description;
          item.documentation = new vscode.MarkdownString(body);
          return item;
        });
      }
    },
    "@"
  );
}

export function registerDirectiveReference(): vscode.Disposable {
  let output: vscode.OutputChannel | undefined;
  const command = vscode.commands.registerCommand("cjtaskrunner.directiveReference", async () => {
    const selected = await vscode.window.showQuickPick(topics, {
      placeHolder: "Choose a CJTaskrunner directive",
      matchOnDescription: true
    });
    if (!selected) {
      return;
    }

    output ??= vscode.window.createOutputChannel("CJTaskrunner Directive Reference");
    output.replace(`${selected.label}\n\n${selected.body}\n`);
    output.show();
  });

  return vscode.Disposable.from(command, { dispose: () => output?.dispose() });
}
