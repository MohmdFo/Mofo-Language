# Mofo Language for VS Code

Adds language support, syntax highlighting, and the Mofo dinosaur icon for `.mofo` files.

## Features

- Syntax highlighting for `.mofo` (`str`, `int`, `type`, `printf`, `inputf`, `typef`, strings, integers, and variables)
- Language icon registration for `.mofo`
- **Mofo File Icons** theme (`Preferences: File Icon Theme` -> **Mofo File Icons**) to display the Mofo logo next to `.mofo` files in the Explorer sidebar

## Installing Locally

Download `mofo-language-<version>.vsix` from GitHub Releases (or build it with `npx @vscode/vsce package`) and install it:

```sh
code --install-extension mofo-language-0.2.0.vsix
```
