# Introduction

Welcome to the **Jay-CLI Refactoring Guide**! 

This book documents the process of archiving our legacy Bash-based architecture and rebuilding the entire system from scratch using **Rust**. It serves as an interactive study guide and learning journal.

## 🎯 Our Goals
1. **Compile a Single Binary**: Replace the mirror-and-proxy pattern with a single high-performance executable that can be easily distributed.
2. **Implement Safe Code Injection**: Replace brittle, regular-expression-based `sed` scripts with type-safe file manipulators.
3. **Isolate Framework Subcommands**: Separate logic for different frameworks (like Laravel, Next.js, Astro) into independent modules to ensure scalability.
4. **Learn Rust**: Master core Rust concepts (like ownership, borrowing, enums, pattern matching, and error propagation) through building practical features.

---

## 🚀 Setting Up the Book Locally

Since this guide is built with **`mdBook`**, you can launch it as a live website on your local machine.

### 1. Install mdBook
Run this command in your terminal to install mdBook globally using Cargo:
```bash
~/.cargo/bin/cargo install mdbook
```

### 2. Run the Live Server
Navigate to the root of the `jay-cli` repository and run:
```bash
~/.cargo/bin/mdbook serve docs
```

This will compile the book and spin up a web server at `http://localhost:3000`. Any changes you make to the markdown files will be reloaded in your browser instantly!
