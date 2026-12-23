<div align="center" style="display:flex;align-items:center;justify-content:center;margin-bottom:0;">
  <img src="logo/cj-logo-color-f.svg" alt="CJTaskrunner logo" style="margin:0;display:block;height:auto;height:80px;" />
  <img src="logo/cj-words.svg" alt="CJTaskrunner words logo" style="margin:0;display:block;width:auto;height:80px;" />
</div>
<div align="center" style="margin:0;text-align:center;font-size:1.4em;">
  Independent task wrangler
</div>



<div align="center" style="display:flex;align-items:center;justify-content:center;margin-bottom:0;"><img alt="GitHub License" src="https://img.shields.io/github/license/jgusta/cjtaskrunner"> <img alt="version" src="https://img.shields.io/github/v/release/jgusta/cjtaskrunner"></div>


Install the latest release:
```sh
curl -fsSL https://raw.githubusercontent.com/jgusta/cjtaskrunner/main/install.sh | bash
```

Homebrew:
```sh
brew install jgusta/cjtaskrunner/cj
```

## About CJTaskrunner

CJTaskrunner is a lightweight command-line task runner for Linux and macOS with a simple, safe and predictable interface. The `cjtasks` file acts as a single catalog for a repository's development, build and release workflows. It is the `README.md` of task files.

### Why use CJTaskrunner instead of `just`?

CJTaskrunner and `just` have overlapping uses but very different philosophies. Specifically, CJTaskrunner is obsessed with terseness, simplicity, consistency and independence from `sh` or your system shell.

Can CJTaskrunner replace `just`? No. In fact, that is our guarantee to you: CJTaskrunner will not replace any of the tools you use.

### CJTaskrunner will not replace any of your tools

In a world of decontextualized marketing AI pucky, we thought a list of things CJTaskrunner is **not** will be useful.

- CJTaskrunner is not a shell.
- `cjtasks` files will not host your shell scripts.
- Directives don't have options. Arguments are paths or user-supplied strings.
- CJTaskrunner has no expression language.
- CJTaskrunner directives cannot be used as arbitrary functions. They can only be used at the beginning of a line.
- CJTaskrunner operates with a snapshot of your environment when it's invoked. Changes within will not escape.
- CJTaskrunner is just like you, it expects commands like `npm` to run without specifying the whole path.

### Limited by design

All advertised limitations are by design. You may find yourself pushing the limits of CJTaskrunner. These limitations minimize the cognitive load it imposes on you.

CJTaskrunner doesn't try to replace your complicated scripts. It just makes sure that no matter what ecosystem you are working in, you can discover and run tasks using the same simple syntax.

People who know CJTaskrunner will always be stoked to see a `cjtasks` file in your repo.

Hide the complexity or ugliness of your other scripts with CJTaskrunner. The only complexity in your `cjtasks` files comes from the options passed to your command-line executables. CJTaskrunner can substitute variables into a task before it is run, but directives cannot be used to interpolate values. 

Copy/paste the command that runs your script, not the script itself. 

The `cjtasks` file is the anchor. Tasks use its containing directory as their working directory, regardless of where they are run from. 

Unlike other task runners, our top priority is not having to learn anything. Type `cj` to see the tasks.

### Other features
- Domain-specific language; the domain is terseness.
- No curly braces, no square brackets, no underscores, no capital letters, no slashes, no dots.
- You will not need to put things in quotation marks on CJTaskrunner's behalf. CJTaskrunner hates unnecessary quotation marks.
- Strings are first-class citizens in the sense that they have no semantic meaning to CJTaskrunner.
- Runs your tasks directly without using the shell.
- You can nest tasks one level. We don't let you go any deeper than that.
- A **language server** built into the executable
- VS Code extension.
- AI agents love CJTaskrunner because a cjtasks file lets them run the same build, test, and release commands you use without guessing which commands to piece together.

## Get started

Install the latest release:

```sh
curl -fsSL https://raw.githubusercontent.com/jgusta/cjtaskrunner/main/install.sh | bash
```

### Syntax

A `cjtasks` file task consists of a label and the command to run:

```cjtasks
build:
  npm run build
dev:
  npm run dev
```

Run a task by invoking its name from the same directory:

```shell
> cj dev
```

### Listing

The CJTaskrunner executable, `cj` lists the available tasks when run by itself:

```shell
> cj
Tasks in cjtasks:
   build
   dev
```

Annotate your tasks with the [`@desc`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#desc) directive:
```cjtasks
build:
  @desc build for release using npm
  npm run build
dev:
  @desc build for development and start preview
  npm run dev
```

...and they will show when in the task list:
```shell
> cj
Tasks in cjtasks:
   build                build for release using npm
   dev                  build for development and start preview
```

You don't need to even write these tasks out yourself. If you have a `package.json`, `deno.json`, `Makefile`, or `Justfile` you can automatically create your taskfile:

```shell
cj --auto
```




### Directives

- Control task flow with [`@if`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#if), [`@else`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#else), [`@switch`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#switch), [`@stop`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#stop), [`@success`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#success), [`@fail`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#fail), [`@and`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#and), [`@or`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#or)
- Manipulate environment variables with [`@set`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#set), [`@env:`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#env), [`@export`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#export) and interpolate them in commands
- Navigate the file system using [`@cd`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#cd), [`@back`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#back), [`@mkdir`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#mkdir), [`@cp`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#cp), [`@rename`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#rename), [`@clean`](https://jgusta.github.io/cjtaskrunner/reference/directives.html#clean)

### CJTaskrunner is new but it has mature features:



## Learn more

That's all you need to know to effectively use CJTaskrunner. Every additional feature is optional and exists only where it make things easier and saves time. Go as deep as you want to (not by nesting), the syntax is consistent and terse.

Read the [manual](https://jgusta.github.io/cjtaskrunner/directives.html#shell) for the taskfile
format, directive reference, and editor setup.

## License

MIT. Copyright (c) 2026 jgusta.
