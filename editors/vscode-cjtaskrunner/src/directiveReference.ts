import { execFile } from "child_process";
import { promisify } from "util";
import * as vscode from "vscode";
import { resolveConfiguredExecutablePath } from "./extensionConfiguration";
import { languageServerEnvironment } from "./languageServerSupport";

const run = promisify(execFile);

export function registerDirectiveReference(): vscode.Disposable {
  let output: vscode.OutputChannel | undefined;
  const command = vscode.commands.registerCommand("cjtaskrunner.directiveReference", async () => {
    const resource = vscode.window.activeTextEditor?.document.uri;
    const executable = resolveConfiguredExecutablePath(resource);
    const env = { ...languageServerEnvironment(), NO_COLOR: "1" };

    try {
      const { stdout } = await run(executable.command, ["--directives"], { env });
      const items = stdout.split(/\r?\n/).flatMap((line) => {
        const match = /^\s+(@\S+)\s+(.+)$/.exec(line);
        return match ? [{ label: match[1], description: match[2] }] : [];
      });
      if (items.length === 0) {
        throw new Error("The CLI returned no directives.");
      }
      const selected = await vscode.window.showQuickPick(items, {
        placeHolder: "Choose a CJTaskrunner directive",
        matchOnDescription: true
      });
      if (!selected) {
        return;
      }

      const { stdout: reference } = await run(
        executable.command, ["--directives", selected.label], { env }
      );
      if (reference.split(/\r?\n/, 1)[0] !== selected.label) {
        throw new Error("Full directive references require CJTaskrunner CLI 0.4.0 or later.");
      }
      output ??= vscode.window.createOutputChannel("CJTaskrunner Directive Reference");
      output.replace(reference);
      output.show();
    } catch (error) {
      const detail = error instanceof Error ? error.message : String(error);
      void vscode.window.showErrorMessage(`Unable to show the CJTaskrunner directive reference. ${detail}`);
    }
  });

  return vscode.Disposable.from(command, { dispose: () => output?.dispose() });
}
