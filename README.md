# Toolorem

> Scaffold your next project, not the setup.

A Rust-powered CLI that simplifies frontend and backend project initialization through a single interface.

Toolorem eliminates repetitive setup tasks by providing framework templates and reusable development configurations.

![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?logo=rust&logoColor=white)
![CLI](https://img.shields.io/badge/Type-CLI-blue)
![Status](https://img.shields.io/badge/Status-In%20Development-yellow)

---

## Overview

Starting a new project often involves repeating the same initialization steps: selecting a framework, configuring scripts, preparing development tools and organizing the initial project structure.

**Toolorem** simplifies this process through a unified command-line interface for creating frontend and backend applications.

It makes project initialization faster and more consistent, so you can focus on development instead of repetitive configuration.

## Features

### Implemented

- [x] Rust-based CLI.
- [x] Project initialization through the `new` command.
- [x] React TypeScript project generation using Vite.
- [x] NestJS backend generation using Nest CLI.
- [x] Custom project name and output directory.
- [x] React template selected by default.
- [x] Centralized project creation through `TypeOfProject`, `CreateProject` and `ProjectFactory`.
- [x] Automatic injection of helper npm scripts into generated projects.
- [x] Removal of unnecessary default files and directories from React and NestJS templates.
- [x] Human-readable absolute paths in command logs.
- [x] Safe handling of already existing project directories and missing template files.

## Supported Templates

| Category | Generator | Template | Status |
|---|---|---|---|
| Frontend | Vite | React (TypeScript) | Available |
| Backend | Nest CLI | NestJS | Available |

## Getting Started

### Requirements

Before using Toolorem, make sure you have:

- [Rust](https://www.rust-lang.org/tools/install) and Cargo.
- [Node.js](https://nodejs.org/) and npm.
- `npm` and `npx` available in your `PATH`.
- Internet connection for downloading framework generators and templates.

The CLI selects the correct command launcher for the current operating system: `npm.cmd`/`npx.cmd` on Windows and `npm`/`npx` on Unix-like systems.

### Build and install

Clone the repository:

```bash
git clone https://github.com/R1sen13/Toolorem.git
cd Toolorem
```

Build and install Toolorem into Cargo's binary directory:

```bash
cargo install --path . --locked
```

After installation, the `toolorem` command is available globally, just like `git`:

```bash
toolorem --help
```

On Windows Cargo installs the executable into `%USERPROFILE%\.cargo\bin`. On Unix-like systems it uses `~/.cargo/bin`. This directory must be available in `PATH`.

To remove the installed CLI:

```bash
cargo uninstall toolorem
```

## Usage

Toolorem currently provides the `new` command.

```bash
toolorem new <PROJECT_NAME> [OPTIONS]
```

### Available options

| Option | Description | Default |
|---|---|---|
| `--template` | Framework template to generate: `react` or `nest-js` | `react` |
| `--path` | Existing directory where the project will be created | Current directory |

### Examples

**Create a React application**

```bash
toolorem new my-frontend --template react
```

**Create a NestJS application**

```bash
toolorem new my-backend --template nest-js
```

**Specify a custom output directory**

```bash
toolorem new my-app --template react --path C:\projects
```

**Use default settings**

```bash
toolorem new my-app
```

If no template is specified, React is used by default.

The specified output directory should already exist.

## Current Implementation Notes

- React projects are generated using the Vite React TypeScript template.
- NestJS projects are generated using the Nest CLI with npm as the package manager.
- The NestJS generator skips Git initialization.
- React projects receive `lint:fix`, `format:fix`, `check` and `fix` scripts.
- NestJS projects receive `lint`, `lint:fix`, `format`, `format:fix`, `check` and `fix` scripts.
- React projects are cleaned from default Vite assets, styles and `README.md`.
- NestJS projects are cleaned from default tests, test configuration and `README.md`.
- Generated project paths are normalized to absolute paths, while the Windows verbatim path prefix is hidden in logs.
- The CLI checks the generator exit status before updating `package.json`.
- The CLI does not install the external linting and formatting tools referenced by the generated scripts.
- The directory passed through `--path` must already exist.

## Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Core application |
| Clap | CLI argument parsing |
| Serde JSON | JSON configuration manipulation |
| Vite | React project generation |
| Nest CLI | NestJS project generation |

---

## Feedback & Issues

Have an idea, found a bug or want to suggest a new template?

Feel free to open an issue:

[GitHub Issues](https://github.com/R1sen13/Toolorem/issues)

---

<p align="center">
  <i>Less setup. More building.</i>
</p>
