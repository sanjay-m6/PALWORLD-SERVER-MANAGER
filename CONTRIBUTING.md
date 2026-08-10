# Contributing to Palworld Server Manager

Thank you for your interest in contributing to **Palworld Server Manager**! Contributions from the community help make this tool better for everyone managing Palworld dedicated servers.

This guide outlines our expectations, guidelines, and steps to submit contributions effectively.

---

## 📋 Table of Contents

- [Code of Conduct](#-code-of-conduct)
- [How Can I Contribute?](#-how-can-i-contribute)
  - [Reporting Bugs](#reporting-bugs)
  - [Suggesting Features](#suggesting-features)
  - [Submitting Pull Requests](#submitting-pull-requests)
- [Development Setup](#-development-setup)
  - [Prerequisites](#prerequisites)
  - [Local Setup](#local-setup)
- [Development Workflow](#-development-workflow)
  - [Running the App](#running-the-app)
  - [Running Tests & Type Checking](#running-tests--type-checking)
- [Pull Request Guidelines](#-pull-request-guidelines)
  - [Branch Naming](#branch-naming)
  - [Commit Messages](#commit-messages)
  - [PR Checklist](#pr-checklist)
- [Style & Coding Standards](#-style--coding-standards)
- [License](#-license)

---

## 📜 Code of Conduct

We aim to foster an open, welcoming, and respectful environment. Please ensure all interactions—whether on GitHub or in our [Discord Server](https://discord.gg/gSNpPXhecV)—remain constructive, respectful, and friendly.

---

## 💡 How Can I Contribute?

### Reporting Bugs

Before creating a bug report, please check existing [GitHub Issues](https://github.com/sanjay-m6/PALWORLD-SERVER-MANAGER/issues) and our `#bug-reports` channel on Discord to avoid duplicates.

When reporting a bug, include:
- A clear and descriptive title.
- Steps to reproduce the bug.
- Expected behavior vs. actual behavior.
- System information (OS version, Palworld Server Manager version).
- Relevant log files or screenshots.

### Suggesting Features

We welcome feature suggestions! To propose an enhancement:
- Check if your idea has already been suggested.
- Open a GitHub Issue using the Feature Request template or share it in `#feature-requests` on Discord.
- Describe the problem your feature solves and how you envision it working.

### Submitting Pull Requests

We welcome Pull Requests (PRs) for bug fixes, performance improvements, new features, and documentation updates. 

To prevent redundant work, for large features or major architectural changes, please open an issue or discuss it in Discord first before starting implementation.

---

## 🛠️ Development Setup

### Prerequisites

To build and run Palworld Server Manager locally, ensure you have the following installed:

1. **Node.js**: `v18.x` or higher (LTS recommended)
2. **npm**: `v9.x` or higher
3. **Rust Toolchain**: Stable channel (`rustc`, `cargo`)
4. **Tauri v2 Prerequisites**:
   - **Windows**: Microsoft Visual Studio C++ Build Tools with *Desktop development with C++* workload installed.

### Local Setup

1. **Fork and Clone the Repository**:
   ```bash
   git clone https://github.com/YOUR-USERNAME/PALWORLD-SERVER-MANAGER.git
   cd PALWORLD-SERVER-MANAGER
   ```

2. **Install Dependencies**:
   ```bash
   npm install
   ```

---

## 🔄 Development Workflow

### Running the App

Start the Tauri development environment (runs Vite frontend + Cargo backend with live reload):

```bash
npm run tauri dev
```

If you only need to work on frontend UI components without Rust backend interaction:
```bash
npm run dev
```

### Running Tests & Type Checking

Before submitting a PR, make sure type checking and unit tests pass:

- **Type Check & Production Build**:
  ```bash
  npm run build
  ```

- **Run Unit Tests**:
  ```bash
  npm test
  ```

- **Run E2E Tests**:
  ```bash
  npm run test:e2e
  ```

- **Build Tauri Production Release**:
  ```bash
  npm run tauri build
  ```

---

## 🔀 Pull Request Guidelines

### Branch Naming

Use descriptive branch names with a relevant prefix:
- `fix/preset-dropdown-zindex`
- `feature/discord-bot-bridge`
- `docs/update-readme`
- `refactor/config-editor`

### Commit Messages

Keep commit messages concise, imperative, and descriptive:
- `Fix: resolve Server Presets dropdown nesting under search bar`
- `Feat: add automatic backup schedule interval option`
- `Docs: update setup instructions in CONTRIBUTING.md`

### PR Checklist

Before marking your PR as ready for review:
- [ ] Your code compiles cleanly without TypeScript errors (`npm run build`).
- [ ] All existing unit tests pass (`npm test`).
- [ ] New functionality or bug fixes include corresponding unit tests where applicable.
- [ ] UI changes match the existing design system (Tailwind CSS, dark mode theme).
- [ ] Branch is up to date with `main`.

---

## 🎨 Style & Coding Standards

### Frontend (React + TypeScript)
- Use functional components with TypeScript interfaces for props.
- Follow existing Tailwind CSS color palettes (`bg-dark-900`, `text-dark-100`, `border-dark-700`, etc.).
- Maintain WCAG contrast ratios and clear hover/focus states for interactive elements.
- Reuse pre-existing components (`CustomSelect`, buttons, modals) where applicable.

### Backend (Rust / Tauri)
- Keep business logic cleanly separated into modules inside `src-tauri/src/`.
- Handle errors gracefully using standard Rust `Result<T, E>` types and descriptive error messages for Tauri command responses.

---

## 📄 License

By contributing code to **Palworld Server Manager**, you agree that your contributions will be licensed under the project's [Apache License 2.0](LICENSE).
