# Taskfile Format

A CJTaskrunner taskfile is a plain-text file named `cjtasks`.


The simplest taskfile defines a task name and a command:

```cjtasks
hello:
  echo hello world
```

Run the task from the same directory:
```shell
cj hello
```

CJTaskrunner uses the taskfile's directory as the project root. Relative paths inside the taskfile are resolved from that directory. The CLI does not search parent or child directories.

## File syntax

### Task definition

CJTaskrunner uses a small domain-specific language. 

The language is line-based and indentation-sensitive. There are two spaces per indentation level. A task definition starts with a label name and a colon. The definition is the indented block below it. 

When we refer to a line in these documents, we are including any indentation that comes before anything else.

The commands inside the task definition are run one line at a time. Commands are found using the system's path. Commands are directly invoked without the system's shell.

In the previous example, `echo` was found using the systems path and executed with the arguments specified, "hello" and "world".

### Displaying tasks

Running `cj` without arguments displays the available tasks:

```shell
> cj
Tasks in /Users/me/my-project/cjtasks:
  hello
```
### Directives

In addition to task definitions, the other main construct of CJTaskrunner is the directive. Directives are built-in commands designed only to provide convenience to your task running. 

To keep CJTaskrunner simple, you can expect the following conventions:
- A directive starts at the beginning of its line with an `@` symbol and its name. It must always be the first thing on it's line
- Directives don't 'return' values other than exit codes. They cannot be used in the middle of a line or to inject values into a command.
- Everything that follows a directive on a line is an argument for the directive.
- Arguments for directives if any, are always input to be operated on: strings, paths or task names. They never change the behavior of the directive itself, i.e. there are no options or subcommands.

You can however create tasks that take input strings. You may alter the behavior of your task based on those inputs if you wish. But directives are set in their ways.

Your first directive will likely be [`@desc`](directives.md#desc).
Adding [`@desc`](directives.md#desc) to a task displays a short description in the summary:

In the `cjtasks` file:
```cjtasks
hello:
  @desc prints "hello world" and exits
  echo "hello world"

goodbye:
  @desc prints "goodbye" and exits
  echo "goodbye"
```

For the complete list of directives yoy can use `cj --directives` on the command line for a list, of `cj --directives <name>` for the syntax of a specific directive. You can use `cj -d` or `cj -d <name>` as a shorthand.

### Top-level entries

Top-level entries in the task file are task definitions, [`@help:`](directives.md#help), [`@env:`](directives.md#env), or [`@version`](directives.md#version)
headers.

Blank lines are ignored. Comment-only lines start with optional indentation
followed by `#` and are ignored.

Top-level entries are either:

- `@version <name> <value>`
- `@help:`
- `@env:`
- `<task-name>:`
- `<task-name> (<argument>, ...):`

Indented entries must use full indentation levels. A file may not mix leading
spaces and leading tabs for indentation. Run `cj --format` to normalize
indentation to spaces.

Inline comments are not stripped. `echo # hi` passes `#` and `hi` as command arguments.


## Command Lines

Tasks are bash-like in that their contents resemble `bash` commands, and most of the time
you should be able to just use any bash command as a task. However, CJTaskrunner is not a shell, nor does it run commands through the shell.

Instead, commands are split
into arguments before invoking them directly on the named executable. Variables are
substituted before the command is run, so the command will only see the resolved
value.

Glob arguments will not work because they are not expanded by CJTaskrunner and
they will not be seen by a shell. So you cannot have a task for example `ls *`
because the `*` is a `bash` token that expands to a list of file names before
being sent to `ls`.

Since CJTaskrunner doesn't do shell substitutions you don't need to use quotation marks to pass arguments that contain characters that normally would have been expanded by the shell. For example you can pass a regex directly to the `grep` command:

```shell
grep error.*timeout app.log
```

However, if you do need to use shell-specific features, you can use the [`@shell`](directives.md#shell) directive. This should be avoided whenever possible as it couples your taskfiles to your shell. Instead we recommend either putting your shell-specific commands into a shell script, or if your needs are simple enough, use CJTaskrunner directives.

## Tasks

Task keys are top-level lines, or nested task headings inside another task:

```cjtasks
build:
  cargo build

ext:
  @desc extension tasks
  build:
    @desc build extension assets
    cargo build
```

The nested `build:` task above is addressed as `ext:build`. Task definitions are
limited to one nested level.

Tasks may declare required named positional arguments:

```cjtasks
say (NAME, PUNCTUATION):
  echo hello $NAME$PUNCTUATION
```

Argument values become runtime variables only for the called task. Previous
values with the same names are restored when the task returns. Missing, extra,
or undeclared arguments are errors before task execution begins.

Task names must match:

```text
^[A-Za-z0-9_-]+(:[A-Za-z0-9_-]+)*$
```

`env` and `help` are valid task names. The directives are distinguished by
their `@` prefix.

Task names must not match a directory in the selected taskfile's directory.

Task lines are non-empty indented lines under a task. They run in order.
Execution stops on first non-zero status unless a *same-level* [`@or`](directives.md#or) handles it.

Execution stops with an error after 100,000 task steps as possible infinite-loop protection.

Semicolons separate expressions on one line. Normally the next expression
stays at the same indentation level. When a block directive is followed by a
semicolon, one or more spaces, and another directive beginning with `@`,
the rest of that line is its body, indented
one level deeper. A block directive inside that body can open another nested
body. The next line starts at its written indentation. Semicolons inside
quotes or escaped with a backslash are preserved.

```cjtasks
run:
  @set MODE prod; @if $MODE == prod
    cargo build --release

ship:
  @task test
  @and; @task build
  @and; @task deploy
```

The two `@and` blocks in `ship` are siblings. Putting all three task calls
on one line as `@task test; @and; @task build; @and; @task deploy` nests the
second `@and` inside the first.

A taskfile line ending in `\` immediately before a line break continues on the
next physical line. The next line's leading spaces and tabs are removed before
the lines are joined. Continuations can span multiple lines:

```cjtasks
announce:
  @echo This message is continued \
      onto the next line
```

This produces one task expression: `@echo This message is continued onto the
next line`.

[`@if`](directives.md#if) accepts a truthy value, `==`, and `!=` string comparisons. Use [`@if-in`](directives.md#if-in)
or [`@if-not-in`](directives.md#if-not-in) for exact case-sensitive list membership:

```cjtasks
compile (TARGET):
  @if-in $TARGET linux macos windows
    @echo supported target
```

Membership requires at least one candidate. Quoted values remain one word, so
`@if-in $TARGET linux "mac os" windows` can match `mac os`.

## Ordinary Commands

Ordinary task lines execute directly as argv commands through the platform
process API.

```cjtasks
build:
  cargo build --release
```

This executes as:

```text
["cargo", "build", "--release"]
```

CJTaskrunner is [not a shell](../manual/not-a-shell.md). Ordinary commands do not interpret shell syntax:

- pipes
- redirects
- globbing
- command chaining
- shell builtins
- `~` home-directory expansion
- `NAME=value command` environment prefixes

Use [`@shell`](directives.md#shell) for other shell behavior. A backslash immediately before a newline
joins the next line to the current one. The parser removes the backslash, newline, and leading
spaces or tabs on the next line. Keep a space before the backslash when joining separate arguments.
`cj --format` aligns all continuation lines one level deeper than the first line of the command.

```cjtasks
build:
  cargo build \
    --release
```

For command-specific environment variables, prefer exported task variables:

```cjtasks
electron-install:
  rm -rf node_modules
  rm -rf $HOME/.electron-gyp/9.4.4
  @export npm_config_runtime electron
  @export npm_config_target 9.4.4
  @export npm_config_disturl https://electronjs.org/headers
  @export npm_config_arch x64
  @export npm_config_force_process_config true
  npm install
```

Or keep the shell syntax on a single [`@shell`](directives.md#shell) line:

```cjtasks
electron-install:
  rm -rf node_modules
  rm -rf $HOME/.electron-gyp/9.4.4
  @shell npm_config_runtime=electron npm_config_target=9.4.4 npm_config_disturl=https://electronjs.org/headers npm_config_arch=x64 npm_config_force_process_config=true npm install
```

Child stdin, stdout, and stderr are inherited unless a command is being captured
by [`@set NAME:`](directives.md#set).

## Word Splitting

CJTaskrunner splits command and directive arguments with shell-like quote handling:

- Whitespace separates words outside quotes.
- Single and double quotes group text.
- Quotes are removed.
- Backslash can escape the next character.
- Unterminated quotes are errors.

This is not a full shell parser.

## Interpolation

Interpolation applies to ordinary command argv tokens, [`@shell`](directives.md#shell) text, and directive arguments.

Supported forms:

```text
$NAME
${NAME}
${NAME?}
${NAME?fallback}
${NAME?"fallback value"}
```

Rules:

- `$NAME` reads the current CJTaskrunner variable value and errors when absent.
- `${NAME}` reads the current variable value and errors when absent.
- `${NAME?}` reads the current variable value or an empty string when absent.
- `${NAME?fallback}` and `${NAME?"fallback value"}` use the fallback when `NAME` is absent.
- `\$NAME` and `\${NAME}` escape interpolation.
- Variable references are invalid in [`@desc`](directives.md#desc) text and every line of an [`@help:`](directives.md#help) block. Escape the dollar sign to include literal variable-shaped text there; the escape is not displayed.
- Directive operands are interpolated as strings before validation, including operands that name variables.
- In ordinary commands, an interpolated value remains one argv value.
- In [`@shell`](directives.md#shell), interpolated values are shell-quoted before `/bin/sh -c`.

CJTaskrunner does not support shell-style command substitution, arithmetic
expansion, pattern replacement, or nested expansion.


## Taskfile Discovery

When discovering inside a directory, CJTaskrunner loads `cjtasks` as the base
file when it exists. It then loads existing overlays from lowest to highest
precedence:

1. `cjtasks`
2. `production.cjtasks`
3. `staging.cjtasks`
4. `development.cjtasks`
5. `local.cjtasks`

Before validation and execution, CJTaskrunner flattens the selected files into
one effective taskfile.

Task definitions from a higher precedence replace lower ones, but must have the
same number of arguments. Tasks not replaced by a higher layer remain available,
and cross-layer task references are valid.

The bottom file must be named `cjtasks` and is the base layer if it exists. This
is the only layer that can hold [`@version`](directives.md#version) directives, and any version related
directives use the `@version` from the base layer.

You can overwrite a parent task alone and it will still inherit subtasks. You
can overwrite subtasks as well, but due to the way they are defined, you will
also need to overwrite the parent task. A syntax to extend subtasks may be added
in the future.

Environment entries replace lower entries by name. Optionality (`:` or `?:`) is overwritten as well.

The highest-precedence [`@help:`](directives.md#help) block wins.
