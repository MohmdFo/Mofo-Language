<p align="center">
  <img src="assets/logo.png" alt="Mofo Language Logo" width="180" />
</p>

# Mofo Language

Mofo Language is a static-typed, interpreted programming language inspired by Python. It offers Python-like syntax with built-in support for `printf` and static typing. Variables must be declared with their type during assignment.

## Features
- **Static Typing**: Variables are declared with a type (e.g., `name: str = "value"`).
- **Python-like Syntax**: Easy to read and write.
- **Built-in `printf`, `inputf`, & `typef` Functions**: Print output, read user input, and inspect runtime types (`<class 'str'>`, `<class 'int'>`, `<class 'type'>`).
- **Variable Declaration and Usage**: Supports `str`, `int`, and `type` static types.

## Installation

### macOS & Linux (Install Script)
```bash
curl -fsSL https://raw.githubusercontent.com/MohmdFo/Mofo-Language/main/scripts/install.sh | sh
```
Optionally pin a version or custom directory:
```bash
MOFO_VERSION=0.2.0 MOFO_INSTALL_DIR="$HOME/.local/bin" \
  curl -fsSL https://raw.githubusercontent.com/MohmdFo/Mofo-Language/main/scripts/install.sh | sh
```

### macOS & Linux (Homebrew)
Once a GitHub release is published and `Formula/mofo.rb` is updated with its SHA256 checksums:
```bash
brew tap MohmdFo/mofo https://github.com/MohmdFo/Mofo-Language
brew install MohmdFo/mofo/mofo
```

### Debian / Ubuntu (`.deb`)
Download `mofo_<version>_amd64.deb` from [Releases](https://github.com/MohmdFo/Mofo-Language/releases) and install:
```bash
sudo dpkg -i mofo_0.2.0_amd64.deb
```

### Windows (Installer or `.zip`)
1. Download `mofo-<version>-windows-x86_64-setup.exe` (or the `.zip` archive) from [Releases](https://github.com/MohmdFo/Mofo-Language/releases).
2. Run the installer and follow the instructions.
3. Add `C:\Program Files\MofoLanguage` to your `PATH` if needed, then verify:
   ```powershell
   mofo --version
   ```

### From Source (All Platforms via Cargo)
1. Clone the repository:
   ```bash
   git clone https://github.com/MohmdFo/Mofo-Language.git
   cd Mofo-Language
   ```
2. Build and install:
   ```bash
   cargo install --path .
   ```
3. Verify installation:
   ```bash
   mofo --version
   ```
   Expected output:
   ```plaintext
   Mofo Language 0.2.0
   ```

### VS Code Extension (Syntax Highlighting & File Icon)
1. Download `mofo-language-0.2.0.vsix` from [Releases](https://github.com/MohmdFo/Mofo-Language/releases) (or package [editors/vscode](editors/vscode) with `npx @vscode/vsce package`).
2. Install in VS Code:
   ```bash
   code --install-extension mofo-language-0.2.0.vsix
   ```
3. To display the Mofo logo next to `.mofo` files in the Explorer sidebar, select **Mofo File Icons** under **Preferences: File Icon Theme** (or map `*.mofo` in your active icon theme).

## Usage

### Running a `.mofo` File
1. Create a `.mofo` file:
   ```mofo
   name: str = "John"
   printf(name)
   ```
2. Run the file:
   ```bash
   mofo your_file.mofo
   ```
   Output:
   ```plaintext
   John
   Execution completed.
   ```

### CLI Options
- `--version`: Displays the version of the Mofo language.

### Syntax
- **Variable Declaration**:
  ```mofo
  variable_name: type = value
  ```
  Example:
  ```mofo
  greeting: str = "Hello, World!"
  age: int = 25
  offset: int = -5
  ```
- **Input (`inputf`)**:
  Works like Python's `input([prompt])`: writes an optional prompt without a newline, reads one line from standard input, and strips the trailing newline.
  ```mofo
  name: str = inputf("Enter your name: ")
  printf(name)
  ```
- **Type Inspection (`typef`)**:
  Works like Python's `type(object)`: returns the type of an expression (`<class 'str'>`, `<class 'int'>`, `<class 'type'>`).
  ```mofo
  age: int = 25
  t: type = typef(age)
  printf(t)
  printf(typef(t))
  ```
  Output:
  ```plaintext
  <class 'int'>
  <class 'type'>
  ```
- **Integer Operations & Built-in Math/Conversion Functions**:
  - **Operators**: `+`, `-`, `*`, `/`, `//` (floor division), `%` (floor modulo), `**` (power), unary `+`/`-`, and `()` grouping.
  - **Functions**: `intf([x])`, `strf([x])`, `absf(x)`, `powf(base, exp[, mod])`, `minf(a, ...)`, `maxf(a, ...)`.
  ```mofo
  sum: int = (10 + 5) * 2
  power: int = powf(2, 8)
  parsed: int = intf("42")
  printf(absf(-sum))
  ```
- **Printing (`printf`)**:
  ```mofo
  printf(expression)
  ```
  Example:
  ```mofo
  printf(greeting)
  ```

## Contributing
We welcome contributions! To get started:
1. Fork the repository and clone it locally.
2. Make your changes and add tests in the `tests/` directory.
3. Run the tests:
   ```bash
   cargo test
   ```
4. Submit a pull request with a clear description of your changes.

## License
This project is licensed under the [MIT License](LICENSE).

## Contact
For any questions or feedback, feel free to open an issue or contact the maintainer.
