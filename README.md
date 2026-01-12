# 🕸️ DepGraph: High-Performance Circular Dependency Detector

![Rust](https://img.shields.io/badge/built_with-Rust-orange?style=flat-square&logo=rust)
![Version](https://img.shields.io/badge/version-0.1.0-blue?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-green?style=flat-square)

**DepGraph** is a blazing-fast static analysis tool engineered in **Rust**. It parses Python codebases to construct a dependency graph and detects **circular imports**—a common architectural anti-pattern that leads to runtime errors and fragile code.

Unlike standard linters that often miss indirect cycles (A → B → C → A), DepGraph uses a **Graph Depth-First Search (DFS)** algorithm to identify deep dependency chains with 100% accuracy.

---

## ⚡ Key Features

* **🚀 Rust Performance:** Optimized for speed, capable of scanning large repositories in milliseconds.
* **🧠 Two-Pass Resolution Algorithm:** Solves the "missing node" problem by separating file discovery from dependency linking.
* **🔄 Deep Cycle Detection:** Detects complex, multi-hop circular dependencies (not just direct A<->B cycles).
* **📊 Graphviz Visualization:** Automatically generates a `graph.dot` file to visually inspect your project's architecture.
* **🛡️ Robust Error Handling:** Built with `anyhow` for clean, readable error reporting.

---

## 🏗️ Technical Architecture

DepGraph operates using a sophisticated **Two-Step Parsing Engine** to ensure no dependency is missed:

### 1. The Discovery Phase (Pass 1)
The tool recursively scans the target directory, identifying all Python files (`.py`). It calculates a unique **64-bit Hash** for every file path and registers them as **Vertices** in the graph.

### 2. The Linking Phase (Pass 2)
Once all nodes are known, the engine re-processes the import statements. It maps raw string imports (e.g., `from utils import logger`) to the existing Vertices, creating directed **Edges**.

### 3. Cycle Detection Engine
The graph is traversed using a **Recursive Depth-First Search (DFS)** with a recursion stack tracker. If the traversal encounters a node that is currently in the active recursion stack, a cycle is confirmed and reported.

---

## 🛠️ Installation & Setup

Ensure you have the Rust toolchain installed.

```bash
# 1. Clone the repository
git clone [https://github.com/Arihant200/depgraph-rust.git](https://github.com/Arihant200/depgraph-rust.git)
cd depgraph-rust

# 2. Build the release binary (optimized)
cargo build --release
📖 Usage
Run the tool by pointing the --input argument to your Python project's root directory.

Basic Command
Bash

cargo run -- --input ./tests/backend
Example Output
When a circular dependency is detected, DepGraph provides a critical alert:

Plaintext

--> ⚙️  Loading Python import rules...
--> 🔍 Analyzing directory: "tests/backend"
--> ✅ Graph construction complete.
    - Vertices: 4
--> 🔄 Checking for circular dependencies...

    ⚠️  CRITICAL: Found 1 circular dependencies!
       Cycle #1: [
           "tests/backend/main.py",
           "tests/backend/controllers/user_controller.py",
           "tests/backend/models/user_model.py",
           "tests/backend/controllers/user_controller.py"
       ]

--> 📊 Generating DOT file...
    ✅ Saved graph to 'graph.dot'
🎨 Visualization
DepGraph exports the dependency structure to a graph.dot file. You can visualize this using Graphviz.

Convert to PNG:

Bash

dot -Tpng graph.dot -o architecture.png
Online Viewer: Copy the content of graph.dot and paste it into GraphvizOnline to interact with the graph.

📂 Project Structure
depgraph-rust/
├── src/
│   ├── graph/           # Graph data structure & DFS algorithms
│   ├── parser/          # Two-step Python file parsing logic
│   ├── main.rs          # CLI entry point & orchestration
│   └── lib.rs           # Library definition
├── tests/               # Integration tests & mock data
├── Cargo.toml           # Dependency management
└── README.md            # Documentation
🤝 Contributing
Contributions are welcome!

Fork the repository.

Create a feature branch (git checkout -b feature/amazing-feature).

Commit your changes.

Open a Pull Request.

📄 License
This project is open-source and available under the MIT License.

Built with ❤️ by Arihant